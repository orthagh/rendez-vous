//! Mises à jour automatiques, sans installeur visible.
//!
//! Peu après le démarrage puis toutes les 6 heures, la dernière version
//! publiée sur GitHub (`latest.json`, signé) est comparée à la nôtre. Une
//! version plus récente est téléchargée en arrière-plan (l'interface en
//! montre la progression), puis l'interface propose de redémarrer. Sinon, elle s'installe à la fermeture de l'appli.
//! L'installeur tourne en mode silencieux (`installMode: quiet`) : aucune
//! fenêtre, et l'appli se relance d'elle-même après un redémarrage demandé.

use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

/// Premier contrôle : laisser l'appli démarrer et synchroniser d'abord.
const FIRST_CHECK: Duration = Duration::from_secs(30);
const EVERY: Duration = Duration::from_hours(6);

/// Mise à jour téléchargée, prête à installer.
#[derive(Default)]
pub struct Pending(Mutex<Option<(Update, Vec<u8>)>>);

#[derive(Clone, Serialize)]
pub struct UpdateReady {
    version: String,
}

/// Progression du téléchargement : `progress` entre 0 et 1, absent si la
/// taille totale n'est pas connue.
#[derive(Clone, Serialize)]
pub struct UpdateProgress {
    version: String,
    progress: Option<f64>,
}

pub fn spawn(app: AppHandle) {
    app.manage(Pending::default());
    // En développement, la version locale n'est pas une version publiée.
    if tauri::is_dev() {
        return;
    }
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK).await;
        loop {
            if let Err(err) = check_and_download(&app).await {
                log::warn!("mise à jour : {err}");
            }
            tokio::time::sleep(EVERY).await;
        }
    });
}

async fn check_and_download(app: &AppHandle) -> tauri_plugin_updater::Result<()> {
    let Some(update) = app.updater()?.check().await? else {
        return Ok(());
    };
    let pending = app.state::<Pending>();
    let already = pending
        .0
        .lock()
        .ok()
        .and_then(|p| p.as_ref().map(|(u, _)| u.version == update.version))
        .unwrap_or(false);
    if already {
        return Ok(());
    }
    log::info!("mise à jour {} : téléchargement", update.version);
    let emit_progress = |progress: Option<f64>| {
        let _ = app.emit(
            "update-progress",
            UpdateProgress {
                version: update.version.clone(),
                progress,
            },
        );
    };
    emit_progress(Some(0.0));
    // Un événement par pour cent, pas par paquet reçu.
    let mut received: u64 = 0;
    let mut shown = 0;
    let bytes = update
        .download(
            |chunk, total| {
                received += chunk as u64;
                match total {
                    Some(total) if total > 0 => {
                        #[allow(clippy::cast_precision_loss, reason = "pourcentage affiché")]
                        let ratio = (received as f64 / total as f64).min(1.0);
                        #[allow(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "entre 0 et 100"
                        )]
                        let percent = (ratio * 100.0) as u32;
                        if percent != shown {
                            shown = percent;
                            emit_progress(Some(ratio));
                        }
                    }
                    _ if shown == 0 => {
                        shown = 1;
                        emit_progress(None);
                    }
                    _ => {}
                }
            },
            || {},
        )
        .await?;
    let version = update.version.clone();
    if let Ok(mut p) = pending.0.lock() {
        *p = Some((update, bytes));
    }
    log::info!("mise à jour {version} prête");
    let _ = app.emit("update-ready", UpdateReady { version });
    Ok(())
}

/// Version téléchargée et prête, s'il y en a une.
#[allow(
    clippy::needless_pass_by_value,
    reason = "les commandes Tauri reçoivent l'état par valeur"
)]
#[tauri::command]
pub fn pending_update(pending: State<'_, Pending>) -> Option<String> {
    pending
        .0
        .lock()
        .ok()?
        .as_ref()
        .map(|(u, _)| u.version.clone())
}

/// Installe la mise à jour prête et relance l'appli.
#[allow(
    clippy::needless_pass_by_value,
    reason = "les commandes Tauri reçoivent l'état par valeur"
)]
#[tauri::command]
pub fn install_update(app: AppHandle, pending: State<'_, Pending>) -> Result<(), String> {
    let taken = pending.0.lock().map_err(|e| e.to_string())?.take();
    let Some((update, bytes)) = taken else {
        return Err("Aucune mise à jour prête.".into());
    };
    // Sous Windows, l'installeur prend le relais et l'appli se ferme ici.
    update.install(bytes).map_err(|e| e.to_string())?;
    app.restart();
}

/// À la fermeture : installe en silence la mise à jour prête, sans relancer.
pub fn install_on_exit(app: &AppHandle) {
    let Some(pending) = app.try_state::<Pending>() else {
        return;
    };
    let taken = pending.0.lock().ok().and_then(|mut p| p.take());
    if let Some((update, bytes)) = taken {
        log::info!(
            "mise à jour {} : installation à la fermeture",
            update.version
        );
        if let Err(err) = update.restart_after_install(false).install(bytes) {
            log::warn!("mise à jour : {err}");
        }
    }
}
