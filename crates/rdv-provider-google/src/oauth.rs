//! OAuth 2.0 pour application de bureau : redirection « loopback »
//! (`http://127.0.0.1:<port>`) et PKCE (RFC 7636).
//!
//! L'appli ouvre l'URL d'autorisation dans le navigateur par défaut, écoute
//! une seule redirection sur un port éphémère, puis échange le code contre
//! des jetons. Le jeton de rafraîchissement part ensuite au coffre de
//! secrets du système.

use std::fmt;
use std::net::Ipv4Addr;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jiff::{SignedDuration, Timestamp};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use url::Url;

/// Portées demandées. L'écriture des événements est demandée dès
/// maintenant pour ne pas devoir reconnecter chaque compte au jalon M3.
pub const SCOPES: &[&str] = &[
    "openid",
    "email",
    "https://www.googleapis.com/auth/calendar.calendarlist.readonly",
    "https://www.googleapis.com/auth/calendar.events",
];

/// Adresses des services Google ; remplaçables dans les tests.
#[derive(Debug, Clone)]
pub struct Endpoints {
    pub authorize: String,
    pub token: String,
    pub revoke: String,
    pub userinfo: String,
    /// Racine de l'API Calendar, terminée par `/`.
    pub api: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        Self {
            authorize: "https://accounts.google.com/o/oauth2/v2/auth".into(),
            token: "https://oauth2.googleapis.com/token".into(),
            revoke: "https://oauth2.googleapis.com/revoke".into(),
            userinfo: "https://openidconnect.googleapis.com/v1/userinfo".into(),
            api: "https://www.googleapis.com/calendar/v3/".into(),
        }
    }
}

/// Identifiants du client OAuth « application de bureau ». Pour ce type de
/// client, Google ne considère pas le secret comme confidentiel ; il reste
/// néanmoins hors du dépôt (injecté au build ou lu dans un fichier local).
#[derive(Clone)]
pub struct ClientCredentials {
    pub client_id: String,
    pub client_secret: String,
}

impl fmt::Debug for ClientCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientCredentials")
            .field("client_id", &self.client_id)
            .field("client_secret", &"…")
            .finish()
    }
}

#[derive(Deserialize)]
struct ClientFile {
    installed: Option<ClientFileEntry>,
}

#[derive(Deserialize)]
struct ClientFileEntry {
    client_id: String,
    client_secret: String,
}

