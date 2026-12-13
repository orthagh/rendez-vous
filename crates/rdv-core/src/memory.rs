//! Implémentation en mémoire de [`EventStore`], pour les tests et le
//! prototypage de l'interface.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};

use crate::ids::{AccountId, CalendarId, EventId};
use crate::model::{Account, Calendar, Event, EventStatus};
use crate::ports::{EventChange, EventStore, StoreError, SyncBatch, SyncCursor};

#[derive(Debug, Default)]
struct State {
    accounts: Vec<Account>,
    calendars: Vec<Calendar>,
    events: HashMap<CalendarId, HashMap<EventId, Event>>,
    cursors: HashMap<CalendarId, SyncCursor>,
}

#[derive(Debug, Default)]
pub struct InMemoryStore {
    state: Mutex<State>,
}

impl InMemoryStore {
    fn lock(&self) -> Result<MutexGuard<'_, State>, StoreError> {
        self.state
            .lock()
            .map_err(|_| StoreError("verrou empoisonné".into()))
    }
}

impl EventStore for InMemoryStore {
    fn save_account(&self, account: &Account) -> Result<(), StoreError> {
        let mut s = self.lock()?;
        s.accounts.retain(|a| a.id != account.id);
        s.accounts.push(account.clone());
        Ok(())
    }

    fn accounts(&self) -> Result<Vec<Account>, StoreError> {
        Ok(self.lock()?.accounts.clone())
    }

    fn remove_account(&self, account: &AccountId) -> Result<(), StoreError> {
        let mut s = self.lock()?;
        let gone: Vec<CalendarId> = s
            .calendars
            .iter()
            .filter(|c| &c.account_id == account)
            .map(|c| c.id.clone())
            .collect();
        for id in &gone {
            s.events.remove(id);
            s.cursors.remove(id);
        }
        s.calendars.retain(|c| &c.account_id != account);
        s.accounts.retain(|a| &a.id != account);
        Ok(())
    }

    fn replace_calendars(
        &self,
        account: &AccountId,
        calendars: &[Calendar],
    ) -> Result<(), StoreError> {
        let mut s = self.lock()?;
        let previous: HashMap<CalendarId, bool> = s
            .calendars
            .iter()
            .filter(|c| &c.account_id == account)
            .map(|c| (c.id.clone(), c.visible))
            .collect();
        s.calendars.retain(|c| &c.account_id != account);
        s.calendars.extend(calendars.iter().map(|c| Calendar {
            visible: previous.get(&c.id).copied().unwrap_or(c.visible),
            ..c.clone()
        }));
        Ok(())
    }

    fn calendars(&self) -> Result<Vec<Calendar>, StoreError> {
        Ok(self.lock()?.calendars.clone())
    }

    fn set_calendar_visible(&self, calendar: &CalendarId, visible: bool) -> Result<(), StoreError> {
        let mut s = self.lock()?;
        for c in s.calendars.iter_mut().filter(|c| &c.id == calendar) {
            c.visible = visible;
        }
        Ok(())
    }

    fn sync_cursor(&self, calendar: &CalendarId) -> Result<Option<SyncCursor>, StoreError> {
        Ok(self.lock()?.cursors.get(calendar).cloned())
    }

    fn event(&self, calendar: &CalendarId, id: &EventId) -> Result<Option<Event>, StoreError> {
        Ok(self
            .lock()?
            .events
            .get(calendar)
            .and_then(|events| events.get(id))
            .cloned())
    }

    fn put_event(&self, event: &Event) -> Result<(), StoreError> {
        self.lock()?
            .events
            .entry(event.calendar_id.clone())
            .or_default()
            .insert(event.id.clone(), event.clone());
        Ok(())
    }

    fn remove_event(&self, calendar: &CalendarId, id: &EventId) -> Result<(), StoreError> {
        if let Some(events) = self.lock()?.events.get_mut(calendar) {
            events.remove(id);
        }
        Ok(())
    }

    fn apply_changes(&self, calendar: &CalendarId, batch: &SyncBatch) -> Result<(), StoreError> {
        let mut s = self.lock()?;
        let events = s.events.entry(calendar.clone()).or_default();
        if batch.full_resync {
            events.clear();
        }
        for change in &batch.changes {
            match change {
                EventChange::Upsert(e) if e.status == EventStatus::Cancelled => {
                    events.remove(&e.id);
                }
                EventChange::Upsert(e) => {
                    events.insert(e.id.clone(), e.clone());
                }
                EventChange::Removed(id) => {
                    events.remove(id);
                }
            }
        }
        match &batch.next_cursor {
            Some(cursor) => s.cursors.insert(calendar.clone(), cursor.clone()),
            None => s.cursors.remove(calendar),
        };
        Ok(())
    }

    fn events_between(&self, from: Timestamp, to: Timestamp) -> Result<Vec<Event>, StoreError> {
        let margin = SignedDuration::from_hours(24);
        let from = from.checked_sub(margin).unwrap_or(from);
        let to = to.checked_add(margin).unwrap_or(to);
        let mut out: Vec<Event> = self
            .lock()?
            .events
            .values()
            .flat_map(HashMap::values)
            .filter(|e| e.overlaps(from, to, &TimeZone::UTC))
            .cloned()
            .collect();
        out.sort_by_key(|e| e.start.to_instant(&TimeZone::UTC));
        Ok(out)
    }

    fn search_events(
        &self,
        query: &str,
        near: Timestamp,
        limit: usize,
    ) -> Result<Vec<Event>, StoreError> {
        let needle = crate::ports::search_key(query.trim());
        if needle.is_empty() {
            return Ok(Vec::new());
        }
        let mut out: Vec<Event> = self
            .lock()?
            .events
            .values()
            .flat_map(HashMap::values)
            .filter(|e| crate::ports::event_search_text(e).contains(&needle))
            .cloned()
            .collect();
        out.sort_by_key(|e| {
            (e.start.to_instant(&TimeZone::UTC).as_second() - near.as_second()).abs()
        });
        out.truncate(limit);
        Ok(out)
    }
}
