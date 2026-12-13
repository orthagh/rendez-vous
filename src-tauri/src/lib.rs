//! Application Tauri : assemble les adaptateurs autour du cœur et expose
//! les commandes appelées par l'interface.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use rdv_core::ports::{EventStore, ProviderError, SecretStore, StoreError};
use rdv_core::{Account, AccountId, Calendar, CalendarId, Event, meeting};
use rdv_provider_google::{AuthError, ClientCredentials, Endpoints, GoogleAuth, GoogleProvider};
use rdv_store_sqlite::SqliteStore;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::Notify;

mod editing;
mod lang;
mod reminders;
mod secrets;
mod sync;
#[cfg(desktop)]
mod updates;

use sync::SyncStatus;

/// Fichier du client OAuth Google, à déposer dans le dossier de
/// configuration (voir docs/GOOGLE.md).
const CLIENT_FILE: &str = "google-client.json";

/// Délai laissé pour se connecter dans le navigateur.
const LOGIN_TIMEOUT: Duration = Duration::from_mins(5);

/// Erreur renvoyée à l'interface (sérialisée en message).
#[derive(Debug, thiserror::Error)]
enum CommandError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Provider(#[from] ProviderError),
    #[error(transparent)]
    Auth(#[from] AuthError),
    #[error("date invalide : {0}")]
    InvalidDate(String),
    #[error("client Google non configuré")]
    NotConfigured,
    #[error("connexion annulée")]
    Cancelled,
    #[error("délai de connexion dépassé")]
    Timeout,
    #[error("{0}")]
    Other(String),
}

impl Serialize for CommandError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

type CommandResult<T> = Result<T, CommandError>;

struct AppState {
    store: Arc<dyn EventStore>,
    secrets: Arc<dyn SecretStore>,
    config_dir: PathBuf,
    google: Mutex<Option<Arc<GoogleProvider>>>,
    sync_lock: tokio::sync::Mutex<()>,
    status: Mutex<SyncStatus>,
    login_cancel: Mutex<Option<Arc<Notify>>>,
}

/// Identifiants du client OAuth : fichier local en priorité, sinon ceux
/// injectés au build de release.
fn google_credentials(config_dir: &Path) -> Option<ClientCredentials> {
    let path = config_dir.join(CLIENT_FILE);
    if let Ok(json) = std::fs::read_to_string(&path) {
        match ClientCredentials::from_client_file(&json) {
            Ok(credentials) => return Some(credentials),
            Err(err) => log::error!("{} : {err}", path.display()),
        }
    }
    match (
        option_env!("RDV_GOOGLE_CLIENT_ID"),
        option_env!("RDV_GOOGLE_CLIENT_SECRET"),
    ) {
        (Some(id), Some(secret)) if !id.is_empty() => Some(ClientCredentials {
            client_id: id.to_owned(),
            client_secret: secret.to_owned(),
        }),
        _ => None,
    }
}

impl AppState {
    /// Fournisseur Google, créé au premier besoin (le fichier client peut
    /// être déposé pendant que l'appli tourne).
    fn google(&self) -> Option<Arc<GoogleProvider>> {
        let mut slot = self.google.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.is_none() {
            let credentials = google_credentials(&self.config_dir)?;
            let http = rdv_provider_google::http_client()
                .inspect_err(|err| log::error!("client HTTP : {err}"))
                .ok()?;
            let auth = GoogleAuth::new(
                http,
                credentials,
                Endpoints::default(),
                Arc::clone(&self.secrets),
            );
            *slot = Some(Arc::new(GoogleProvider::new(Arc::new(auth))));
        }
        slot.clone()
    }
}

/// Exécute un accès au stockage hors du fil principal.
async fn with_store<T, F>(state: &State<'_, AppState>, f: F) -> CommandResult<T>
where
    T: Send + 'static,
    F: FnOnce(&dyn EventStore) -> Result<T, StoreError> + Send + 'static,
{
    let store = Arc::clone(&state.store);
    tauri::async_runtime::spawn_blocking(move || f(store.as_ref()))
        .await
        .map_err(|e| CommandError::Other(e.to_string()))?
        .map_err(CommandError::from)
}

#[tauri::command]
async fn calendars(state: State<'_, AppState>) -> CommandResult<Vec<Calendar>> {
    with_store(&state, |store| store.calendars()).await
}

#[derive(Debug, Serialize)]
struct AccountView {
    #[serde(flatten)]
    account: Account,
    needs_reauth: bool,
}

#[tauri::command]
async fn accounts(app: AppHandle, state: State<'_, AppState>) -> CommandResult<Vec<AccountView>> {
    let reauth = sync::current(&app).needs_reauth;
    let accounts = with_store(&state, |store| store.accounts()).await?;
    Ok(accounts
        .into_iter()
        .map(|account| AccountView {
            needs_reauth: reauth.contains(&account.id),
            account,
        })
        .collect())
}

#[derive(Debug, Serialize)]
struct GoogleSetup {
    configured: bool,
    /// Emplacement attendu du fichier client OAuth.
    client_file: String,
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "signature imposée par tauri::command"
)]
#[tauri::command]
fn google_setup(state: State<'_, AppState>) -> GoogleSetup {
    GoogleSetup {
        configured: state.google().is_some(),
        client_file: state.config_dir.join(CLIENT_FILE).display().to_string(),
    }
}

/// Ouvre le dossier de configuration dans l'Explorateur.
#[allow(
    clippy::needless_pass_by_value,
    reason = "signature imposée par tauri::command"
)]
#[tauri::command]
fn open_config_dir(app: AppHandle, state: State<'_, AppState>) -> CommandResult<()> {
    std::fs::create_dir_all(&state.config_dir).map_err(|e| CommandError::Other(e.to_string()))?;
    app.opener()
        .open_path(state.config_dir.display().to_string(), None::<&str>)
        .map_err(|e| CommandError::Other(e.to_string()))
}