impl ClientCredentials {
    /// Lit le fichier JSON téléchargé depuis la console Google Cloud
    /// (client de type « Application de bureau »).
    pub fn from_client_file(json: &str) -> Result<Self, AuthError> {
        let file: ClientFile =
            serde_json::from_str(json).map_err(|e| AuthError::InvalidClient(e.to_string()))?;
        let entry = file.installed.ok_or_else(|| {
            AuthError::InvalidClient("client « Application de bureau » attendu".into())
        })?;
        Ok(Self {
            client_id: entry.client_id,
            client_secret: entry.client_secret,
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("client OAuth invalide : {0}")]
    InvalidClient(String),
    #[error("connexion refusée dans le navigateur ({0})")]
    Denied(String),
    #[error("réponse d'autorisation inattendue (paramètre state)")]
    StateMismatch,
    #[error("accès révoqué : reconnecte le compte")]
    Revoked,
    #[error("Google n'a pas fourni de jeton de rafraîchissement")]
    MissingRefreshToken,
    #[error("erreur OAuth : {0}")]
    OAuth(String),
    #[error("erreur réseau : {0}")]
    Network(String),
    #[error("entrée/sortie : {0}")]
    Io(#[from] std::io::Error),
    #[error("générateur aléatoire indisponible : {0}")]
    Random(String),
}

impl From<reqwest::Error> for AuthError {
    fn from(e: reqwest::Error) -> Self {
        Self::Network(e.to_string())
    }
}

/// Jetons OAuth. Jamais affichés en clair dans les journaux.
#[derive(Clone, PartialEq, Eq)]
pub struct Tokens {
    pub access_token: String,
    pub expires_at: Timestamp,
    pub refresh_token: Option<String>,
}

impl fmt::Debug for Tokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tokens")
            .field("expires_at", &self.expires_at)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: i64,
    refresh_token: Option<String>,
}

#[derive(Deserialize)]
struct OAuthErrorBody {
    error: String,
    error_description: Option<String>,
}

pub(crate) fn random_token(bytes: usize) -> Result<String, AuthError> {
    let mut buf = vec![0u8; bytes];
    getrandom::fill(&mut buf).map_err(|e| AuthError::Random(e.to_string()))?;
    Ok(URL_SAFE_NO_PAD.encode(buf))
}

/// `code_challenge` S256 d'un `code_verifier`.
pub fn pkce_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Autorisation en cours : le navigateur doit ouvrir [`Self::authorize_url`].
#[derive(Debug)]
pub struct PendingLogin {
    listener: TcpListener,
    redirect_uri: String,
    verifier: String,
    state: String,
    authorize_url: String,
}

impl PendingLogin {
    /// Prépare l'autorisation et ouvre l'écoute sur un port éphémère.
    pub async fn start(
        credentials: &ClientCredentials,
        endpoints: &Endpoints,
    ) -> Result<Self, AuthError> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let redirect_uri = format!("http://127.0.0.1:{}", listener.local_addr()?.port());
        // 48 octets → 64 caractères, dans les bornes de la RFC 7636 (43–128).
        let verifier = random_token(48)?;
        let state = random_token(24)?;
        let mut url = Url::parse(&endpoints.authorize)
            .map_err(|e| AuthError::InvalidClient(e.to_string()))?;
        url.query_pairs_mut()
            .append_pair("client_id", &credentials.client_id)
            .append_pair("redirect_uri", &redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("scope", &SCOPES.join(" "))
            .append_pair("code_challenge", &pkce_challenge(&verifier))
            .append_pair("code_challenge_method", "S256")
            .append_pair("state", &state)
            .append_pair("access_type", "offline")
            // `consent` garantit un jeton de rafraîchissement ;
            // `select_account` laisse choisir parmi les comptes du navigateur.
            .append_pair("prompt", "consent select_account");
        Ok(Self {
            listener,
            redirect_uri,
            verifier,
            state,
            authorize_url: url.into(),
        })
    }

    pub fn authorize_url(&self) -> &str {
        &self.authorize_url
    }

    pub fn redirect_uri(&self) -> &str {
        &self.redirect_uri
    }

    /// Attend la redirection du navigateur et renvoie le code d'autorisation.
    /// Les autres requêtes (favicon…) reçoivent une 404.
    pub async fn wait_for_code(&self) -> Result<String, AuthError> {
        loop {
            let (mut stream, _) = self.listener.accept().await?;
            if let Some(outcome) = handle_redirect(&mut stream, &self.state).await? {
                return outcome;
            }
        }
    }

    /// Échange le code contre des jetons.
    pub async fn exchange(
        &self,
        http: &reqwest::Client,
        credentials: &ClientCredentials,
        endpoints: &Endpoints,
        code: &str,
    ) -> Result<Tokens, AuthError> {
        token_request(
            http,
            &endpoints.token,
            &[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("client_id", &credentials.client_id),
                ("client_secret", &credentials.client_secret),
                ("redirect_uri", &self.redirect_uri),
                ("code_verifier", &self.verifier),
            ],
        )
        .await
    }
}

const PAGE_OK: &str = "Connexion réussie. Tu peux fermer cet onglet et revenir à Rendez-vous.";
const PAGE_DENIED: &str = "Connexion annulée. Tu peux fermer cet onglet.";
const PAGE_ERROR: &str = "Réponse inattendue. Recommence depuis Rendez-vous.";

async fn handle_redirect(
    stream: &mut TcpStream,
    expected_state: &str,
) -> Result<Option<Result<String, AuthError>>, AuthError> {
    let Some(target) = read_request_target(stream).await? else {
        return Ok(None);
    };
    let url = Url::parse(&format!("http://127.0.0.1{target}"))
        .map_err(|e| AuthError::OAuth(e.to_string()))?;
    let param = |name: &str| {
        url.query_pairs()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.into_owned())
    };
    let (code, error) = (param("code"), param("error"));
    if url.path() != "/" || (code.is_none() && error.is_none()) {
        respond(stream, "404 Not Found", "").await;
        return Ok(None);
    }
    if param("state").as_deref() != Some(expected_state) {
        respond(stream, "400 Bad Request", PAGE_ERROR).await;
        return Ok(Some(Err(AuthError::StateMismatch)));
    }
    if let Some(error) = error {
        respond(stream, "200 OK", PAGE_DENIED).await;
        return Ok(Some(Err(AuthError::Denied(error))));
    }
    respond(stream, "200 OK", PAGE_OK).await;
    Ok(code.map(Ok))
}

/// Lit la ligne de requête HTTP (`GET <cible> HTTP/1.1`) et renvoie la cible.
async fn read_request_target(stream: &mut TcpStream) -> Result<Option<String>, AuthError> {
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    let read = async {
        while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() < 16 * 1024 {
            let n = stream.read(&mut chunk).await?;
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
        }
        Ok::<_, std::io::Error>(())
    };
    if tokio::time::timeout(Duration::from_secs(10), read)
        .await
        .is_err()
    {
        return Ok(None);
    }
    let head = String::from_utf8_lossy(&buf);
    let mut parts = head.lines().next().unwrap_or_default().split(' ');
    match (parts.next(), parts.next()) {
        (Some("GET"), Some(target)) if target.starts_with('/') => Ok(Some(target.to_owned())),
        _ => Ok(None),
    }
}

async fn respond(stream: &mut TcpStream, status: &str, message: &str) {
    let body = format!(
        "<!doctype html><html lang=\"fr\"><meta charset=\"utf-8\"><title>Rendez-vous</title>\
         <body style=\"font-family:system-ui,sans-serif;margin:3em;text-align:center\">\
         <h1>Rendez-vous</h1><p>{message}</p></body></html>"
    );
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\n\
         Content-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    // Le navigateur a pu fermer la connexion : sans importance.
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.shutdown().await;
}

/// Demande au point d'accès « token » (code ou rafraîchissement).
pub(crate) async fn token_request(
    http: &reqwest::Client,
    endpoint: &str,
    form: &[(&str, &str)],
) -> Result<Tokens, AuthError> {
    let response = http.post(endpoint).form(form).send().await?;
    if response.status().is_success() {
        let body: TokenResponse = response.json().await?;
        return Ok(Tokens {
            access_token: body.access_token,
            expires_at: Timestamp::now()
                .checked_add(SignedDuration::from_secs(body.expires_in))
                .unwrap_or(Timestamp::MAX),
            refresh_token: body.refresh_token,
        });
    }
    let status = response.status();
    match response.json::<OAuthErrorBody>().await {
        Ok(body) if body.error == "invalid_grant" => Err(AuthError::Revoked),
        Ok(body) => Err(AuthError::OAuth(
            body.error_description.unwrap_or(body.error),
        )),
        Err(_) => Err(AuthError::OAuth(format!("HTTP {status}"))),
    }
}

/// Rafraîchit le jeton d'accès.
pub async fn refresh(
    http: &reqwest::Client,
    credentials: &ClientCredentials,
    endpoints: &Endpoints,
    refresh_token: &str,
) -> Result<Tokens, AuthError> {
    token_request(
        http,
        &endpoints.token,
        &[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", &credentials.client_id),
            ("client_secret", &credentials.client_secret),
        ],
    )
    .await
}

#[derive(Deserialize)]
struct UserInfo {
    email: String,
}

/// Adresse du compte connecté (portée `email`).
pub async fn user_email(
    http: &reqwest::Client,
    endpoints: &Endpoints,
    access_token: &str,
) -> Result<String, AuthError> {
    let response = http
        .get(&endpoints.userinfo)
        .bearer_auth(access_token)
        .send()
        .await?
        .error_for_status()?;
    Ok(response.json::<UserInfo>().await?.email.to_lowercase())
}

/// Révoque un jeton (déconnexion). Au mieux : une erreur est ignorée par
/// l'appelant, le jeton local étant supprimé de toute façon.
pub async fn revoke(
    http: &reqwest::Client,
    endpoints: &Endpoints,
    token: &str,
) -> Result<(), AuthError> {
    http.post(&endpoints.revoke)
        .form(&[("token", token)])
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use tokio::io::AsyncBufReadExt;
    use wiremock::matchers::{body_string_contains, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    fn credentials() -> ClientCredentials {
        ClientCredentials {
            client_id: "client.apps.googleusercontent.com".into(),
            client_secret: "secret".into(),
        }
    }

    #[test]
    fn pkce_challenge_is_base64url_sha256() {
        // Référence : `openssl dgst -sha256 -binary | base64` en alphabet URL.
        assert_eq!(
            pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r7wW1gFWFOEjXk"),
            "bwWFMyPfdG9qreDhH2lmftFx_dFeLDalzcT1gb_j68g"
        );
    }

    #[test]
    fn reads_desktop_client_file_and_hides_secret() {
        let creds = ClientCredentials::from_client_file(
            r#"{"installed":{"client_id":"abc.apps.googleusercontent.com","client_secret":"GOCSPX-x","redirect_uris":["http://localhost"]}}"#,
        )
        .unwrap();
        assert_eq!(creds.client_id, "abc.apps.googleusercontent.com");
        assert!(!format!("{creds:?}").contains("GOCSPX"));
        assert!(matches!(
            ClientCredentials::from_client_file(r#"{"web":{}}"#),
            Err(AuthError::InvalidClient(_))
        ));
    }

    async fn browser_get(redirect_uri: &str, target: &str) -> String {
        let addr = redirect_uri.trim_start_matches("http://");
        let mut stream = TcpStream::connect(addr).await.unwrap();
        stream
            .write_all(format!("GET {target} HTTP/1.1\r\nHost: {addr}\r\n\r\n").as_bytes())
            .await
            .unwrap();
        let mut line = String::new();
        tokio::io::BufReader::new(stream)
            .read_line(&mut line)
            .await
            .unwrap();
        line
    }

    #[tokio::test]
    async fn loopback_flow_returns_code_and_exchanges_it() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .and(body_string_contains("grant_type=authorization_code"))
            .and(body_string_contains("code=le-code"))
            .and(body_string_contains("code_verifier="))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "access_token": "at", "expires_in": 3599, "refresh_token": "rt", "token_type": "Bearer"
            })))
            .mount(&server)
            .await;
        let endpoints = Endpoints {
            authorize: format!("{}/auth", server.uri()),
            token: format!("{}/token", server.uri()),
            ..Endpoints::default()
        };
        let pending = PendingLogin::start(&credentials(), &endpoints)
            .await
            .unwrap();
        let url = Url::parse(pending.authorize_url()).unwrap();
        let state = url
            .query_pairs()
            .find(|(k, _)| k == "state")
            .unwrap()
            .1
            .into_owned();
        assert!(url.query().unwrap().contains("code_challenge_method=S256"));

        let redirect = pending.redirect_uri().to_owned();
        let browser = tokio::spawn(async move {
            let favicon = browser_get(&redirect, "/favicon.ico").await;
            let ok = browser_get(&redirect, &format!("/?state={state}&code=le-code")).await;
            (favicon, ok)
        });
        let code = pending.wait_for_code().await.unwrap();
        let (favicon, ok) = browser.await.unwrap();
        assert!(favicon.contains("404"));
        assert!(ok.contains("200"));
        assert_eq!(code, "le-code");

        let tokens = pending
            .exchange(
                &crate::auth::http_client().unwrap(),
                &credentials(),
                &endpoints,
                &code,
            )
            .await
            .unwrap();
        assert_eq!(tokens.access_token, "at");
        assert_eq!(tokens.refresh_token.as_deref(), Some("rt"));
        assert!(tokens.expires_at > Timestamp::now());
        assert!(!format!("{tokens:?}").contains("rt"));
    }

    #[tokio::test]
    async fn rejects_wrong_state_and_reports_denial() {
        let endpoints = Endpoints::default();
        let pending = PendingLogin::start(&credentials(), &endpoints)
            .await
            .unwrap();
        let redirect = pending.redirect_uri().to_owned();
        tokio::spawn(async move { browser_get(&redirect, "/?state=autre&code=x").await });
        assert!(matches!(
            pending.wait_for_code().await,
            Err(AuthError::StateMismatch)
        ));

        let pending = PendingLogin::start(&credentials(), &endpoints)
            .await
            .unwrap();
        let state = Url::parse(pending.authorize_url())
            .unwrap()
            .query_pairs()
            .find(|(k, _)| k == "state")
            .unwrap()
            .1
            .into_owned();
        let redirect = pending.redirect_uri().to_owned();
        tokio::spawn(async move {
            browser_get(&redirect, &format!("/?state={state}&error=access_denied")).await
        });
        assert!(matches!(
            pending.wait_for_code().await,
            Err(AuthError::Denied(e)) if e == "access_denied"
        ));
    }

    #[tokio::test]
    async fn invalid_grant_means_revoked() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .respond_with(ResponseTemplate::new(400).set_body_json(serde_json::json!({
                "error": "invalid_grant", "error_description": "Token has been expired or revoked."
            })))
            .mount(&server)
            .await;
        let endpoints = Endpoints {
            token: format!("{}/token", server.uri()),
            ..Endpoints::default()
        };
        let err = refresh(
            &crate::auth::http_client().unwrap(),
            &credentials(),
            &endpoints,
            "rt",
        )
        .await
        .unwrap_err();
        assert!(matches!(err, AuthError::Revoked));
    }
}
