//! Domain wrappers — [`KeyValueStore`], [`EventLog`], [`FlagSet`],
//! [`SettingStore`] — that own a borrow of [`PersistenceDatabase`] and
//! expose the domain-specific SQL behind clean method names. Acquired
//! via the matching accessors on the database resource.
//!
//! None of these layers hold state of their own; they are thin views
//! over the shared connection. Delete a layer's wrapper struct and
//! accessor here and the matching `CREATE TABLE` in
//! `migrations/0001_initial.sql` if the application does not use it.

use std::collections::HashMap;

use rusqlite::OptionalExtension;
use serde::{Serialize, de::DeserializeOwned};

use crate::database::PersistenceDatabase;
use crate::error::PersistenceResult;
use crate::settings::SettingKey;

impl PersistenceDatabase {
    /// Typed key-value store over the `app_meta` table. Values are
    /// JSON-encoded via `serde_json`.
    pub fn key_value(&self) -> KeyValueStore<'_> {
        KeyValueStore { database: self }
    }

    /// Append-only event log over the `events` table. Useful for
    /// diagnostics buffers, telemetry queues, replay seeds.
    pub fn events(&self) -> EventLog<'_> {
        EventLog { database: self }
    }

    /// Named-boolean store over the `flags` table. Useful for
    /// onboarding gates, "seen once" markers, and achievement-style
    /// state.
    pub fn flags(&self) -> FlagSet<'_> {
        FlagSet { database: self }
    }

    /// Typed-key settings store over the `settings` table. Backs the
    /// load and write-through paths in [`crate::SettingsResource`];
    /// application code normally goes through the resource rather than
    /// this accessor directly.
    pub fn settings(&self) -> SettingStore<'_> {
        SettingStore { database: self }
    }
}

pub struct KeyValueStore<'database> {
    database: &'database PersistenceDatabase,
}

impl<'database> KeyValueStore<'database> {
    /// Fetch and JSON-decode the value at `key`, or `None` if absent.
    pub fn get<ValueType: DeserializeOwned>(
        &self,
        key: &str,
    ) -> PersistenceResult<Option<ValueType>> {
        let raw: Option<String> = self.database.with_connection(|connection| {
            connection
                .query_row(
                    "SELECT value FROM app_meta WHERE key = ?1",
                    rusqlite::params![key],
                    |row| row.get(0),
                )
                .optional()
        })?;

        match raw {
            None => Ok(None),
            Some(json) => Ok(Some(serde_json::from_str(&json)?)),
        }
    }

    /// JSON-encode `value` and upsert it at `key`.
    pub fn set<ValueType: Serialize>(
        &self,
        key: &str,
        value: &ValueType,
    ) -> PersistenceResult<()> {
        let json = serde_json::to_string(value)?;
        self.database.with_connection(|connection| {
            connection.execute(
                "INSERT INTO app_meta (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                rusqlite::params![key, json],
            )?;
            Ok(())
        })
    }

    /// Remove the row at `key`. No-op if the key is absent.
    pub fn delete(&self, key: &str) -> PersistenceResult<()> {
        self.database.with_connection(|connection| {
            connection.execute(
                "DELETE FROM app_meta WHERE key = ?1",
                rusqlite::params![key],
            )?;
            Ok(())
        })
    }

    /// Return every key currently stored. Includes the crate's own
    /// reserved key (`schema_version`) — filter it out at the call
    /// site if you only want application keys.
    pub fn keys(&self) -> PersistenceResult<Vec<String>> {
        self.database.with_connection(|connection| {
            let mut statement = connection.prepare("SELECT key FROM app_meta ORDER BY key")?;
            statement
                .query_map([], |row| row.get(0))?
                .collect::<Result<Vec<String>, _>>()
        })
    }
}

#[derive(Debug, Clone)]
pub struct EventRecord {
    pub id: i64,
    pub kind: String,
    pub payload: Option<String>,
    pub recorded_at: i64,
}

pub struct EventLog<'database> {
    database: &'database PersistenceDatabase,
}

impl<'database> EventLog<'database> {
    /// Append an event with the given `kind` discriminator and an
    /// optional opaque `payload` string (often JSON the caller encoded
    /// itself; the log itself does not interpret it).
    pub fn record(&self, kind: &str, payload: Option<&str>) -> PersistenceResult<()> {
        let now = PersistenceDatabase::current_unix_seconds();
        self.database.with_connection(|connection| {
            connection.execute(
                "INSERT INTO events (kind, payload, recorded_at) VALUES (?1, ?2, ?3)",
                rusqlite::params![kind, payload, now],
            )?;
            Ok(())
        })
    }