/// Connecte un compte Google : ouvre le navigateur et attend son retour.
/// Reconnecter un compte existant renouvelle simplement son jeton.
#[tauri::command]
async fn add_google_account(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<AccountView> {
    let google = state.google().ok_or(CommandError::NotConfigured)?;
    let pending = google.auth().start_login().await?;
    app.opener()
        .open_url(pending.authorize_url(), None::<&str>)
        .map_err(|e| CommandError::Other(e.to_string()))?;

    let cancel = Arc::new(Notify::new());
    if let Some(previous) = state
        .login_cancel
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .replace(Arc::clone(&cancel))
    {
        previous.notify_one();
    }
    let outcome = tokio::select! {
        result = google.auth().complete_login(&pending) => result.map_err(CommandError::from),
        () = cancel.notified() => Err(CommandError::Cancelled),
        () = tokio::time::sleep(LOGIN_TIMEOUT) => Err(CommandError::Timeout),
    };
    let mut account = outcome?;

    // Garder le libellé choisi si le compte existait déjà.
    let existing = with_store(&state, |store| store.accounts()).await?;
    if let Some(known) = existing.iter().find(|a| a.id == account.id) {
        account.label.clone_from(&known.label);
    }
    let saved = account.clone();
    with_store(&state, move |store| store.save_account(&saved)).await?;
    log::info!("compte Google connecté");

    let handle = app.clone();
    tauri::async_runtime::spawn(async move { sync::sync_all(&handle).await });
    Ok(AccountView {
        account,
        needs_reauth: false,
    })
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "signature imposée par tauri::command"
)]
#[tauri::command]
fn cancel_login(state: State<'_, AppState>) {
    if let Some(cancel) = state
        .login_cancel
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
    {
        cancel.notify_one();
    }
}

