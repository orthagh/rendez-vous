//! Identifiants typés : impossible de passer un `EventId` là où un
//! `CalendarId` est attendu.

use std::fmt;

use serde::{Deserialize, Serialize};

macro_rules! string_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Self {
                Self(value.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self::new(value)
            }
        }
    };
}

string_id!(
    /// Compte chez un fournisseur (ex. une adresse Google).
    AccountId
);
string_id!(
    /// Agenda, unique globalement : un adaptateur dont les identifiants ne
    /// sont uniques que par compte doit les préfixer.
    CalendarId
);
string_id!(
    /// Événement (ou occurrence d'un événement récurrent).
    EventId
);
