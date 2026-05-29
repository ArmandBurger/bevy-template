//! Compile-time-embedded migration pipeline.
//!
//! Every file under `migrations/` is bundled into the binary via
//! [`include_str!`] and listed in [`MIGRATIONS`] in the order it should
//! run. The pipeline tracks its position in `app_meta.schema_version`
//! and skips migrations whose index is at or below the stored version,
//! so re-runs are no-ops.
//!
//! Adding a new migration:
//!
//! 1. Drop a new `.sql` file into `crates/persistence/migrations/`,
//!    named `NNNN_short_description.sql` (zero-padded prefix).
//! 2. Append one line to [`MIGRATIONS`] below.
//!
//! The actual schema lives in the SQL files — this module never holds
//! DDL inline.

use rusqlite::{Connection, OptionalExtension};

use crate::error::{PersistenceError, PersistenceResult};

/// Ordered list of every migration that ships with the crate. The
/// index of a migration in this slice is its 1-based version number;
/// version `n` means migrations `0..n` have already been applied.
pub(crate) const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_initial.sql"),
    // Add the next migration here, e.g.:
    // include_str!("../migrations/0002_your_change.sql"),
];

const SCHEMA_VERSION_KEY: &str = "schema_version";

pub struct Migrations;

impl Migrations {
    /// Apply every migration whose 1-based index exceeds the currently
    /// recorded `schema_version`. The very first migration creates the
    /// `app_meta` table that holds the version row, so the bootstrap
    /// path runs it unconditionally before the version is read.
    pub fn apply(connection: &Connection) -> PersistenceResult<()> {
        let first_migration = MIGRATIONS
            .first()
            .expect("MIGRATIONS slice must contain at least 0001_initial.sql");
        connection.execute_batch(first_migration)?;

        let current_version = Self::read_schema_version(connection)?;
        let target_version = MIGRATIONS.len() as i64;
        if current_version >= target_version {
            return Ok(());
        }

        for (index, migration_sql) in MIGRATIONS.iter().enumerate().skip(1) {
            let migration_version = (index + 1) as i64;
            if migration_version <= current_version {
                continue;
            }
            connection.execute_batch(migration_sql)?;
            Self::write_schema_version(connection, migration_version)?;
        }

        if current_version < 1 {
            Self::write_schema_version(connection, 1)?;
        }

        Ok(())
    }

    fn read_schema_version(connection: &Connection) -> PersistenceResult<i64> {
        let stored: Option<String> = connection
            .query_row(
                "SELECT value FROM app_meta WHERE key = ?1",
                rusqlite::params![SCHEMA_VERSION_KEY],
                |row| row.get(0),
            )
            .optional()
            .map_err(PersistenceError::from)?;

        Ok(stored
            .as_deref()
            .and_then(|version_string| version_string.parse::<i64>().ok())
            .unwrap_or(0))
    }

    fn write_schema_version(connection: &Connection, version: i64) -> PersistenceResult<()> {
        connection.execute(
            "INSERT INTO app_meta (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            rusqlite::params![SCHEMA_VERSION_KEY, version.to_string()],
        )?;
        Ok(())
    }
}
