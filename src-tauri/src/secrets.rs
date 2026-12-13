//! Adaptateur [`SecretStore`] : Gestionnaire d'identification Windows.

use rdv_core::ports::{SecretError, SecretStore};

/// Nom de service des entrées (« Rendez-vous » dans le gestionnaire).
const SERVICE: &str = "Rendez-vous";

fn secret_err(e: impl std::fmt::Display) -> SecretError {
    SecretError(e.to_string())
}

#[cfg(windows)]
pub use windows_impl::CredentialManager;

#[cfg(windows)]
mod windows_impl {
    use std::sync::Arc;

    use keyring_core::{CredentialStore, Entry, Error};

    use super::{SERVICE, SecretError, SecretStore, secret_err};

    pub struct CredentialManager {
        store: Arc<CredentialStore>,
    }

    impl std::fmt::Debug for CredentialManager {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("CredentialManager")
        }
    }

    impl CredentialManager {
        pub fn new() -> Result<Self, SecretError> {
            let store: Arc<CredentialStore> =
                windows_native_keyring_store::Store::new().map_err(secret_err)?;
            Ok(Self { store })
        }

        fn entry(&self, key: &str) -> Result<Entry, SecretError> {
            Entry::new_in_store(&self.store, SERVICE, key).map_err(secret_err)
        }
    }

    impl SecretStore for CredentialManager {
        fn get(&self, key: &str) -> Result<Option<String>, SecretError> {
            match self.entry(key)?.get_password() {
                Ok(secret) => Ok(Some(secret)),
                Err(Error::NoEntry) => Ok(None),
                Err(e) => Err(secret_err(e)),
            }
        }

        fn set(&self, key: &str, value: &str) -> Result<(), SecretError> {
            self.entry(key)?.set_password(value).map_err(secret_err)
        }

        fn delete(&self, key: &str) -> Result<(), SecretError> {
            match self.entry(key)?.delete_credential() {
                Ok(()) | Err(Error::NoEntry) => Ok(()),
                Err(e) => Err(secret_err(e)),
            }
        }
    }
}

/// Hors Windows (pas encore de build) : secrets en mémoire, perdus à la
/// fermeture.
#[cfg(not(windows))]
#[derive(Debug, Default)]
pub struct CredentialManager(std::sync::Mutex<std::collections::HashMap<String, String>>);

#[cfg(not(windows))]
impl CredentialManager {
    pub fn new() -> Result<Self, SecretError> {
        log::warn!("coffre de secrets non persistant sur cette plateforme ({SERVICE})");
        Ok(Self::default())
    }
}

#[cfg(not(windows))]
impl SecretStore for CredentialManager {
    fn get(&self, key: &str) -> Result<Option<String>, SecretError> {
        Ok(self.0.lock().map_err(secret_err)?.get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), SecretError> {
        self.0
            .lock()
            .map_err(secret_err)?
            .insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<(), SecretError> {
        self.0.lock().map_err(secret_err)?.remove(key);
        Ok(())
    }
}
