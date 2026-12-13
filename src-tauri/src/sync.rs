//! Synchronisation en tâche de fond : au démarrage, toutes les 5 minutes et
//! à la demande (retour de l'appli au premier plan, ajout d'un compte).
//!
//! L'interface est prévenue par deux événements Tauri :
//! `sync-status` (état courant) et `data-changed` (relire le cache).

use std::time::Duration;

use jiff::Timestamp;
use rdv_core::ports::ProviderError;
use rdv_core::sync::{SyncError, sync_account};
use rdv_core::{AccountId, ProviderKind};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::AppState;

pub const INTERVAL: Duration = Duration::from_mins(5);

/// État affiché par l'interface.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SyncStatus {
    pub running: bool,
    pub last_success: Option<Timestamp>,
    /// Erreurs de la dernière synchronisation, une par compte.
    pub errors: Vec<String>,
    /// Comptes à reconnecter (jeton révoqué ou expiré).
    pub needs_reauth: Vec<AccountId>,
}

fn publish(app: &AppHandle, status: &SyncStatus) {
    if let Err(err) = app.emit("sync-status", status) {
        log::warn!("événement sync-status : {err}");
    }
}

fn update_status(app: &AppHandle, f: impl FnOnce(&mut SyncStatus)) -> SyncStatus {
    let state = app.state::<AppState>();
    let mut status = state
        .status
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    f(&mut status);
    let snapshot = status.clone();
    drop(status);
    publish(app, &snapshot);
    snapshot
}

/// Synchronise tous les comptes. Sans effet si une synchronisation est déjà
/// en cours ou si Google n'est pas configuré.
pub async fn sync_all(app: &AppHandle) {
    let state = app.state::<AppState>();
    let Ok(_running) = state.sync_lock.try_lock() else {
        return;
    };
    let Some(google) = state.google() else {
        return;
    };
    let accounts = match state.store.accounts() {
        Ok(accounts) if accounts.is_empty() => return,
        Ok(accounts) => accounts,
        Err(err) => {
            log::error!("lecture des comptes : {err}");
            return;
        }
    };

    update_status(app, |s| s.running = true);
    let mut errors = Vec::new();
    let mut needs_reauth = Vec::new();
    let mut synced = 0usize;
    // Pas d'adresse ni d'identifiant d'agenda dans les logs : ce sont souvent
    // des e-mails. Les comptes sont désignés par leur rang.
    for (rank, account) in accounts.iter().enumerate() {
        let rank = rank + 1;
        let provider = match account.provider {
            ProviderKind::Google => google.as_ref(),
            _ => continue,
        };
        match sync_account(provider, state.store.as_ref(), account).await {
            Ok(report) => {
                synced += 1;
                log::info!(
                    "sync du compte {rank} : {} agendas, {} changements, {} complètes",
                    report.calendars,
                    report.changes,
                    report.full_resyncs
                );
                if !report.failed.is_empty() {
                    log::warn!(
                        "sync du compte {rank} : {} agendas en échec",
                        report.failed.len()
                    );
                }
            }
            Err(SyncError::Provider(ProviderError::Unauthorized)) => {
                needs_reauth.push(account.id.clone());
            }
            Err(err) => {
                log::warn!("sync du compte {rank} : échec");
                errors.push(format!("{} : {err}", account.email));
            }
        }
    }

    update_status(app, |s| {
        s.running = false;
        if synced > 0 {
            s.last_success = Some(Timestamp::now());
        }
        s.errors = errors;
        s.needs_reauth = needs_reauth;
    });
    if synced > 0
        && let Err(err) = app.emit("data-changed", ())
    {
        log::warn!("événement data-changed : {err}");
    }
}

/// Boucle de fond, lancée au démarrage.
pub fn spawn_background(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            sync_all(&app).await;
            tokio::time::sleep(INTERVAL).await;
        }
    });
}

pub fn current(app: &AppHandle) -> SyncStatus {
    app.state::<AppState>()
        .status
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}
