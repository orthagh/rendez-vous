//! Ports de l'architecture hexagonale : ce que le cœur attend du monde
//! extérieur. Chaque fournisseur (Google aujourd'hui, CalDAV ou Microsoft
//! Graph demain) est un adaptateur de [`CalendarProvider`].

use async_trait::async_trait;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use crate::ids::{AccountId, CalendarId, EventId};
use crate::model::{Account, Calendar, Event, EventDraft, ProviderKind};
use crate::reminders::Alarm;

/// Curseur opaque de synchronisation incrémentale (`syncToken` chez Google,
/// `ctag` ou `sync-token` en CalDAV…).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SyncCursor(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    clippy::large_enum_variant,
    reason = "lots courts, pas de gain à boxer"
)]
pub enum EventChange {
    Upsert(Event),
    Removed(EventId),
}

/// Résultat d'une synchronisation d'agenda.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncBatch {
    pub changes: Vec<EventChange>,
    /// Curseur à présenter au prochain appel.
    pub next_cursor: Option<SyncCursor>,
    /// Vrai si le lot est une resynchronisation complète : le stockage doit
    /// alors oublier les événements locaux de l'agenda avant d'appliquer.
    pub full_resync: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error("authentification requise")]
    Unauthorized,
    #[error("curseur de synchronisation expiré")]
    CursorExpired,
    #[error("l'événement a été modifié ailleurs")]
    Conflict,
    #[error("trop de requêtes, réessayer plus tard")]
    RateLimited { retry_after: Option<SignedDuration> },
    #[error("erreur réseau : {0}")]
    Network(String),
    #[error("{0}")]
    Other(String),
}

#[async_trait]
pub trait CalendarProvider: Send + Sync {
    fn kind(&self) -> ProviderKind;

    async fn list_calendars(&self, account: &Account) -> Result<Vec<Calendar>, ProviderError>;

    /// Changements depuis `cursor`, ou tout l'agenda si `cursor` vaut `None`.
    /// Doit renvoyer [`ProviderError::CursorExpired`] si le curseur n'est plus
    /// accepté : le moteur relance alors une synchronisation complète.
    async fn sync_events(
        &self,
        account: &Account,
        calendar: &CalendarId,
        cursor: Option<&SyncCursor>,
    ) -> Result<SyncBatch, ProviderError>;

    async fn create_event(
        &self,
        account: &Account,
        draft: &EventDraft,
    ) -> Result<Event, ProviderError>;

    /// Met à jour l'événement ; utilise `event.etag` pour refuser d'écraser
    /// une modification concurrente ([`ProviderError::Conflict`]).
    async fn update_event(&self, account: &Account, event: &Event) -> Result<Event, ProviderError>;

    async fn delete_event(
        &self,
        account: &Account,
        calendar: &CalendarId,
        event: &EventId,
        etag: Option<&str>,
    ) -> Result<(), ProviderError>;
}

#[derive(Debug, thiserror::Error)]
#[error("stockage local : {0}")]
pub struct StoreError(pub String);

/// Cache local (source de vérité de l'affichage, fonctionne hors ligne).
pub trait EventStore: Send + Sync {
    fn save_account(&self, account: &Account) -> Result<(), StoreError>;
    fn accounts(&self) -> Result<Vec<Account>, StoreError>;
    /// Oublie un compte, ses agendas, leurs événements et curseurs.
    fn remove_account(&self, account: &AccountId) -> Result<(), StoreError>;

    /// Remplace les agendas d'un compte, en conservant la visibilité choisie
    /// par l'utilisateur pour les agendas déjà connus.
    fn replace_calendars(
        &self,
        account: &AccountId,
        calendars: &[Calendar],
    ) -> Result<(), StoreError>;
    fn calendars(&self) -> Result<Vec<Calendar>, StoreError>;
    fn set_calendar_visible(&self, calendar: &CalendarId, visible: bool) -> Result<(), StoreError>;

    fn sync_cursor(&self, calendar: &CalendarId) -> Result<Option<SyncCursor>, StoreError>;

    /// Un événement du cache.
    fn event(&self, calendar: &CalendarId, id: &EventId) -> Result<Option<Event>, StoreError>;

    /// Enregistre un événement écrit depuis l'appli, sans toucher au curseur
    /// de synchronisation (la prochaine sync le renverra, sans effet).
    fn put_event(&self, event: &Event) -> Result<(), StoreError>;

    /// Retire un événement supprimé depuis l'appli.
    fn remove_event(&self, calendar: &CalendarId, id: &EventId) -> Result<(), StoreError>;

    /// Applique un lot de changements et enregistre son curseur, de façon
    /// atomique.
    fn apply_changes(&self, calendar: &CalendarId, batch: &SyncBatch) -> Result<(), StoreError>;

    /// Événements non annulés susceptibles de chevaucher `[from, to)`.
    /// Les journées entières sont incluses avec une marge d'un jour ; filtrer
    /// ensuite avec [`Event::overlaps`] dans le fuseau d'affichage.
    fn events_between(&self, from: Timestamp, to: Timestamp) -> Result<Vec<Event>, StoreError>;

    /// Événements dont le titre, le lieu ou la description contient `query`
    /// (sans tenir compte de la casse ni des accents) ; au plus `limit`, les
    /// plus proches de `near` d'abord.
    fn search_events(
        &self,
        query: &str,
        near: Timestamp,
        limit: usize,
    ) -> Result<Vec<Event>, StoreError>;
}

/// Forme comparable d'un texte pour la recherche : minuscules, sans accents.
pub fn search_key(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => out.push('a'),
            'é' | 'è' | 'ê' | 'ë' => out.push('e'),
            'î' | 'ï' | 'í' | 'ì' => out.push('i'),
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => out.push('o'),
            'ù' | 'û' | 'ü' | 'ú' => out.push('u'),
            'ÿ' => out.push('y'),
            'ç' => out.push('c'),
            'ñ' => out.push('n'),
            'œ' => out.push_str("oe"),
            'æ' => out.push_str("ae"),
            _ => out.push(c),
        }
    }
    out
}

/// Texte indexé pour [`EventStore::search_events`].
pub fn event_search_text(event: &Event) -> String {
    let mut text = event.title.clone();
    for part in [&event.location, &event.description].into_iter().flatten() {
        text.push('\n');
        text.push_str(part);
    }
    search_key(&text)
}

#[derive(Debug, thiserror::Error)]
#[error("notification : {0}")]
pub struct NotifyError(pub String);

/// Affichage d'un rappel (notification Windows, etc.).
pub trait Notifier: Send + Sync {
    fn notify(&self, alarm: &Alarm) -> Result<(), NotifyError>;
}

#[derive(Debug, thiserror::Error)]
#[error("coffre de secrets : {0}")]
pub struct SecretError(pub String);

/// Stockage des jetons (Gestionnaire d'identification Windows…).
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, SecretError>;
    fn set(&self, key: &str, value: &str) -> Result<(), SecretError>;
    fn delete(&self, key: &str) -> Result<(), SecretError>;
}
