//! Traduction API Google ⇄ domaine.

use jiff::Timestamp;
use jiff::civil::Date;
use rdv_core::meeting::{Conference, ConferenceKind};
use rdv_core::model::{
    AccessRole, Calendar, Event, EventDraft, EventKind, EventStatus, EventTime, ReminderPolicy,
};
use rdv_core::{AccountId, CalendarId, EventId};

use crate::api;

const KEY_SEPARATOR: &str = "::";

/// Identifiant d'agenda du domaine : un agenda partagé (celui de ta femme,
/// par exemple) peut être visible depuis plusieurs comptes Google, on le
/// préfixe donc par le compte.
pub fn calendar_key(account: &AccountId, google_id: &str) -> CalendarId {
    CalendarId::new(format!("{account}{KEY_SEPARATOR}{google_id}"))
}

/// Identifiant Google d'un agenda du domaine.
pub fn google_calendar_id(calendar: &CalendarId) -> &str {
    calendar
        .as_str()
        .split_once(KEY_SEPARATOR)
        .map_or(calendar.as_str(), |(_, id)| id)
}

#[derive(Debug, thiserror::Error)]
pub enum MappingError {
    #[error("date invalide « {0} »")]
    InvalidDate(String),
    #[error("l'événement {0} n'a ni début ni fin")]
    MissingTime(String),
}

fn access_role(raw: Option<&str>) -> AccessRole {
    match raw {
        Some("owner") => AccessRole::Owner,
        Some("writer") => AccessRole::Writer,
        Some("reader") => AccessRole::Reader,
        _ => AccessRole::FreeBusyReader,
    }
}

fn popup_minutes(reminders: &[api::Reminder]) -> Vec<u32> {
    let mut minutes: Vec<u32> = reminders.iter().map(|r| r.minutes).collect();
    minutes.sort_unstable();
    minutes.dedup();
    minutes
}

pub fn calendar(account: &AccountId, entry: &api::CalendarListEntry) -> Calendar {
    Calendar {
        id: calendar_key(account, &entry.id),
        account_id: account.clone(),
        name: entry
            .summary_override
            .clone()
            .or_else(|| entry.summary.clone())
            .unwrap_or_else(|| entry.id.clone()),
        color: entry
            .background_color
            .clone()
            .unwrap_or_else(|| "#3584e4".to_owned()),
        access_role: access_role(entry.access_role.as_deref()),
        primary: entry.primary,
        visible: entry.selected && !entry.hidden,
        default_reminders: popup_minutes(&entry.default_reminders),
    }
}

fn event_time(raw: &api::EventDateTime) -> Result<EventTime, MappingError> {
    if let Some(dt) = &raw.date_time {
        let instant: Timestamp = dt
            .parse()
            .map_err(|_| MappingError::InvalidDate(dt.clone()))?;
        Ok(EventTime::At {
            instant,
            tz: raw.time_zone.clone(),
        })
    } else if let Some(d) = &raw.date {
        let date: Date = d
            .parse()
            .map_err(|_| MappingError::InvalidDate(d.clone()))?;
        Ok(EventTime::AllDay { date })
    } else {
        Err(MappingError::InvalidDate(String::new()))
    }
}

fn conference(raw: &api::Event) -> Option<Conference> {
    let from_data = raw.conference_data.as_ref().and_then(|data| {
        let is_meet = data
            .conference_solution
            .as_ref()
            .and_then(|s| s.key.as_ref())
            .and_then(|k| k.kind.as_deref())
            == Some("hangoutsMeet");
        data.entry_points
            .iter()
            .filter(|ep| ep.entry_point_type.as_deref() == Some("video"))
            .find_map(|ep| ep.uri.as_deref().and_then(Conference::from_url))
            .map(|c| {
                if is_meet {
                    Conference {
                        kind: ConferenceKind::GoogleMeet,
                        ..c
                    }
                } else {
                    c
                }
            })
    });
    from_data.or_else(|| raw.hangout_link.as_deref().and_then(Conference::from_url))
}

