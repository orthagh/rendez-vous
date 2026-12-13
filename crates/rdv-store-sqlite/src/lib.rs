//! Cache local SQLite : implémentation de [`EventStore`].
//!
//! Les objets du domaine sont stockés en JSON ; seules les colonnes utiles
//! aux requêtes (bornes temporelles, visibilité) sont extraites.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use rdv_core::ports::{
    EventChange, EventStore, StoreError, SyncBatch, SyncCursor, event_search_text, search_key,
};
use rdv_core::{Account, AccountId, Calendar, CalendarId, Event, EventId, EventStatus};
use rusqlite::{Connection, OptionalExtension, params};

/// Migrations, appliquées dans l'ordre ; `PRAGMA user_version` mémorise la
/// dernière appliquée. Ne jamais modifier une migration publiée.
const MIGRATIONS: &[&str] = &[
    r"
    CREATE TABLE accounts (
        id   TEXT PRIMARY KEY,
        json TEXT NOT NULL
    );
    CREATE TABLE calendars (
        id         TEXT PRIMARY KEY,
        account_id TEXT NOT NULL,
        visible    INTEGER NOT NULL,
        json       TEXT NOT NULL
    );
    CREATE TABLE events (
        calendar_id TEXT NOT NULL,
        id          TEXT NOT NULL,
        start_key   INTEGER NOT NULL,
        end_key     INTEGER NOT NULL,
        json        TEXT NOT NULL,
        PRIMARY KEY (calendar_id, id)
    );
    CREATE INDEX events_by_time ON events (start_key, end_key);
    CREATE TABLE sync_cursors (
        calendar_id TEXT PRIMARY KEY,
        cursor      TEXT NOT NULL
    );
",
    r"
    -- Recherche plein texte simple, et nature des événements : on oublie les
    -- curseurs pour forcer une synchronisation complète qui remplit les deux.
    ALTER TABLE events ADD COLUMN search TEXT NOT NULL DEFAULT '';
    DELETE FROM sync_cursors;
",
];

#[derive(Debug)]
pub struct SqliteStore {
    conn: Mutex<Connection>,
}

const UPSERT_EVENT: &str = "INSERT INTO events (calendar_id, id, start_key, end_key, json, search)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6)
     ON CONFLICT (calendar_id, id) DO UPDATE SET
        start_key = excluded.start_key,
        end_key = excluded.end_key,
        json = excluded.json,
        search = excluded.search";

fn err(e: impl std::fmt::Display) -> StoreError {
    StoreError(e.to_string())
}

impl SqliteStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let conn = Connection::open(path).map_err(err)?;
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(err)?;
        Self::init(conn)
    }

    pub fn open_in_memory() -> Result<Self, StoreError> {
        Self::init(Connection::open_in_memory().map_err(err)?)
    }

    fn init(mut conn: Connection) -> Result<Self, StoreError> {
        conn.pragma_update(None, "foreign_keys", "ON")
            .map_err(err)?;
        migrate(&mut conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> Result<MutexGuard<'_, Connection>, StoreError> {
        self.conn.lock().map_err(|_| err("verrou empoisonné"))
    }
}

fn migrate(conn: &mut Connection) -> Result<(), StoreError> {
    let version: i64 = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(err)?;
    let current = usize::try_from(version).map_err(err)?;
    if current > MIGRATIONS.len() {
        return Err(err(format!(
            "base créée par une version plus récente (schéma {current})"
        )));
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current) {
        let tx = conn.transaction().map_err(err)?;
        tx.execute_batch(sql).map_err(err)?;
        let next = i64::try_from(index + 1).map_err(err)?;
        tx.pragma_update(None, "user_version", next).map_err(err)?;
        tx.commit().map_err(err)?;
    }
    Ok(())
}

fn time_key(event: &Event) -> (i64, i64) {
    // Journées entières : minuit UTC ; `events_between` élargit d'un jour.
    (
        event.start.to_instant(&TimeZone::UTC).as_second(),
        event.end.to_instant(&TimeZone::UTC).as_second(),
    )
}

