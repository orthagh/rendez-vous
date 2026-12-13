//! Orchestration de la synchronisation fournisseur → cache local.

use crate::ids::CalendarId;
use crate::model::Account;
use crate::ports::{CalendarProvider, EventStore, ProviderError, StoreError, SyncBatch};

#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error(transparent)]
    Provider(#[from] ProviderError),
    #[error(transparent)]
    Store(#[from] StoreError),
}

/// Bilan d'une synchronisation de compte.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncReport {
    pub calendars: usize,
    pub changes: usize,
    pub full_resyncs: usize,
    /// Agendas en échec (les autres ont quand même été synchronisés).
    pub failed: Vec<(CalendarId, String)>,
}

/// Synchronise tous les agendas d'un compte.
///
/// Une erreur sur la liste des agendas interrompt tout ; une erreur sur un
/// agenda est consignée dans le rapport sans bloquer les autres.
pub async fn sync_account(
    provider: &dyn CalendarProvider,
    store: &dyn EventStore,
    account: &Account,
) -> Result<SyncReport, SyncError> {
    let calendars = provider.list_calendars(account).await?;
    store.replace_calendars(&account.id, &calendars)?;

    let mut report = SyncReport {
        calendars: calendars.len(),
        ..SyncReport::default()
    };
    for calendar in &calendars {
        match sync_calendar(provider, store, account, &calendar.id).await {
            Ok(batch) => {
                report.changes += batch.changes.len();
                report.full_resyncs += usize::from(batch.full_resync);
            }
            Err(SyncError::Provider(ProviderError::Unauthorized)) => {
                return Err(ProviderError::Unauthorized.into());
            }
            Err(err) => report.failed.push((calendar.id.clone(), err.to_string())),
        }
    }
    Ok(report)
}

async fn sync_calendar(
    provider: &dyn CalendarProvider,
    store: &dyn EventStore,
    account: &Account,
    calendar: &CalendarId,
) -> Result<SyncBatch, SyncError> {
    let cursor = store.sync_cursor(calendar)?;
    let batch = match provider
        .sync_events(account, calendar, cursor.as_ref())
        .await
    {
        Ok(batch) => SyncBatch {
            full_resync: batch.full_resync || cursor.is_none(),
            ..batch
        },
        Err(ProviderError::CursorExpired) => SyncBatch {
            full_resync: true,
            ..provider.sync_events(account, calendar, None).await?
        },
        Err(err) => return Err(err.into()),
    };
    store.apply_changes(calendar, &batch)?;
    Ok(batch)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use async_trait::async_trait;
    use jiff::Timestamp;

    use super::*;
    use crate::ids::{AccountId, EventId};
    use crate::memory::InMemoryStore;
    use crate::model::{
        AccessRole, Calendar, Event, EventDraft, EventStatus, EventTime, ProviderKind,
        ReminderPolicy,
    };
    use crate::ports::{EventChange, SyncCursor};

    fn account() -> Account {
        Account {
            id: AccountId::new("moi@example.com"),
            provider: ProviderKind::Google,
            email: "moi@example.com".into(),
            label: "Perso".into(),
        }
    }

    fn calendar(id: &str) -> Calendar {
        Calendar {
            id: CalendarId::new(id),
            account_id: AccountId::new("moi@example.com"),
            name: id.into(),
            color: "#3584e4".into(),
            access_role: AccessRole::Owner,
            primary: false,
            visible: true,
            default_reminders: vec![10],
        }
    }

    fn event(id: &str, cal: &str) -> Event {
        let at = |s: &str| EventTime::At {
            instant: s.parse().unwrap(),
            tz: None,
        };
        Event {
            id: EventId::new(id),
            calendar_id: CalendarId::new(cal),
            title: id.into(),
            description: None,
            location: None,
            start: at("2026-12-14T09:00:00Z"),
            end: at("2026-12-14T10:00:00Z"),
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

    /// Faux fournisseur : un agenda « famille » dont le curseur a expiré.
    #[derive(Debug, Default)]
    struct FakeProvider {
        calls: Mutex<Vec<(String, Option<String>)>>,
    }

    #[async_trait]
    impl CalendarProvider for FakeProvider {
        fn kind(&self) -> ProviderKind {
            ProviderKind::Google
        }

        async fn list_calendars(&self, _: &Account) -> Result<Vec<Calendar>, ProviderError> {
            Ok(vec![
                calendar("perso"),
                calendar("famille"),
                calendar("cassé"),
            ])
        }

        async fn sync_events(
            &self,
            _: &Account,
            cal: &CalendarId,
            cursor: Option<&SyncCursor>,
        ) -> Result<SyncBatch, ProviderError> {
            self.calls
                .lock()
                .unwrap()
                .push((cal.to_string(), cursor.map(|c| c.0.clone())));
            match (cal.as_str(), cursor) {
                ("cassé", _) => Err(ProviderError::Network("timeout".into())),
                ("famille", Some(_)) => Err(ProviderError::CursorExpired),
                (name, _) => Ok(SyncBatch {
                    changes: vec![EventChange::Upsert(event(&format!("{name}-1"), name))],
                    next_cursor: Some(SyncCursor(format!("{name}-token"))),
                    full_resync: false,
                }),
            }
        }

        async fn create_event(&self, _: &Account, _: &EventDraft) -> Result<Event, ProviderError> {
            unimplemented!()
        }

        async fn update_event(&self, _: &Account, _: &Event) -> Result<Event, ProviderError> {
            unimplemented!()
        }

        async fn delete_event(
            &self,
            _: &Account,
            _: &CalendarId,
            _: &EventId,
            _: Option<&str>,
        ) -> Result<(), ProviderError> {
            unimplemented!()
        }
    }

    #[tokio::test]
    async fn syncs_each_calendar_and_recovers_from_expired_cursor() {
        let provider = FakeProvider::default();
        let store = InMemoryStore::default();
        store
            .apply_changes(
                &CalendarId::new("famille"),
                &SyncBatch {
                    changes: vec![EventChange::Upsert(event("obsolète", "famille"))],
                    next_cursor: Some(SyncCursor("vieux".into())),
                    full_resync: true,
                },
            )
            .unwrap();

        let report = sync_account(&provider, &store, &account()).await.unwrap();

        assert_eq!(report.calendars, 3);
        assert_eq!(report.changes, 2);
        assert_eq!(report.full_resyncs, 2);
        assert_eq!(report.failed.len(), 1);
        assert_eq!(report.failed[0].0, CalendarId::new("cassé"));

        let calls = provider.calls.lock().unwrap().clone();
        assert!(calls.contains(&("famille".into(), Some("vieux".into()))));
        assert!(calls.contains(&("famille".into(), None)));

        let ids: Vec<_> = store
            .events_between(
                "2026-12-14T00:00:00Z".parse::<Timestamp>().unwrap(),
                "2026-12-15T00:00:00Z".parse::<Timestamp>().unwrap(),
            )
            .unwrap()
            .into_iter()
            .map(|e| e.id.to_string())
            .collect();
        assert!(ids.contains(&"famille-1".to_owned()));
        assert!(
            !ids.contains(&"obsolète".to_owned()),
            "la resync complète purge"
        );
        assert_eq!(
            store.sync_cursor(&CalendarId::new("famille")).unwrap(),
            Some(SyncCursor("famille-token".into()))
        );
    }
}