/// Déconnecte un compte et oublie ses données locales.
#[tauri::command]
async fn remove_account(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> CommandResult<()> {
    let id = AccountId::new(id);
    if let Some(google) = state.google() {
        google.auth().sign_out(&id).await?;
    } else {
        state
            .secrets
            .delete(&GoogleAuth::secret_key(&id))
            .map_err(|e| CommandError::Other(e.to_string()))?;
    }
    let target = id.clone();
    with_store(&state, move |store| store.remove_account(&target)).await?;
    if let Ok(mut status) = state.status.lock() {
        status.needs_reauth.retain(|a| a != &id);
    }
    tauri::Emitter::emit(&app, "data-changed", ()).map_err(|e| CommandError::Other(e.to_string()))
}

#[tauri::command]
async fn sync_now(app: AppHandle) -> SyncStatus {
    sync::sync_all(&app).await;
    sync::current(&app)
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "signature imposée par tauri::command"
)]
#[tauri::command]
fn sync_status(app: AppHandle) -> SyncStatus {
    sync::current(&app)
}

/// Résultats de recherche affichés au plus.
const SEARCH_LIMIT: usize = 100;

#[tauri::command]
async fn search_events(state: State<'_, AppState>, query: String) -> CommandResult<Vec<Event>> {
    with_store(&state, move |store| {
        Ok(store
            .search_events(&query, Timestamp::now(), SEARCH_LIMIT)?
            .into_iter()
            .map(|mut e| {
                e.conference = meeting::detect(&e);
                e
            })
            .collect())
    })
    .await
}

#[tauri::command]
async fn events_between(
    state: State<'_, AppState>,
    from: String,
    to: String,
) -> CommandResult<Vec<Event>> {
    let parse = |s: &str| {
        s.parse::<Timestamp>()
            .map_err(|_| CommandError::InvalidDate(s.to_owned()))
    };
    let (from, to) = (parse(&from)?, parse(&to)?);
    let tz = TimeZone::system();
    with_store(&state, move |store| {
        Ok(store
            .events_between(from, to)?
            .into_iter()
            .filter(|e| e.overlaps(from, to, &tz))
            .map(|mut e| {
                // Bouton « Rejoindre » : visio déclarée ou lien trouvé dans
                // le lieu ou la description.
                e.conference = meeting::detect(&e);
                e
            })
            .collect())
    })
    .await
}

#[tauri::command]
async fn set_calendar_visible(
    state: State<'_, AppState>,
    id: String,
    visible: bool,
) -> CommandResult<()> {
    with_store(&state, move |store| {
        store.set_calendar_visible(&CalendarId::new(id), visible)
    })
    .await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();

    // Une seule instance : relancer l'appli remet la fenêtre existante devant.
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }));

    // Mises à jour signées (clé publique dans tauri.conf.json), voir updates.rs.
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());

    let result = builder
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(if cfg!(debug_assertions) {
                    log::LevelFilter::Debug
                } else {
                    log::LevelFilter::Info
                })
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let store = SqliteStore::open(data_dir.join("cache.sqlite"))?;
            log::info!("cache local : {}", data_dir.display());
            app.manage(AppState {
                store: Arc::new(store),
                secrets: Arc::new(secrets::CredentialManager::new()?),
                config_dir: app.path().app_config_dir()?,
                google: Mutex::default(),
                sync_lock: tokio::sync::Mutex::default(),
                status: Mutex::default(),
                login_cancel: Mutex::default(),
            });
            sync::spawn_background(app.handle().clone());
            reminders::spawn(app.handle().clone());
            #[cfg(desktop)]
            updates::spawn(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            accounts,
            google_setup,
            open_config_dir,
            add_google_account,
            cancel_login,
            remove_account,
            sync_now,
            sync_status,
            calendars,
            events_between,
            search_events,
            set_calendar_visible,
            editing::create_event,
            editing::update_event,
            editing::delete_event,
            lang::set_language,
            #[cfg(desktop)]
            updates::pending_update,
            #[cfg(desktop)]
            updates::install_update
        ])
        .build(tauri::generate_context!());

    match result {
        Ok(app) => app.run(|app, event| {
            // Mise à jour prête et pas encore installée : à la fermeture.
            #[cfg(desktop)]
            if let tauri::RunEvent::Exit = event {
                updates::install_on_exit(app);
            }
            #[cfg(not(desktop))]
            let _ = (app, event);
        }),
        Err(err) => {
            log::error!("échec du démarrage : {err}");
            std::process::exit(1);
        }
    }
}