fn decode<T: serde::de::DeserializeOwned>(json: &str) -> Result<T, StoreError> {
    serde_json::from_str(json).map_err(err)
}

impl EventStore for SqliteStore {
    fn save_account(&self, account: &Account) -> Result<(), StoreError> {
        let json = serde_json::to_string(account).map_err(err)?;
        self.conn()?
            .execute(
                "INSERT INTO accounts (id, json) VALUES (?1, ?2)
                 ON CONFLICT (id) DO UPDATE SET json = excluded.json",
                params![account.id.as_str(), json],
            )
            .map_err(err)?;
        Ok(())
    }

    fn accounts(&self) -> Result<Vec<Account>, StoreError> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare("SELECT json FROM accounts ORDER BY rowid")
            .map_err(err)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(err)?;
        rows.map(|json| decode(&json.map_err(err)?)).collect()
    }

    fn remove_account(&self, account: &AccountId) -> Result<(), StoreError> {
        let mut conn = self.conn()?;
        let tx = conn.transaction().map_err(err)?;
        for table in ["events", "sync_cursors"] {
            tx.execute(
                &format!(
                    "DELETE FROM {table} WHERE calendar_id IN
                        (SELECT id FROM calendars WHERE account_id = ?1)"
                ),
                params![account.as_str()],
            )
            .map_err(err)?;
        }
        tx.execute(
            "DELETE FROM calendars WHERE account_id = ?1",
            params![account.as_str()],
        )
        .map_err(err)?;
        tx.execute(
            "DELETE FROM accounts WHERE id = ?1",
            params![account.as_str()],
        )
        .map_err(err)?;
        tx.commit().map_err(err)
    }

    fn replace_calendars(
        &self,
        account: &AccountId,
        calendars: &[Calendar],
    ) -> Result<(), StoreError> {
        let mut conn = self.conn()?;
        let tx = conn.transaction().map_err(err)?;
        {
            let mut visible_of = tx
                .prepare("SELECT visible FROM calendars WHERE id = ?1 AND account_id = ?2")
                .map_err(err)?;
            let mut upsert = tx
                .prepare(
                    "INSERT INTO calendars (id, account_id, visible, json) VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT (id) DO UPDATE SET
                        account_id = excluded.account_id,
                        visible = excluded.visible,
                        json = excluded.json",
                )
                .map_err(err)?;
            for calendar in calendars {
                let visible: bool = visible_of
                    .query_row(params![calendar.id.as_str(), account.as_str()], |r| {
                        r.get(0)
                    })
                    .optional()
                    .map_err(err)?
                    .unwrap_or(calendar.visible);
                let stored = Calendar {
                    visible,
                    ..calendar.clone()
                };
                let json = serde_json::to_string(&stored).map_err(err)?;
                upsert
                    .execute(params![
                        calendar.id.as_str(),
                        account.as_str(),
                        visible,
                        json
                    ])
                    .map_err(err)?;
            }
        }
        // Agendas disparus : on oublie aussi leurs événements et curseurs.
        let keep: Vec<&str> = calendars.iter().map(|c| c.id.as_str()).collect();
        let keep_json = serde_json::to_string(&keep).map_err(err)?;
        for table in ["events", "sync_cursors"] {
            tx.execute(
                &format!(
                    "DELETE FROM {table} WHERE calendar_id IN (
                        SELECT id FROM calendars WHERE account_id = ?1
                        AND id NOT IN (SELECT value FROM json_each(?2)))"
                ),
                params![account.as_str(), keep_json],
            )
            .map_err(err)?;
        }
        tx.execute(
            "DELETE FROM calendars WHERE account_id = ?1
             AND id NOT IN (SELECT value FROM json_each(?2))",
            params![account.as_str(), keep_json],
        )
        .map_err(err)?;
        tx.commit().map_err(err)
    }

    fn calendars(&self) -> Result<Vec<Calendar>, StoreError> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare("SELECT json, visible FROM calendars ORDER BY rowid")
            .map_err(err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
            })
            .map_err(err)?;
        rows.map(|row| {
            let (json, visible) = row.map_err(err)?;
            Ok(Calendar {
                visible,
                ..decode(&json)?
            })
        })
        .collect()
    }

    fn set_calendar_visible(&self, calendar: &CalendarId, visible: bool) -> Result<(), StoreError> {
        self.conn()?
            .execute(
                "UPDATE calendars SET visible = ?2 WHERE id = ?1",
                params![calendar.as_str(), visible],
            )
            .map_err(err)?;
        Ok(())
    }

    fn sync_cursor(&self, calendar: &CalendarId) -> Result<Option<SyncCursor>, StoreError> {
        self.conn()?
            .query_row(
                "SELECT cursor FROM sync_cursors WHERE calendar_id = ?1",
                params![calendar.as_str()],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map(|c| c.map(SyncCursor))
            .map_err(err)
    }

    fn event(&self, calendar: &CalendarId, id: &EventId) -> Result<Option<Event>, StoreError> {
        let json = self
            .conn()?
            .query_row(
                "SELECT json FROM events WHERE calendar_id = ?1 AND id = ?2",
                params![calendar.as_str(), id.as_str()],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(err)?;
        json.as_deref().map(decode).transpose()
    }

    fn put_event(&self, event: &Event) -> Result<(), StoreError> {
        let (start, end) = time_key(event);
        let json = serde_json::to_string(event).map_err(err)?;
        self.conn()?
            .execute(
                UPSERT_EVENT,
                params![
                    event.calendar_id.as_str(),
                    event.id.as_str(),
                    start,
                    end,
                    json,
                    event_search_text(event)
                ],
            )
            .map_err(err)?;
        Ok(())
    }

    fn remove_event(&self, calendar: &CalendarId, id: &EventId) -> Result<(), StoreError> {
        self.conn()?
            .execute(
                "DELETE FROM events WHERE calendar_id = ?1 AND id = ?2",
                params![calendar.as_str(), id.as_str()],
            )
            .map_err(err)?;
        Ok(())
    }

    fn apply_changes(&self, calendar: &CalendarId, batch: &SyncBatch) -> Result<(), StoreError> {
        let mut conn = self.conn()?;
        let tx = conn.transaction().map_err(err)?;
        let cal = calendar.as_str();
        if batch.full_resync {
            tx.execute("DELETE FROM events WHERE calendar_id = ?1", params![cal])
                .map_err(err)?;
        }
        {
            let mut upsert = tx.prepare(UPSERT_EVENT).map_err(err)?;
            let mut delete = tx
                .prepare("DELETE FROM events WHERE calendar_id = ?1 AND id = ?2")
                .map_err(err)?;
            for change in &batch.changes {
                match change {
                    EventChange::Upsert(e) if e.status == EventStatus::Cancelled => {
                        delete.execute(params![cal, e.id.as_str()]).map_err(err)?;
                    }
                    EventChange::Upsert(e) => {
                        let (start, end) = time_key(e);
                        let json = serde_json::to_string(e).map_err(err)?;
                        upsert
                            .execute(params![
                                cal,
                                e.id.as_str(),
                                start,
                                end,
                                json,
                                event_search_text(e)
                            ])
                            .map_err(err)?;
                    }
                    EventChange::Removed(id) => {
                        delete.execute(params![cal, id.as_str()]).map_err(err)?;
                    }
                }
            }
        }
        match &batch.next_cursor {
            Some(cursor) => tx.execute(
                "INSERT INTO sync_cursors (calendar_id, cursor) VALUES (?1, ?2)
                 ON CONFLICT (calendar_id) DO UPDATE SET cursor = excluded.cursor",
                params![cal, cursor.0],
            ),
            None => tx.execute(
                "DELETE FROM sync_cursors WHERE calendar_id = ?1",
                params![cal],
            ),
        }
        .map_err(err)?;
        tx.commit().map_err(err)
    }

    fn events_between(&self, from: Timestamp, to: Timestamp) -> Result<Vec<Event>, StoreError> {
        let margin = SignedDuration::from_hours(24);
        let from = from.checked_sub(margin).unwrap_or(from).as_second();
        let to = to.checked_add(margin).unwrap_or(to).as_second();
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT json FROM events WHERE start_key < ?2 AND end_key > ?1
                 ORDER BY start_key, end_key",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map(params![from, to], |row| row.get::<_, String>(0))
            .map_err(err)?;
        rows.map(|json| decode(&json.map_err(err)?)).collect()
    }

    fn search_events(
        &self,
        query: &str,
        near: Timestamp,
        limit: usize,
    ) -> Result<Vec<Event>, StoreError> {
        let needle = search_key(query.trim());
        if needle.is_empty() {
            return Ok(Vec::new());
        }
        let pattern = format!(
            "%{}%",
            needle
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        );
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT json FROM events WHERE search LIKE ?1 ESCAPE '\\'
                 ORDER BY abs(start_key - ?2) LIMIT ?3",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map(params![pattern, near.as_second(), limit], |row| {
                row.get::<_, String>(0)
            })
            .map_err(err)?;
        rows.map(|json| decode(&json.map_err(err)?)).collect()
    }
}

