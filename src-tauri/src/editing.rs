//! Écriture d'événements depuis l'appli : appel au fournisseur, puis mise à
//! jour immédiate du cache local (la sync suivante confirmera).

use std::sync::Arc;

use rdv_core::model::{EventTime, ReminderPolicy};
use rdv_core::ports::{CalendarProvider, ProviderError};
use rdv_core::{Account, CalendarId, Event, EventDraft, EventId, ProviderKind, meeting};
use serde::Deserialize;
use tauri::{AppHandle, Emitter, State};

use crate::{AppState, CommandError, CommandResult, with_store};

/// Champs éditables envoyés par l'interface.
#[derive(Debug, Deserialize)]
pub struct EventInput {
    calendar_id: String,
    title: String,
    description: Option<String>,
    location: Option<String>,
    start: EventTime,
    end: EventTime,
    #[serde(default)]
    add_video_conference: bool,
}

fn blank_to_none(value: Option<String>) -> Option<String> {
    value.filter(|v| !v.trim().is_empty())
}

impl EventInput {
    fn validate(&self) -> CommandResult<()> {
        let tz = jiff::tz::TimeZone::UTC;
        if self.end.to_instant(&tz) <= self.start.to_instant(&tz) {
            return Err(CommandError::Other(
                "la fin doit être après le début".into(),
            ));
        }
        if self.start.is_all_day() != self.end.is_all_day() {
            return Err(CommandError::Other(
                "début et fin doivent être tous deux en journée entière ou tous deux horaires"
                    .into(),
            ));
        }
        Ok(())
    }
}

/// Compte et fournisseur d'un agenda modifiable.
async fn writable_calendar(
    state: &State<'_, AppState>,
    calendar: &CalendarId,
) -> CommandResult<(Account, Arc<dyn CalendarProvider>)> {
    let target = calendar.clone();
    let (calendars, accounts) = with_store(state, move |store| {
        Ok((store.calendars()?, store.accounts()?))
    })
    .await?;
    let cal = calendars
        .into_iter()
        .find(|c| c.id == target)
        .ok_or_else(|| CommandError::Other("agenda inconnu".into()))?;
    if !cal.access_role.can_write() {
        return Err(CommandError::Other(
            "cet agenda est en lecture seule".into(),
        ));
    }
    let account = accounts
        .into_iter()
        .find(|a| a.id == cal.account_id)
        .ok_or_else(|| CommandError::Other("compte inconnu".into()))?;
    let provider: Arc<dyn CalendarProvider> = match account.provider {
        ProviderKind::Google => state.google().ok_or(CommandError::NotConfigured)?,
        _ => return Err(CommandError::Other("fournisseur non pris en charge".into())),
    };
    Ok((account, provider))
}

/// Après une écriture : cache local à jour et interface prévenue.
async fn store_and_notify(
    app: &AppHandle,
    state: &State<'_, AppState>,
    mut event: Event,
) -> CommandResult<Event> {
    let saved = event.clone();
    with_store(state, move |store| store.put_event(&saved)).await?;
    notify(app);
    event.conference = meeting::detect(&event);
    Ok(event)
}

fn notify(app: &AppHandle) {
    if let Err(err) = app.emit("data-changed", ()) {
        log::warn!("événement data-changed : {err}");
    }
}

/// Un conflit (modifié ailleurs) déclenche une sync pour récupérer la
/// version à jour.
fn on_conflict(app: &AppHandle, err: ProviderError) -> CommandError {
    if matches!(err, ProviderError::Conflict) {
        let handle = app.clone();
        tauri::async_runtime::spawn(async move { crate::sync::sync_all(&handle).await });
        return CommandError::Other(
            "l'événement a été modifié ailleurs : la version à jour vient d'être rechargée".into(),
        );
    }
    err.into()
}

#[tauri::command]
pub async fn create_event(
    app: AppHandle,
    state: State<'_, AppState>,
    input: EventInput,
) -> CommandResult<Event> {
    input.validate()?;
    let calendar = CalendarId::new(input.calendar_id);
    let (account, provider) = writable_calendar(&state, &calendar).await?;
    let draft = EventDraft {
        calendar_id: calendar,
        title: input.title.trim().to_owned(),
        description: blank_to_none(input.description),
        location: blank_to_none(input.location),
        start: input.start,
        end: input.end,
        add_video_conference: input.add_video_conference,
        reminders: ReminderPolicy::calendar_default(),
    };
    let event = provider.create_event(&account, &draft).await?;
    log::info!("événement créé dans {}", event.calendar_id);
    store_and_notify(&app, &state, event).await
}

#[tauri::command]
pub async fn update_event(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    input: EventInput,
) -> CommandResult<Event> {
    input.validate()?;
    let calendar = CalendarId::new(input.calendar_id);
    let (account, provider) = writable_calendar(&state, &calendar).await?;
    let (cal, event_id) = (calendar.clone(), EventId::new(id));
    let existing = with_store(&state, move |store| store.event(&cal, &event_id))
        .await?
        .ok_or_else(|| CommandError::Other("événement introuvable".into()))?;
    let edited = Event {
        title: input.title.trim().to_owned(),
        description: blank_to_none(input.description),
        location: blank_to_none(input.location),
        start: input.start,
        end: input.end,
        ..existing
    };
    let event = provider
        .update_event(&account, &edited)
        .await
        .map_err(|e| on_conflict(&app, e))?;
    store_and_notify(&app, &state, event).await
}

#[tauri::command]
pub async fn delete_event(
    app: AppHandle,
    state: State<'_, AppState>,
    calendar_id: String,
    id: String,
) -> CommandResult<()> {
    let calendar = CalendarId::new(calendar_id);
    let (account, provider) = writable_calendar(&state, &calendar).await?;
    let event_id = EventId::new(id);
    let (cal, lookup) = (calendar.clone(), event_id.clone());
    let etag = with_store(&state, move |store| store.event(&cal, &lookup))
        .await?
        .and_then(|e| e.etag);
    provider
        .delete_event(&account, &calendar, &event_id, etag.as_deref())
        .await
        .map_err(|e| on_conflict(&app, e))?;
    with_store(&state, move |store| {
        store.remove_event(&calendar, &event_id)
    })
    .await?;
    notify(&app);
    Ok(())
}
