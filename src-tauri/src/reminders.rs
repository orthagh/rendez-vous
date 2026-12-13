//! Rappels : notifications Windows aux heures prévues par Google (rappels de
//! l'événement, ou ceux par défaut de son agenda).
//!
//! Toutes les 20 secondes, les rappels tombés depuis le passage précédent
//! sont affichés. Rien n'est rattrapé au-delà de 2 minutes (démarrage, sortie
//! de veille) : un rappel ancien n'a plus d'utilité.

use std::collections::HashMap;
use std::time::Duration;

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use rdv_core::reminders::{Alarm, upcoming_alarms};
use rdv_core::{CalendarId, EventKind};
use tauri::{AppHandle, Manager};

use crate::AppState;
use crate::lang::{ReminderTexts, reminder_texts};

const TICK: Duration = Duration::from_secs(20);
/// Retard au-delà duquel un rappel n'est plus affiché.
const LATE: SignedDuration = SignedDuration::from_mins(2);
/// Les rappels Google vont jusqu'à 4 semaines avant l'événement.
const LOOKAHEAD: SignedDuration = SignedDuration::from_hours(24 * 28);

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut last = Timestamp::now();
        loop {
            tokio::time::sleep(TICK).await;
            let now = Timestamp::now();
            let from = now.checked_sub(LATE).map_or(last, |floor| last.max(floor));
            match due(&app, from, now).await {
                Ok(alarms) => {
                    for alarm in &alarms {
                        show(&app, alarm);
                    }
                }
                Err(err) => log::warn!("rappels : {err}"),
            }
            last = now;
        }
    });
}

