//! SQLite-backed persistence for application state.
//!
//! Two plugins compose the public surface:
//!
//! * [`PersistencePlugin`] opens the database at a platform-appropriate
//!   path, runs the migration pipeline, registers the
//!   [`PersistenceLoaded`] / [`PersistenceSaved`] / [`PersistenceFailed`]
//!   message channels, and inserts the [`PersistenceDatabase`]
//!   resource.
//! * [`SettingsPlugin`] mirrors a [`Settings`] row into a
//!   [`SettingsResource`] at startup and writes mutations back to the
//!   database via Bevy change detection.
//!
//! Application code reaches every other capability through accessors
//! on [`PersistenceDatabase`]:
//!
//! ```ignore
//! database.key_value().set("high_score", &42_i64)?;
//! database.events().record("level_complete", Some(r#"{"level":3}"#))?;
//! database.flags().set("tutorial_seen")?;
//! ```
//!
//! Settings are addressed by typed markers and flow through
//! [`SettingsResource`] rather than the database accessor directly.
//! Add a setting by adding a [`SettingKey`] variant and a marker that
//! implements [`Setting`]. See `src/settings.rs` for the convention.
//!
//! ## Hooking up migrations
//!
//! Schema lives in `migrations/*.sql`. The runtime embeds those files
//! at compile time and applies them in the order they appear in
//! [`migration::MIGRATIONS`]. To extend the schema, drop a new
//! `NNNN_description.sql` next to the existing file and append one
//! `include_str!(...)` line to the slice. See `migration.rs` for the
//! full convention.
//!
//! ## Removing capabilities you don't need
//!
//! Every layer is independent. To strip, for example, the event log:
//!
//! 1. Delete [`store::EventLog`] (the struct + `impl` block) and the
//!    [`PersistenceDatabase::events`] accessor.
//! 2. Drop the `events` `CREATE TABLE` from `migrations/0001_initial.sql`.
//! 3. Remove the [`PersistenceKind::Event`] variant if nothing else
//!    references it.

use bevy::prelude::*;

mod database;
mod error;
mod messages;
mod migration;
mod settings;
mod store;

pub use database::PersistenceDatabase;
pub use error::{PersistenceError, PersistenceResult};
pub use messages::{
    PersistenceFailed, PersistenceKind, PersistenceLoaded, PersistenceOperation, PersistenceSaved,
};
pub use settings::{
    FeedbackCategory, FeedbackProfile, HapticsProfileSetting, LastSeenVersionSetting,
    PrivacyAcknowledgedAtSetting, Setting, SettingKey, SettingsPlugin, SettingsResource,
    SoundProfileSetting, TelemetryOptInSetting,
};
pub use store::{EventLog, EventRecord, FlagRecord, FlagSet, KeyValueStore, SettingStore};

pub struct PersistencePlugin;

impl Plugin for PersistencePlugin {
    fn build(&self, app: &mut App) {
        debug!("PersistencePlugin::build");
        app.add_message::<PersistenceLoaded>()
            .add_message::<PersistenceSaved>()
            .add_message::<PersistenceFailed>();

        match PersistenceDatabase::open() {
            Ok(database) => {
                app.insert_resource(database);
            }
            Err(error) => {
                warn!("Persistence disabled: failed to open SQLite database: {error}");
            }
        }
    }
}
