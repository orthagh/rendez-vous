//! Application Tauri : assemble les adaptateurs autour du cœur et expose
//! les commandes appelées par l'interface.

use std::sync::Arc;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use rdv_core::ports::{EventStore, StoreError};
use rdv_core::{Calendar, CalendarId, Event, meeting};
use rdv_store_sqlite::SqliteStore;
use serde::Serialize;
use tauri::{Manager, State};

/// Erreur renvoyée à l'interface (sérialisée en message).
#[derive(Debug, thiserror::Error)]
enum CommandError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("date invalide : {0}")]
    InvalidDate(String),
    #[error("tâche interrompue : {0}")]
    Join(String),
}

impl Serialize for CommandError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

type CommandResult<T> = Result<T, CommandError>;

struct AppState {
    store: Arc<dyn EventStore>,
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
        .map_err(|e| CommandError::Join(e.to_string()))?
        .map_err(CommandError::from)
}

#[tauri::command]
async fn calendars(state: State<'_, AppState>) -> CommandResult<Vec<Calendar>> {
    with_store(&state, |store| store.calendars()).await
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

    // Mises à jour signées (clé publique dans tauri.conf.json). L'interface
    // de mise à jour arrive au jalon M2.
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
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let store = SqliteStore::open(dir.join("cache.sqlite"))?;
            log::info!("cache local : {}", dir.display());
            app.manage(AppState {
                store: Arc::new(store),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            calendars,
            events_between,
            set_calendar_visible
        ])
        .run(tauri::generate_context!());

    if let Err(err) = result {
        log::error!("échec du démarrage : {err}");
        std::process::exit(1);
    }
}