/// Traduit un événement. Un événement annulé peut n'avoir que son `id` : il
/// est alors renvoyé avec des dates factices, le stockage le supprimera.
pub fn event(calendar: &CalendarId, raw: &api::Event) -> Result<Event, MappingError> {
    let status = match raw.status.as_deref() {
        Some("cancelled") => EventStatus::Cancelled,
        Some("tentative") => EventStatus::Tentative,
        _ => EventStatus::Confirmed,
    };
    let (start, end) = match (&raw.start, &raw.end) {
        (Some(s), Some(e)) => (event_time(s)?, event_time(e)?),
        _ if status == EventStatus::Cancelled => {
            let epoch = EventTime::At {
                instant: Timestamp::UNIX_EPOCH,
                tz: None,
            };
            (epoch.clone(), epoch)
        }
        _ => return Err(MappingError::MissingTime(raw.id.clone())),
    };
    let reminders = raw
        .reminders
        .as_ref()
        .map_or_else(ReminderPolicy::calendar_default, |r| ReminderPolicy {
            use_default: r.use_default,
            overrides: popup_minutes(&r.overrides),
        });
    Ok(Event {
        id: EventId::new(raw.id.clone()),
        calendar_id: calendar.clone(),
        title: raw.summary.clone().unwrap_or_default(),
        description: raw.description.clone(),
        location: raw.location.clone(),
        start,
        end,
        status,
        kind: match raw.event_type.as_deref() {
            Some("workingLocation") => EventKind::WorkingLocation,
            Some("outOfOffice") => EventKind::OutOfOffice,
            Some("focusTime") => EventKind::FocusTime,
            _ => EventKind::Default,
        },
        conference: conference(raw),
        reminders,
        recurring_event_id: raw.recurring_event_id.clone().map(EventId::new),
        html_link: raw.html_link.clone(),
        etag: raw.etag.clone(),
        updated: raw.updated.as_deref().and_then(|u| u.parse().ok()),
    })
}

fn api_time(time: &EventTime) -> api::EventDateTime {
    match time {
        EventTime::AllDay { date } => api::EventDateTime {
            date: Some(date.to_string()),
            ..api::EventDateTime::default()
        },
        EventTime::At { instant, tz } => api::EventDateTime {
            date_time: Some(instant.to_string()),
            time_zone: tz.clone(),
            ..api::EventDateTime::default()
        },
    }
}

/// Corps de création. `request_id` doit être unique (UUID) pour obtenir une
/// visio Meet neuve.
pub fn new_event(draft: &EventDraft, request_id: &str) -> api::NewEvent {
    api::NewEvent {
        summary: draft.title.clone(),
        description: draft.description.clone(),
        location: draft.location.clone(),
        start: api_time(&draft.start),
        end: api_time(&draft.end),
        reminders: api::Reminders {
            use_default: draft.reminders.use_default,
            overrides: draft
                .reminders
                .overrides
                .iter()
                .map(|&minutes| api::Reminder {
                    method: "popup".to_owned(),
                    minutes,
                })
                .collect(),
        },
        conference_data: draft.add_video_conference.then(|| api::NewConferenceData {
            create_request: api::CreateConferenceRequest {
                request_id: request_id.to_owned(),
                conference_solution_key: api::NewConferenceSolutionKey {
                    kind: "hangoutsMeet".to_owned(),
                },
            },
        }),
    }
}

