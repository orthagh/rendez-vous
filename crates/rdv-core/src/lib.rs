//! Cœur métier de Rendez-vous.
//!
//! Ce crate ne fait aucune entrée/sortie : il définit le modèle du domaine,
//! les *ports* (traits) que les adaptateurs implémentent (fournisseurs
//! d'agenda, stockage local, notifications, secrets) et la logique pure
//! (détection des visios, calcul des rappels, orchestration de la sync).

pub mod ids;
pub mod meeting;
pub mod memory;
pub mod model;
pub mod ports;
pub mod reminders;
pub mod sync;

pub use ids::{AccountId, CalendarId, EventId};
pub use meeting::{Conference, ConferenceKind};
pub use model::{
    AccessRole, Account, Calendar, Event, EventDraft, EventKind, EventStatus, EventTime,
    ProviderKind, ReminderPolicy,
};