#[cfg(test)]
mod tests {
    use rdv_core::model::{AccessRole, EventTime, ProviderKind, ReminderPolicy};

    use super::*;

    fn ts(s: &str) -> Timestamp {
        s.parse().unwrap()
    }

    fn calendar(id: &str, account: &str) -> Calendar {
        Calendar {
            id: CalendarId::new(id),
            account_id: AccountId::new(account),
            name: id.into(),
            color: "#33d17a".into(),
            access_role: AccessRole::Reader,
            primary: false,
            visible: true,
            default_reminders: vec![30],
        }
    }

    fn event(id: &str, start: EventTime, end: EventTime) -> Event {
        Event {
            id: EventId::new(id),
            calendar_id: CalendarId::new("perso"),
            title: id.into(),
            description: Some("Notes".into()),
            location: None,
            start,
            end,
            status: EventStatus::Confirmed,
            conference: None,
            reminders: ReminderPolicy::calendar_default(),
            recurring_event_id: None,
            html_link: None,
            kind: rdv_core::model::EventKind::Default,
            etag: Some("\"1\"".into()),
            updated: None,
        }
    }

    fn at(s: &str) -> EventTime {
        EventTime::At {
            instant: ts(s),
            tz: Some("Europe/Paris".into()),
        }
    }