/// Corps d'une modification (`PATCH`) : champs éditables de l'événement.
pub fn event_patch(event: &Event) -> api::NewEvent {
    new_event(
        &EventDraft {
            calendar_id: event.calendar_id.clone(),
            title: event.title.clone(),
            description: event.description.clone(),
            location: event.location.clone(),
            start: event.start.clone(),
            end: event.end.clone(),
            add_video_conference: false,
            reminders: event.reminders.clone(),
        },
        "",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account() -> AccountId {
        AccountId::new("moi@gmail.com")
    }

    #[test]
    fn calendar_keys_round_trip() {
        let key = calendar_key(&account(), "abc@group.calendar.google.com");
        assert_eq!(key.as_str(), "moi@gmail.com::abc@group.calendar.google.com");
        assert_eq!(google_calendar_id(&key), "abc@group.calendar.google.com");
    }

    #[test]
    fn maps_calendar_list_entry() {
        let entry: api::CalendarListEntry = serde_json::from_str(
            r##"{
                "id": "conjointe@gmail.com",
                "summary": "conjointe@gmail.com",
                "summaryOverride": "Agenda de ma femme",
                "backgroundColor": "#c061cb",
                "accessRole": "reader",
                "selected": true,
                "defaultReminders": [{"method":"popup","minutes":30},{"method":"email","minutes":30}]
            }"##,
        )
        .unwrap();
        let cal = calendar(&account(), &entry);
        assert_eq!(cal.name, "Agenda de ma femme");
        assert_eq!(cal.color, "#c061cb");
        assert_eq!(cal.access_role, AccessRole::Reader);
        assert!(cal.visible);
        assert_eq!(cal.default_reminders, [30]);
    }

    #[test]
    fn maps_meet_event() {
        let raw: api::Event = serde_json::from_str(
            r#"{
                "id": "evt1",
                "etag": "\"3456\"",
                "status": "confirmed",
                "summary": "Point hebdo",
                "start": {"dateTime": "2026-12-14T10:00:00+01:00", "timeZone": "Europe/Paris"},
                "end": {"dateTime": "2026-12-14T10:30:00+01:00", "timeZone": "Europe/Paris"},
                "reminders": {"useDefault": false, "overrides": [{"method":"popup","minutes":5}]},
                "hangoutLink": "https://meet.google.com/abc-defg-hij",
                "conferenceData": {
                    "entryPoints": [
                        {"entryPointType": "phone", "uri": "tel:+33-1-23-45-67-89"},
                        {"entryPointType": "video", "uri": "https://meet.google.com/abc-defg-hij"}
                    ],
                    "conferenceSolution": {"key": {"type": "hangoutsMeet"}}
                },
                "updated": "2026-12-10T08:00:00.000Z"
            }"#,
        )
        .unwrap();
        let cal = calendar_key(&account(), "primary");
        let e = event(&cal, &raw).unwrap();
        assert_eq!(e.title, "Point hebdo");
        assert_eq!(
            e.start,
            EventTime::At {
                instant: "2026-12-14T09:00:00Z".parse().unwrap(),
                tz: Some("Europe/Paris".into())
            }
        );
        let conf = e.conference.unwrap();
        assert_eq!(conf.kind, ConferenceKind::GoogleMeet);
        assert_eq!(
            conf.join_url.as_str(),
            "https://meet.google.com/abc-defg-hij"
        );
        assert_eq!(e.reminders.overrides, [5]);
        assert!(!e.reminders.use_default);
        assert!(e.updated.is_some());
    }

    #[test]
    fn maps_working_location_kind() {
        let raw: api::Event = serde_json::from_str(
            r#"{"id":"wl","summary":"Domicile","eventType":"workingLocation","start":{"date":"2026-12-14"},"end":{"date":"2026-12-15"}}"#,
        )
        .unwrap();
        let e = event(&calendar_key(&account(), "primary"), &raw).unwrap();
        assert_eq!(e.kind, EventKind::WorkingLocation);
        assert_eq!(e.title, "Domicile");
    }

    #[test]
    fn maps_all_day_and_cancelled_events() {
        let all_day: api::Event = serde_json::from_str(
            r#"{"id":"anniv","summary":"Anniversaire","start":{"date":"2026-12-20"},"end":{"date":"2026-12-21"}}"#,
        )
        .unwrap();
        let cal = calendar_key(&account(), "primary");
        let e = event(&cal, &all_day).unwrap();
        assert_eq!(
            e.start,
            EventTime::AllDay {
                date: jiff::civil::date(2026, 12, 20)
            }
        );
        assert!(e.reminders.use_default);

        let cancelled: api::Event =
            serde_json::from_str(r#"{"id":"gone","status":"cancelled"}"#).unwrap();
        assert_eq!(
            event(&cal, &cancelled).unwrap().status,
            EventStatus::Cancelled
        );

        let broken: api::Event = serde_json::from_str(r#"{"id":"broken"}"#).unwrap();
        assert!(matches!(
            event(&cal, &broken),
            Err(MappingError::MissingTime(_))
        ));
    }

    #[test]
    fn builds_insert_body_with_meet_request() {
        let draft = EventDraft {
            calendar_id: calendar_key(&account(), "primary"),
            title: "Visio famille".into(),
            description: None,
            location: None,
            start: EventTime::At {
                instant: "2026-12-24T17:00:00Z".parse().unwrap(),
                tz: Some("Europe/Paris".into()),
            },
            end: EventTime::At {
                instant: "2026-12-24T18:00:00Z".parse().unwrap(),
                tz: Some("Europe/Paris".into()),
            },
            add_video_conference: true,
            reminders: ReminderPolicy {
                use_default: false,
                overrides: vec![10],
            },
        };
        let body = serde_json::to_value(new_event(&draft, "req-123")).unwrap();
        assert_eq!(
            body,
            serde_json::json!({
                "summary": "Visio famille",
                "start": {"dateTime": "2026-12-24T17:00:00Z", "timeZone": "Europe/Paris"},
                "end": {"dateTime": "2026-12-24T18:00:00Z", "timeZone": "Europe/Paris"},
                "reminders": {"useDefault": false, "overrides": [{"method": "popup", "minutes": 10}]},
                "conferenceData": {"createRequest": {
                    "requestId": "req-123",
                    "conferenceSolutionKey": {"type": "hangoutsMeet"}
                }}
            })
        );
    }
}