/// Rappels dont l'heure tombe dans `[from, now)`, pour les agendas affichés.
async fn due(app: &AppHandle, from: Timestamp, now: Timestamp) -> Result<Vec<Alarm>, String> {
    let store = app.state::<AppState>().store.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let defaults: HashMap<CalendarId, Vec<u32>> = store
            .calendars()
            .map_err(|e| e.to_string())?
            .into_iter()
            .filter(|c| c.visible)
            .map(|c| (c.id, c.default_reminders))
            .collect();
        let until = now.checked_add(LOOKAHEAD).map_err(|e| e.to_string())?;
        let events: Vec<_> = store
            .events_between(from, until)
            .map_err(|e| e.to_string())?
            .into_iter()
            .filter(|e| defaults.contains_key(&e.calendar_id))
            // Lieux de travail : pas de rappel. Journées entières : les
            // rappels par défaut de l'agenda ne valent que pour les
            // événements à heure fixe (comme chez Google).
            .filter(|e| e.kind != EventKind::WorkingLocation)
            .filter(|e| !(e.start.is_all_day() && e.reminders.use_default))
            .collect();
        Ok(upcoming_alarms(
            &events,
            &defaults,
            from,
            now.duration_since(from),
            &TimeZone::system(),
        ))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// « Dans 10 min · 10:00 », « Maintenant · 14:30 », « Dans 1 h 30 · 16:00 ».
fn when(alarm: &Alarm, tz: &TimeZone, texts: &ReminderTexts) -> String {
    let at = alarm
        .event_start
        .to_zoned_datetime(tz.clone())
        .strftime(texts.time_format);
    let delay = match alarm.minutes_before {
        0 => texts.now.to_owned(),
        m if m < 60 => (texts.in_minutes)(m),
        m if m % 60 == 0 && m < 24 * 60 => (texts.in_hours)(m / 60),
        m if m < 24 * 60 => (texts.in_hours_minutes)(m / 60, m % 60),
        m => {
            let days = m / (24 * 60);
            if days == 1 {
                texts.tomorrow.to_owned()
            } else {
                (texts.in_days)(days)
            }
        }
    };
    format!("{delay} · {at}")
}

#[cfg(windows)]
fn show(app: &AppHandle, alarm: &Alarm) {
    use tauri::Emitter;
    use tauri_plugin_opener::OpenerExt;
    use tauri_winrt_notification::{Scenario, Toast};

    // Appli installée : son identifiant (raccourci créé par l'installeur).
    // En développement, Windows n'affiche que celles de PowerShell.
    let app_id = if tauri::is_dev() {
        Toast::POWERSHELL_APP_ID.to_owned()
    } else {
        app.config().identifier.clone()
    };
    let texts = reminder_texts(crate::lang::current());
    let title = if alarm.title.trim().is_empty() {
        texts.untitled
    } else {
        alarm.title.as_str()
    };
    let mut toast = Toast::new(&app_id)
        .title(title)
        .text1(&when(alarm, &TimeZone::system(), &texts))
        // Reste affiché jusqu'à ce qu'on le ferme, comme un rappel d'Outlook.
        .scenario(Scenario::Reminder);
    if alarm.conference.is_some() {
        toast = toast.add_button(texts.join, "join");
    }
    toast = toast.add_button(texts.open, "open");

    let handle = app.clone();
    let join_url = alarm.conference.as_ref().map(|c| c.join_url.to_string());
    let start = alarm.event_start;
    let result = toast
        .on_activated(move |action| {
            if action.as_deref() == Some("join") {
                if let Some(url) = &join_url
                    && let Err(err) = handle.opener().open_url(url, None::<&str>)
                {
                    log::warn!("ouverture de la visio : {err}");
                }
                return Ok(());
            }
            // Clic sur la notification ou « Ouvrir » : la fenêtre, au bon jour.
            if let Some(window) = handle.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
            let _ = handle.emit("reminder-open", start);
            Ok(())
        })
        .show();
    if let Err(err) = result {
        log::warn!("notification : {err}");
    }
}

#[cfg(not(windows))]
fn show(_app: &AppHandle, alarm: &Alarm) {
    log::info!(
        "rappel (notifications Windows uniquement) : {}",
        alarm.title
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::Lang;
    use rdv_core::EventId;

    fn alarm(minutes_before: u32) -> Alarm {
        Alarm {
            event_id: EventId::new("e"),
            calendar_id: CalendarId::new("c"),
            title: "Point".to_owned(),
            fire_at: "2026-12-14T08:50:00Z".parse().unwrap(),
            event_start: "2026-12-14T09:00:00Z".parse().unwrap(),
            minutes_before,
            conference: None,
        }
    }

    #[test]
    fn describes_delay_and_time() {
        let tz = TimeZone::get("Europe/Paris").unwrap();
        let fr = reminder_texts(Lang::Fr);
        assert_eq!(when(&alarm(0), &tz, &fr), "Maintenant · 10:00");
        assert_eq!(when(&alarm(10), &tz, &fr), "Dans 10 min · 10:00");
        assert_eq!(when(&alarm(60), &tz, &fr), "Dans 1 h · 10:00");
        assert_eq!(when(&alarm(90), &tz, &fr), "Dans 1 h 30 · 10:00");
        assert_eq!(when(&alarm(1440), &tz, &fr), "Demain · 10:00");
        assert_eq!(when(&alarm(2 * 1440), &tz, &fr), "Dans 2 jours · 10:00");
    }

    #[test]
    fn speaks_english_and_brazilian_portuguese() {
        let tz = TimeZone::get("Europe/Paris").unwrap();
        let en = reminder_texts(Lang::En);
        assert_eq!(when(&alarm(10), &tz, &en), "In 10 min · 10:00 AM");
        assert_eq!(when(&alarm(1440), &tz, &en), "Tomorrow · 10:00 AM");
        let pt = reminder_texts(Lang::PtBr);
        assert_eq!(when(&alarm(90), &tz, &pt), "Em 1 h 30 · 10:00");
        assert_eq!(when(&alarm(3 * 1440), &tz, &pt), "Em 3 dias · 10:00");
    }
}