    fn batch(changes: Vec<EventChange>, cursor: &str, full: bool) -> SyncBatch {
        SyncBatch {
            changes,
            next_cursor: Some(SyncCursor(cursor.into())),
            full_resync: full,
        }
    }

    #[test]
    fn migrations_are_idempotent_on_reopen() {
        let dir = std::env::temp_dir().join(format!("rdv-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("cache.sqlite");
        let account = Account {
            id: AccountId::new("moi@example.com"),
            provider: ProviderKind::Google,
            email: "moi@example.com".into(),
            label: "Perso".into(),
        };
        SqliteStore::open(&path)
            .unwrap()
            .save_account(&account)
            .unwrap();
        let reopened = SqliteStore::open(&path).unwrap();
        assert_eq!(reopened.accounts().unwrap(), vec![account]);
        drop(reopened);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn replace_calendars_keeps_user_visibility_and_drops_removed() {
        let store = SqliteStore::open_in_memory().unwrap();
        let acc = AccountId::new("moi@example.com");
        store
            .replace_calendars(
                &acc,
                &[
                    calendar("perso", "moi@example.com"),
                    calendar("vieux", "moi@example.com"),
                ],
            )
            .unwrap();
        store
            .apply_changes(
                &CalendarId::new("vieux"),
                &batch(
                    vec![EventChange::Upsert(event(
                        "x",
                        at("2026-12-14T09:00:00Z"),
                        at("2026-12-14T10:00:00Z"),
                    ))],
                    "t",
                    true,
                ),
            )
            .unwrap();
        store
            .set_calendar_visible(&CalendarId::new("perso"), false)
            .unwrap();

        store
            .replace_calendars(
                &acc,
                &[
                    calendar("perso", "moi@example.com"),
                    calendar("famille", "moi@example.com"),
                ],
            )
            .unwrap();

        let cals = store.calendars().unwrap();
        let names: Vec<_> = cals.iter().map(|c| (c.id.as_str(), c.visible)).collect();
        assert_eq!(names, [("perso", false), ("famille", true)]);
        assert_eq!(store.sync_cursor(&CalendarId::new("vieux")).unwrap(), None);
        let remaining = store
            .events_between(ts("2026-12-01T00:00:00Z"), ts("2027-01-01T00:00:00Z"))
            .unwrap();
        assert_eq!(remaining, []);
    }

    #[test]
    fn applies_incremental_changes_and_queries_by_time() {
        let store = SqliteStore::open_in_memory().unwrap();
        let cal = CalendarId::new("perso");
        let all_day = EventTime::AllDay {
            date: jiff::civil::date(2026, 12, 25),
        };
        let all_day_end = EventTime::AllDay {
            date: jiff::civil::date(2026, 12, 26),
        };
        store
            .apply_changes(
                &cal,
                &batch(
                    vec![
                        EventChange::Upsert(event("noël", all_day, all_day_end)),
                        EventChange::Upsert(event(
                            "dentiste",
                            at("2026-12-14T09:00:00Z"),
                            at("2026-12-14T09:30:00Z"),
                        )),
                        EventChange::Upsert(event(
                            "à supprimer",
                            at("2026-12-14T11:00:00Z"),
                            at("2026-12-14T12:00:00Z"),
                        )),
                    ],
                    "t1",
                    true,
                ),
            )
            .unwrap();

        let mut cancelled = event(
            "dentiste",
            at("2026-12-14T09:00:00Z"),
            at("2026-12-14T09:30:00Z"),
        );
        cancelled.status = EventStatus::Cancelled;
        store
            .apply_changes(
                &cal,
                &batch(
                    vec![
                        EventChange::Upsert(cancelled),
                        EventChange::Removed(EventId::new("à supprimer")),
                        EventChange::Upsert(event(
                            "kiné",
                            at("2026-12-15T17:00:00Z"),
                            at("2026-12-15T18:00:00Z"),
                        )),
                    ],
                    "t2",
                    false,
                ),
            )
            .unwrap();

        let titles = |from: &str, to: &str| -> Vec<String> {
            store
                .events_between(ts(from), ts(to))
                .unwrap()
                .into_iter()
                .map(|e| e.title)
                .collect()
        };
        assert_eq!(
            titles("2026-12-14T00:00:00Z", "2026-12-16T00:00:00Z"),
            ["kiné"]
        );
        assert_eq!(
            titles("2026-12-25T00:00:00Z", "2026-12-26T00:00:00Z"),
            ["noël"]
        );
        assert_eq!(
            store.sync_cursor(&cal).unwrap(),
            Some(SyncCursor("t2".into()))
        );

        let stored = &store
            .events_between(ts("2026-12-15T00:00:00Z"), ts("2026-12-16T00:00:00Z"))
            .unwrap()[0];
        assert_eq!(stored.etag.as_deref(), Some("\"1\""));
        assert_eq!(stored.start, at("2026-12-15T17:00:00Z"));
    }

    #[test]
    fn full_resync_purges_previous_events() {
        let store = SqliteStore::open_in_memory().unwrap();
        let cal = CalendarId::new("perso");
        let e = |id: &str| {
            EventChange::Upsert(event(
                id,
                at("2026-12-14T09:00:00Z"),
                at("2026-12-14T10:00:00Z"),
            ))
        };
        store
            .apply_changes(&cal, &batch(vec![e("ancien")], "t1", true))
            .unwrap();
        store
            .apply_changes(&cal, &batch(vec![e("nouveau")], "t2", true))
            .unwrap();
        let ids: Vec<_> = store
            .events_between(ts("2026-12-14T00:00:00Z"), ts("2026-12-15T00:00:00Z"))
            .unwrap()
            .into_iter()
            .map(|e| e.id.to_string())
            .collect();
        assert_eq!(ids, ["nouveau"]);
    }

    #[test]
    fn remove_account_forgets_its_calendars_and_events() {
        let store = SqliteStore::open_in_memory().unwrap();
        let acc = AccountId::new("moi@example.com");
        store
            .save_account(&Account {
                id: acc.clone(),
                provider: ProviderKind::Google,
                email: "moi@example.com".into(),
                label: "Perso".into(),
            })
            .unwrap();
        store
            .replace_calendars(&acc, &[calendar("perso", "moi@example.com")])
            .unwrap();
        let e = EventChange::Upsert(event(
            "rdv",
            at("2026-12-14T09:00:00Z"),
            at("2026-12-14T10:00:00Z"),
        ));
        store
            .apply_changes(&CalendarId::new("perso"), &batch(vec![e], "t1", true))
            .unwrap();

        store.remove_account(&acc).unwrap();

        assert_eq!(store.accounts().unwrap(), []);
        assert_eq!(store.calendars().unwrap(), []);
        assert_eq!(store.sync_cursor(&CalendarId::new("perso")).unwrap(), None);
        assert_eq!(
            store
                .events_between(ts("2026-12-14T00:00:00Z"), ts("2026-12-15T00:00:00Z"))
                .unwrap(),
            []
        );
    }

    #[test]
    fn search_ignores_case_and_accents_and_prefers_nearby_events() {
        let store = SqliteStore::open_in_memory().unwrap();
        let mut far = event(
            "loin",
            at("2020-01-01T09:00:00Z"),
            at("2020-01-01T10:00:00Z"),
        );
        far.title = "Réunion d'équipe".into();
        let mut near = event(
            "proche",
            at("2026-12-14T09:00:00Z"),
            at("2026-12-14T10:00:00Z"),
        );
        near.title = "Point".into();
        near.location = Some("Salle des RÉUNIONS".into());
        let mut other = event(
            "autre",
            at("2026-12-14T11:00:00Z"),
            at("2026-12-14T12:00:00Z"),
        );
        other.title = "100% _jokers_".into();
        for e in [&far, &near, &other] {
            store.put_event(e).unwrap();
        }
        let ids = |q: &str, limit| {
            store
                .search_events(q, ts("2026-12-13T00:00:00Z"), limit)
                .unwrap()
                .into_iter()
                .map(|e| e.id.as_str().to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("reunion", 10), ["proche", "loin"]);
        assert_eq!(ids("REUNION", 1), ["proche"]);
        assert_eq!(ids("%", 10), ["autre"]);
        assert_eq!(ids("_j", 10), ["autre"]);
        assert_eq!(ids("  ", 10), Vec::<String>::new());
    }

    #[test]
    fn put_and_remove_single_event_keep_cursor() {
        let store = SqliteStore::open_in_memory().unwrap();
        let cal = CalendarId::new("perso");
        store
            .apply_changes(&cal, &batch(Vec::new(), "t1", true))
            .unwrap();
        let mut e = event(
            "nouveau",
            at("2026-12-14T09:00:00Z"),
            at("2026-12-14T10:00:00Z"),
        );
        store.put_event(&e).unwrap();
        e.title = "Renommé".into();
        store.put_event(&e).unwrap();
        let id = EventId::new("nouveau");
        assert_eq!(
            store.event(&cal, &id).unwrap().map(|e| e.title),
            Some("Renommé".to_owned())
        );
        store.remove_event(&cal, &id).unwrap();
        assert_eq!(store.event(&cal, &id).unwrap(), None);
        assert_eq!(
            store.sync_cursor(&cal).unwrap(),
            Some(SyncCursor("t1".into()))
        );
    }
}
