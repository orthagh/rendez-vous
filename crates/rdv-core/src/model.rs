//! Modèle du domaine, indépendant de tout fournisseur.

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};
use serde::{Deserialize, Serialize};

use crate::ids::{AccountId, CalendarId, EventId};
use crate::meeting::Conference;

/// Fournisseurs supportés. Ajouter un fournisseur = ajouter une variante et
/// un adaptateur qui implémente [`crate::ports::CalendarProvider`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ProviderKind {
    Google,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: AccountId,
    pub provider: ProviderKind,
    pub email: String,
    /// Libellé choisi par l'utilisateur (« Pro », « Perso »…).
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessRole {
    Owner,
    Writer,
    Reader,
    FreeBusyReader,
}

impl AccessRole {
    pub fn can_write(self) -> bool {
        matches!(self, Self::Owner | Self::Writer)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Calendar {
    pub id: CalendarId,
    pub account_id: AccountId,
    pub name: String,
    /// Couleur au format `#rrggbb`.
    pub color: String,
    pub access_role: AccessRole,
    pub primary: bool,
    /// Affiché dans les vues (bascule de la barre latérale).
    pub visible: bool,
    /// Rappels par défaut de l'agenda, en minutes avant le début.
    pub default_reminders: Vec<u32>,
}

/// Début ou fin d'un événement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EventTime {
    /// Journée entière, « flottante » : interprétée dans le fuseau local.
    AllDay { date: Date },
    /// Instant précis, avec le fuseau d'origine si le fournisseur le donne.
    At {
        instant: Timestamp,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tz: Option<String>,
    },
}

impl EventTime {
    /// Instant correspondant dans le fuseau `tz` (minuit local pour une
    /// journée entière).
    pub fn to_instant(&self, tz: &TimeZone) -> Timestamp {
        match self {
            Self::At { instant, .. } => *instant,
            Self::AllDay { date } => date
                .to_zoned_datetime(tz.clone())
                .map_or_else(|_| fallback_midnight_utc(*date), |z| z.timestamp()),
        }
    }

    pub fn is_all_day(&self) -> bool {
        matches!(self, Self::AllDay { .. })
    }
}

fn fallback_midnight_utc(date: Date) -> Timestamp {
    date.to_zoned_datetime(TimeZone::UTC)
        .map_or(Timestamp::UNIX_EPOCH, |z: ZonedDateTime| z.timestamp())
}

/// Nature d'un événement : les lieux de travail (« Bureau », « Domicile »),
/// absences et temps de concentration s'affichent plus discrètement.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    #[default]
    Default,
    WorkingLocation,
    OutOfOffice,
    FocusTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventStatus {
    Confirmed,
    Tentative,
    Cancelled,
}

/// Rappels d'un événement.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReminderPolicy {
    /// Utiliser les rappels par défaut de l'agenda.
    pub use_default: bool,
    /// Rappels propres à l'événement, en minutes avant le début.
    pub overrides: Vec<u32>,
}

impl ReminderPolicy {
    pub fn calendar_default() -> Self {
        Self {
            use_default: true,
            overrides: Vec::new(),
        }
    }

    /// Minutes effectives, compte tenu des rappels par défaut de l'agenda.
    pub fn effective<'a>(&'a self, calendar_defaults: &'a [u32]) -> &'a [u32] {
        if self.use_default {
            calendar_defaults
        } else {
            &self.overrides
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub id: EventId,
    pub calendar_id: CalendarId,
    pub title: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub start: EventTime,
    pub end: EventTime,
    pub status: EventStatus,
    #[serde(default)]
    pub kind: EventKind,
    /// Visio déclarée par le fournisseur (ex. Google Meet).
    pub conference: Option<Conference>,
    pub reminders: ReminderPolicy,
    /// Renseigné pour une occurrence d'un événement récurrent.
    pub recurring_event_id: Option<EventId>,
    /// Lien vers l'événement chez le fournisseur.
    pub html_link: Option<String>,
    /// Version opaque, pour la détection de conflits à l'écriture.
    pub etag: Option<String>,
    pub updated: Option<Timestamp>,
}

impl Event {
    /// Vrai si l'événement chevauche `[from, to)`.
    pub fn overlaps(&self, from: Timestamp, to: Timestamp, tz: &TimeZone) -> bool {
        self.start.to_instant(tz) < to && self.end.to_instant(tz) > from
    }
}

/// Données saisies pour créer un événement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventDraft {
    pub calendar_id: CalendarId,
    pub title: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub start: EventTime,
    pub end: EventTime,
    /// Demander au fournisseur de créer une visio (Google Meet…).
    pub add_video_conference: bool,
    pub reminders: ReminderPolicy,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_day_starts_at_local_midnight() {
        let tz = TimeZone::get("Europe/Paris").unwrap();
        let t = EventTime::AllDay {
            date: jiff::civil::date(2026, 12, 13),
        };
        assert_eq!(
            t.to_instant(&tz),
            "2026-12-12T23:00:00Z".parse::<Timestamp>().unwrap()
        );
    }

    #[test]
    fn reminder_policy_uses_calendar_defaults() {
        let defaults = [10, 30];
        assert_eq!(
            ReminderPolicy::calendar_default().effective(&defaults),
            &[10, 30]
        );
        let custom = ReminderPolicy {
            use_default: false,
            overrides: vec![5],
        };
        assert_eq!(custom.effective(&defaults), &[5]);
    }

    #[test]
    fn only_owner_and_writer_can_write() {
        assert!(AccessRole::Owner.can_write());
        assert!(AccessRole::Writer.can_write());
        assert!(!AccessRole::Reader.can_write());
        assert!(!AccessRole::FreeBusyReader.can_write());
    }
}
