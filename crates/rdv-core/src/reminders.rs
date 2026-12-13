//! Calcul des rappels à déclencher et de la prochaine réunion.

use std::collections::HashMap;
use std::hash::BuildHasher;

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use crate::ids::{CalendarId, EventId};
use crate::meeting::{self, Conference};
use crate::model::{Event, EventStatus};

/// Un rappel à afficher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alarm {
    pub event_id: EventId,
    pub calendar_id: CalendarId,
    pub title: String,
    pub fire_at: Timestamp,
    pub event_start: Timestamp,
    pub minutes_before: u32,
    pub conference: Option<Conference>,
}

/// Rappels dont l'heure tombe dans `[now, now + horizon)`, triés par heure.
///
/// `calendar_defaults` donne les rappels par défaut de chaque agenda.
pub fn upcoming_alarms<S: BuildHasher>(
    events: &[Event],
    calendar_defaults: &HashMap<CalendarId, Vec<u32>, S>,
    now: Timestamp,
    horizon: SignedDuration,
    tz: &TimeZone,
) -> Vec<Alarm> {
    let Ok(until) = now.checked_add(horizon) else {
        return Vec::new();
    };
    let mut alarms: Vec<Alarm> = events
        .iter()
        .filter(|e| e.status != EventStatus::Cancelled)
        .flat_map(|event| {
            let defaults = calendar_defaults
                .get(&event.calendar_id)
                .map_or(&[][..], Vec::as_slice);
            let start = event.start.to_instant(tz);
            let mut minutes: Vec<u32> = event.reminders.effective(defaults).to_vec();
            minutes.sort_unstable();
            minutes.dedup();
            minutes.into_iter().filter_map(move |m| {
                let fire_at = start
                    .checked_sub(SignedDuration::from_mins(i64::from(m)))
                    .ok()?;
                (fire_at >= now && fire_at < until).then(|| Alarm {
                    event_id: event.id.clone(),
                    calendar_id: event.calendar_id.clone(),
                    title: event.title.clone(),
                    fire_at,
                    event_start: start,
                    minutes_before: m,
                    conference: meeting::detect(event),
                })
            })
        })
        .collect();
    alarms.sort_by(|a, b| {
        a.fire_at
            .cmp(&b.fire_at)
            .then_with(|| a.title.cmp(&b.title))
    });
    alarms
}

/// Prochaine réunion avec visio, en cours ou à venir (pour l'icône de la
/// zone de notification et le bouton « Rejoindre »).
pub fn next_meeting<'a>(
    events: &'a [Event],
    now: Timestamp,
    tz: &TimeZone,
) -> Option<(&'a Event, Conference)> {
    events
        .iter()
        .filter(|e| e.status != EventStatus::Cancelled && !e.start.is_all_day())
        .filter(|e| e.end.to_instant(tz) > now)
        .filter_map(|e| meeting::detect(e).map(|c| (e, c)))
        .min_by_key(|(e, _)| e.start.to_instant(tz))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meeting::ConferenceKind;
    use crate::model::{EventTime, ReminderPolicy};

    fn ts(s: &str) -> Timestamp {
        s.parse().unwrap()
    }

    fn event(id: &str, start: &str, end: &str) -> Event {
        Event {
            id: EventId::new(id),
            calendar_id: CalendarId::new("cal"),
            title: id.to_owned(),
            description: None,
            location: None,
            start: EventTime::At {
                instant: ts(start),
                tz: None,
            },
            end: EventTime::At {
                instant: ts(end),
                tz: None,
            },
            status: EventStatus::Confirmed,
            conference: None,
            reminders: ReminderPolicy::calendar_default(),
            recurring_event_id: None,
            html_link: None,
            kind: crate::model::EventKind::Default,
            etag: None,
            updated: None,
        }
    }

    fn defaults(minutes: &[u32]) -> HashMap<CalendarId, Vec<u32>> {
        HashMap::from([(CalendarId::new("cal"), minutes.to_vec())])
    }

    #[test]
    fn computes_alarms_within_horizon() {
        let events = [event(
            "dentiste",
            "2026-12-14T09:00:00Z",
            "2026-12-14T09:30:00Z",
        )];
        let alarms = upcoming_alarms(
            &events,
            &defaults(&[10, 60, 1440]),
            ts("2026-12-14T07:00:00Z"),
            SignedDuration::from_hours(4),
            &TimeZone::UTC,
        );
        let fire: Vec<_> = alarms.iter().map(|a| a.fire_at).collect();
        assert_eq!(
            fire,
            [ts("2026-12-14T08:00:00Z"), ts("2026-12-14T08:50:00Z")]
        );
    }

    #[test]
    fn skips_cancelled_events_and_duplicate_offsets() {
        let mut cancelled = event("annulé", "2026-12-14T09:00:00Z", "2026-12-14T10:00:00Z");
        cancelled.status = EventStatus::Cancelled;
        let mut custom = event("perso", "2026-12-14T09:00:00Z", "2026-12-14T10:00:00Z");
        custom.reminders = ReminderPolicy {
            use_default: false,
            overrides: vec![15, 15],
        };
        let alarms = upcoming_alarms(
            &[cancelled, custom],
            &defaults(&[10]),
            ts("2026-12-14T08:00:00Z"),
            SignedDuration::from_hours(2),
            &TimeZone::UTC,
        );
        assert_eq!(alarms.len(), 1);
        assert_eq!(alarms[0].minutes_before, 15);
    }

    #[test]
    fn next_meeting_ignores_finished_and_linkless_events() {
        let mut done = event("fini", "2026-12-14T07:00:00Z", "2026-12-14T08:00:00Z");
        done.location = Some("https://meet.google.com/aaa-bbbb-ccc".into());
        let plain = event("sans visio", "2026-12-14T08:30:00Z", "2026-12-14T09:00:00Z");
        let mut later = event(
            "point hebdo",
            "2026-12-14T10:00:00Z",
            "2026-12-14T10:30:00Z",
        );
        later.description = Some("Lien : https://meet.google.com/xyz-abcd-efg".into());
        let events = [done, plain, later];

        let (e, conf) = next_meeting(&events, ts("2026-12-14T08:15:00Z"), &TimeZone::UTC).unwrap();
        assert_eq!(e.title, "point hebdo");
        assert_eq!(conf.kind, ConferenceKind::GoogleMeet);
    }
}