    /// Most-recent-first slice of up to `limit` events.
    pub fn recent(&self, limit: u32) -> PersistenceResult<Vec<EventRecord>> {
        self.database.with_connection(|connection| {
            let mut statement = connection.prepare(
                "SELECT id, kind, payload, recorded_at
                 FROM events
                 ORDER BY recorded_at DESC, id DESC
                 LIMIT ?1",
            )?;
            statement
                .query_map(rusqlite::params![limit], |row| {
                    Ok(EventRecord {
                        id: row.get(0)?,
                        kind: row.get(1)?,
                        payload: row.get(2)?,
                        recorded_at: row.get(3)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()
        })
    }

    /// Delete every event older than `age_seconds`. The cutoff is
    /// computed from the current wall clock at call time.
    pub fn clear_older_than(&self, age_seconds: u64) -> PersistenceResult<()> {
        let cutoff = PersistenceDatabase::current_unix_seconds()
            .saturating_sub(age_seconds as i64);
        self.database.with_connection(|connection| {
            connection.execute(
                "DELETE FROM events WHERE recorded_at < ?1",
                rusqlite::params![cutoff],
            )?;
            Ok(())
        })
    }
}

#[derive(Debug, Clone)]
pub struct FlagRecord {
    pub name: String,
    pub set_at: i64,
}

pub struct FlagSet<'database> {
    database: &'database PersistenceDatabase,
}

impl<'database> FlagSet<'database> {
    /// Set the flag if it isn't already set. The first `set_at`
    /// timestamp is preserved across repeated calls.
    pub fn set(&self, name: &str) -> PersistenceResult<()> {
        let now = PersistenceDatabase::current_unix_seconds();
        self.database.with_connection(|connection| {
            connection.execute(
                "INSERT INTO flags (name, set_at) VALUES (?1, ?2)
                 ON CONFLICT(name) DO NOTHING",
                rusqlite::params![name, now],
            )?;
            Ok(())
        })
    }

    /// `true` if the flag exists.
    pub fn is_set(&self, name: &str) -> PersistenceResult<bool> {
        self.database.with_connection(|connection| {
            let found: Option<i64> = connection
                .query_row(
                    "SELECT set_at FROM flags WHERE name = ?1",
                    rusqlite::params![name],
                    |row| row.get(0),
                )
                .optional()?;
            Ok(found.is_some())
        })
    }

    /// Remove the flag. No-op if it isn't set.
    pub fn unset(&self, name: &str) -> PersistenceResult<()> {
        self.database.with_connection(|connection| {
            connection.execute(
                "DELETE FROM flags WHERE name = ?1",
                rusqlite::params![name],
            )?;
            Ok(())
        })
    }

    /// Every flag currently set, ordered by name.
    pub fn all(&self) -> PersistenceResult<Vec<FlagRecord>> {
        self.database.with_connection(|connection| {
            let mut statement =
                connection.prepare("SELECT name, set_at FROM flags ORDER BY name")?;
            statement
                .query_map([], |row| {
                    Ok(FlagRecord {
                        name: row.get(0)?,
                        set_at: row.get(1)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()
        })
    }
}

pub struct SettingStore<'database> {
    database: &'database PersistenceDatabase,
}

impl<'database> SettingStore<'database> {
    /// Load every row from the `settings` table into a map keyed by
    /// [`SettingKey`]. Rows whose key does not parse as a known
    /// [`SettingKey`] variant are silently skipped — this keeps
    /// forward compatibility with databases written by a newer build.
    pub fn load_all(&self) -> PersistenceResult<HashMap<SettingKey, String>> {
        self.database.with_connection(|connection| {
            let mut statement =
                connection.prepare("SELECT key, value FROM settings ORDER BY key")?;
            let rows = statement.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            let mut cache = HashMap::new();
            for row_result in rows {
                let (raw_key, json) = row_result?;
                if let Ok(setting_key) = raw_key.parse::<SettingKey>() {
                    cache.insert(setting_key, json);
                }
            }
            Ok(cache)
        })
    }

    /// Insert or replace the row for `key` with the given JSON-encoded
    /// `value` string. Callers are responsible for serialization.
    pub fn upsert(&self, key: SettingKey, value: &str) -> PersistenceResult<()> {
        self.database.with_connection(|connection| {
            connection.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                rusqlite::params![key.to_string(), value],
            )?;
            Ok(())
        })
    }
}
