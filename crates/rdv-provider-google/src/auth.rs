//! Jetons par compte : jeton de rafraîchissement dans le coffre de secrets,
//! jeton d'accès en mémoire jusqu'à son expiration.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use rdv_core::ports::{ProviderError, SecretStore};
use rdv_core::{Account, AccountId, ProviderKind};

use crate::oauth::{self, AuthError, ClientCredentials, Endpoints, PendingLogin};

/// Client HTTP partagé : TLS rustls (fournisseur `ring`) et vérification
/// des certificats par le magasin du système.
pub fn http_client() -> Result<reqwest::Client, ProviderError> {
    // Sans effet si un fournisseur est déjà installé (plugin de mise à jour).
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    reqwest::Client::builder()
        .user_agent(concat!("Rendez-vous/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| ProviderError::Network(e.to_string()))
}

/// Marge avant expiration : un jeton qui expire dans la minute est renouvelé.
const EXPIRY_MARGIN: SignedDuration = SignedDuration::from_secs(60);

pub struct GoogleAuth {
    http: reqwest::Client,
    credentials: ClientCredentials,
    endpoints: Endpoints,
    secrets: Arc<dyn SecretStore>,
    cache: Mutex<HashMap<AccountId, (String, Timestamp)>>,
}

impl std::fmt::Debug for GoogleAuth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GoogleAuth")
            .field("credentials", &self.credentials)
            .field("endpoints", &self.endpoints)
            .finish_non_exhaustive()
    }
}

impl From<AuthError> for ProviderError {
    fn from(e: AuthError) -> Self {
        match e {
            AuthError::Revoked => Self::Unauthorized,
            AuthError::Network(msg) => Self::Network(msg),
            other => Self::Other(other.to_string()),
        }
    }
}

impl GoogleAuth {
    pub fn new(
        http: reqwest::Client,
        credentials: ClientCredentials,
        endpoints: Endpoints,
        secrets: Arc<dyn SecretStore>,
    ) -> Self {
        Self {
            http,
            credentials,
            endpoints,
            secrets,
            cache: Mutex::default(),
        }
    }

    pub(crate) fn http(&self) -> &reqwest::Client {
        &self.http
    }

    pub(crate) fn endpoints(&self) -> &Endpoints {
        &self.endpoints
    }

    /// Clé du jeton de rafraîchissement dans le coffre de secrets.
    pub fn secret_key(account: &AccountId) -> String {
        format!("google:{account}")
    }

    /// Prépare une connexion : ouvrir ensuite `authorize_url()` dans le
    /// navigateur, puis appeler [`Self::complete_login`].
    pub async fn start_login(&self) -> Result<PendingLogin, AuthError> {
        PendingLogin::start(&self.credentials, &self.endpoints).await
    }

    /// Attend le retour du navigateur, enregistre le jeton de
    /// rafraîchissement et renvoie le compte connecté.
    pub async fn complete_login(&self, pending: &PendingLogin) -> Result<Account, AuthError> {
        let code = pending.wait_for_code().await?;
        let tokens = pending
            .exchange(&self.http, &self.credentials, &self.endpoints, &code)
            .await?;
        let refresh = tokens
            .refresh_token
            .as_deref()
            .ok_or(AuthError::MissingRefreshToken)?;
        let email = oauth::user_email(&self.http, &self.endpoints, &tokens.access_token).await?;
        let id = AccountId::new(email.clone());
        self.secrets
            .set(&Self::secret_key(&id), refresh)
            .map_err(|e| AuthError::OAuth(e.to_string()))?;
        self.remember(&id, tokens.access_token, tokens.expires_at);
        Ok(Account {
            id,
            provider: ProviderKind::Google,
            label: email.clone(),
            email,
        })
    }

