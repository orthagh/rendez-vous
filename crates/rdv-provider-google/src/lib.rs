//! Adaptateur Google Calendar (API v3).
//!
//! M0 : traduction entre les ressources JSON de l'API et le domaine.
//! M1 : client HTTP, OAuth (loopback + PKCE) et implémentation de
//! [`rdv_core::ports::CalendarProvider`].

pub mod api;
pub mod mapping;

pub use mapping::{calendar_key, google_calendar_id};
