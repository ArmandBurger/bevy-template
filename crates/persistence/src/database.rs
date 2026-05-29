//! `PersistenceDatabase`: opens the SQLite file, runs the migration
//! pipeline, and lends the [`Connection`] to per-domain wrappers in
//! [`crate::store`] and [`crate::settings`] via [`with_connection`].
//!
//! [`with_connection`]: PersistenceDatabase::with_connection

use std::path::PathBuf;
use std::sync::Mutex;

use bevy::prelude::*;
use rusqlite::Connection;

use crate::error::{PersistenceError, PersistenceResult};
use crate::migration::Migrations;

#[derive(Resource)]
pub struct PersistenceDatabase {
    pub(crate) connection: Mutex<Connection>,
}

impl PersistenceDatabase {
    /// Open the on-disk database at the platform-appropriate path, run
    /// every pending migration, and return the resource.
    pub fn open() -> PersistenceResult<Self> {
        let path = Self::database_path();
        if let Some(parent) = path.parent() {
            if let Err(error) = std::fs::create_dir_all(parent) {
                warn!(
                    "Failed to create persistence directory {}: {error}",
                    parent.display()
                );
            }
        }

        debug!("Opening SQLite database at {}", path.display());
        let connection = Connection::open(path)?;
        Migrations::apply(&connection)?;

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    /// Open an ephemeral in-memory database for unit tests. The
    /// `#[cfg(debug_assertions)]` gate keeps this out of release
    /// binaries — production code must never call it.
    #[cfg(debug_assertions)]
    pub fn in_memory() -> Self {
        let connection = Connection::open_in_memory().expect("open in-memory SQLite");
        Migrations::apply(&connection).expect("run migrations on in-memory database");

        Self {
            connection: Mutex::new(connection),
        }
    }

    /// Run a closure under the connection mutex. The closure receives a
    /// raw `&Connection` and may return any `rusqlite::Error`; that
    /// error is lifted into [`PersistenceError`] at the boundary so
    /// callers higher up can chain `?` with `serde_json` errors too.
    pub(crate) fn with_connection<OutputType>(
        &self,
        operation: impl FnOnce(&Connection) -> rusqlite::Result<OutputType>,
    ) -> PersistenceResult<OutputType> {
        let connection = self.connection.lock().expect("persistence mutex poisoned");
        operation(&connection).map_err(PersistenceError::from)
    }

    pub(crate) fn current_unix_seconds() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or(0)
    }

    #[cfg(target_os = "android")]
    fn database_path() -> PathBuf {
        PathBuf::from("/data/data/com.example.bevytemplate/files/__APP_CRATE_NAME__.db")
    }

    #[cfg(not(target_os = "android"))]
    fn database_path() -> PathBuf {
        dirs::data_local_dir()
            .map(|base| base.join("__APP_CRATE_NAME__").join("__APP_CRATE_NAME__.db"))
            .unwrap_or_else(|| PathBuf::from("__APP_CRATE_NAME__.db"))
    }
}