    fn remember(&self, account: &AccountId, token: String, expires_at: Timestamp) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(account.clone(), (token, expires_at));
        }
    }

    /// Jeton d'accès valide pour `account`, renouvelé si besoin.
    pub async fn access_token(&self, account: &AccountId) -> Result<String, ProviderError> {
        let cached = self
            .cache
            .lock()
            .ok()
            .and_then(|cache| cache.get(account).cloned());
        if let Some((token, expires_at)) = cached
            && Timestamp::now()
                .checked_add(EXPIRY_MARGIN)
                .is_ok_and(|soon| soon < expires_at)
        {
            return Ok(token);
        }
        let refresh = self
            .secrets
            .get(&Self::secret_key(account))
            .map_err(|e| ProviderError::Other(e.to_string()))?
            .ok_or(ProviderError::Unauthorized)?;
        let tokens =
            oauth::refresh(&self.http, &self.credentials, &self.endpoints, &refresh).await?;
        self.remember(account, tokens.access_token.clone(), tokens.expires_at);
        Ok(tokens.access_token)
    }

    /// Oublie le jeton d'accès en cache (après un 401).
    pub fn invalidate(&self, account: &AccountId) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.remove(account);
        }
    }

    /// Déconnecte le compte : révocation chez Google (au mieux) et
    /// suppression du jeton local.
    pub async fn sign_out(&self, account: &AccountId) -> Result<(), ProviderError> {
        self.invalidate(account);
        let key = Self::secret_key(account);
        let refresh = self
            .secrets
            .get(&key)
            .map_err(|e| ProviderError::Other(e.to_string()))?;
        if let Some(token) = refresh
            && let Err(err) = oauth::revoke(&self.http, &self.endpoints, &token).await
        {
            log::warn!("révocation du jeton impossible : {err}");
        }
        self.secrets
            .delete(&key)
            .map_err(|e| ProviderError::Other(e.to_string()))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use rdv_core::ports::SecretError;
    use wiremock::matchers::{body_string_contains, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    /// Coffre de secrets en mémoire.
    #[derive(Debug, Default)]
    pub(crate) struct MemorySecrets(pub Mutex<HashMap<String, String>>);

    impl SecretStore for MemorySecrets {
        fn get(&self, key: &str) -> Result<Option<String>, SecretError> {
            Ok(self.0.lock().unwrap().get(key).cloned())
        }
        fn set(&self, key: &str, value: &str) -> Result<(), SecretError> {
            self.0.lock().unwrap().insert(key.into(), value.into());
            Ok(())
        }
        fn delete(&self, key: &str) -> Result<(), SecretError> {
            self.0.lock().unwrap().remove(key);
            Ok(())
        }
    }

    pub(crate) fn auth_for(server: &MockServer, secrets: Arc<MemorySecrets>) -> GoogleAuth {
        let base = server.uri();
        GoogleAuth::new(
            http_client().unwrap(),
            ClientCredentials {
                client_id: "id".into(),
                client_secret: "secret".into(),
            },
            Endpoints {
                authorize: format!("{base}/auth"),
                token: format!("{base}/token"),
                revoke: format!("{base}/revoke"),
                userinfo: format!("{base}/userinfo"),
                api: format!("{base}/calendar/v3/"),
            },
            secrets,
        )
    }

    pub(crate) async fn mock_refresh(server: &MockServer, access_token: &str) {
        Mock::given(method("POST"))
            .and(path("/token"))
            .and(body_string_contains("grant_type=refresh_token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "access_token": access_token, "expires_in": 3600
            })))
            .mount(server)
            .await;
    }

    #[tokio::test]
    async fn refreshes_once_then_uses_cache() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "access_token": "at-1", "expires_in": 3600
            })))
            .expect(1)
            .mount(&server)
            .await;
        let secrets = Arc::new(MemorySecrets::default());
        let account = AccountId::new("moi@example.com");
        secrets
            .set(&GoogleAuth::secret_key(&account), "rt")
            .unwrap();
        let auth = auth_for(&server, secrets);

        assert_eq!(auth.access_token(&account).await.unwrap(), "at-1");
        assert_eq!(auth.access_token(&account).await.unwrap(), "at-1");
    }

    #[tokio::test]
    async fn unknown_account_is_unauthorized() {
        let server = MockServer::start().await;
        let auth = auth_for(&server, Arc::default());
        assert!(matches!(
            auth.access_token(&AccountId::new("inconnu@example.com"))
                .await,
            Err(ProviderError::Unauthorized)
        ));
    }

    #[tokio::test]
    async fn complete_login_stores_refresh_token_and_sign_out_revokes() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "access_token": "at", "expires_in": 3600, "refresh_token": "rt"
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/userinfo"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({"email": "Moi@Example.com"})),
            )
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/revoke"))
            .and(body_string_contains("token=rt"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        let secrets = Arc::new(MemorySecrets::default());
        let auth = auth_for(&server, Arc::clone(&secrets));

        let pending = auth.start_login().await.unwrap();
        let state = url::Url::parse(pending.authorize_url())
            .unwrap()
            .query_pairs()
            .find(|(k, _)| k == "state")
            .unwrap()
            .1
            .into_owned();
        let redirect = format!("{}/?state={state}&code=c", pending.redirect_uri());
        let browser = tokio::spawn(async move {
            // Le serveur loopback répond en HTTP/1.1 sans TLS.
            crate::auth::http_client()
                .unwrap()
                .get(redirect)
                .send()
                .await
                .unwrap()
        });
        let account = auth.complete_login(&pending).await.unwrap();
        assert!(browser.await.unwrap().status().is_success());

        assert_eq!(account.id, AccountId::new("moi@example.com"));
        assert_eq!(
            secrets
                .get(&GoogleAuth::secret_key(&account.id))
                .unwrap()
                .as_deref(),
            Some("rt")
        );
        assert_eq!(auth.access_token(&account.id).await.unwrap(), "at");

        auth.sign_out(&account.id).await.unwrap();
        assert!(
            secrets
                .get(&GoogleAuth::secret_key(&account.id))
                .unwrap()
                .is_none()
        );
    }
}
