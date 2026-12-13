//! Adaptateur Google Calendar (API v3) : OAuth de bureau (loopback + PKCE),
//! client HTTP et traduction vers le domaine. Implémente
//! [`rdv_core::ports::CalendarProvider`].

pub mod api;
pub mod auth;
pub mod client;
pub mod mapping;
pub mod oauth;

pub use auth::{GoogleAuth, http_client};
pub use client::GoogleProvider;
pub use mapping::{calendar_key, google_calendar_id};
pub use oauth::{AuthError, ClientCredentials, Endpoints, PendingLogin};
