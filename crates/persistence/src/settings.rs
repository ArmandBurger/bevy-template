//! Typed-key settings persistence.
//!
//! Settings are addressed by zero-sized marker types implementing the
//! [`Setting`] trait. Each marker declares the value type, the key
//! variant in [`SettingKey`], and (optionally) a non-default initial
//! value. The cache lives in [`SettingsResource`]; reads and writes
//! flow through [`SettingsResource::get`] and
//! [`SettingsResource::set`].
//!
//! ## Adding a new setting
//!
//! 1. Add a variant to [`SettingKey`] — strum derives the snake-case
//!    string form from the variant name.
//! 2. Declare a marker struct and implement [`Setting`] on it.
//! 3. Re-export the marker from `lib.rs`.
//!
//! No SQL change is required: every setting lives in the same
//! `settings(key, value)` table from `migrations/0001_initial.sql`.
//!
//! ## Plugin behavior
//!
//! * [`SettingsResource::load_on_startup`] reads every row from the
//!   `settings` table into the in-memory cache. Unknown keys are
//!   silently skipped (forward compatibility with future variants).
//!   Emits [`PersistenceLoaded`] on success, [`PersistenceFailed`] on a
//!   database error (defaults remain available either way).
//! * [`SettingsResource::persist_on_change`] drains the dirty-set every
//!   frame the resource has mutated keys, upserting one row per
//!   changed key. Emits [`PersistenceSaved`] or [`PersistenceFailed`].

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use strum::{Display, EnumString};

use crate::database::PersistenceDatabase;
use crate::messages::{
    PersistenceFailed, PersistenceKind, PersistenceLoaded, PersistenceOperation, PersistenceSaved,
};

/// Volume / intensity tier applied to a class of feedback (audio cues,
/// vibration patterns). `Off` silences everything, `Minimal` allows
/// only the high-signal categories, `Full` lets every category through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackProfile {
    Off,
    Minimal,
    #[default]
    Full,
}

/// Taxonomy of feedback events. Each cue (haptic pattern, sound effect)
/// declares its category; the active [`FeedbackProfile`] decides
/// whether it actually fires via [`FeedbackCategory::fires_in`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedbackCategory {
    /// Major narrative moments — level complete, run finished.
    Milestone,
    /// Negative outcomes — wrong input, invalid action.
    Error,
    /// Frequent in-content interactions — board taps, item picks, drag
    /// handles. The category most likely to be silenced by users who
    /// want feedback only for "important" events.
    ContentInteraction,
    /// Outside-content UI navigation taps (buttons, list rows).
    UiTap,
    /// Outside-content UI state changes (start, pause, dialog confirm).
    Action,
}

impl FeedbackCategory {
    pub fn fires_in(self, profile: FeedbackProfile) -> bool {
        match (profile, self) {
            (FeedbackProfile::Off, _) => false,
            (FeedbackProfile::Minimal, Self::Milestone | Self::Error | Self::Action) => true,
            (FeedbackProfile::Minimal, _) => false,
            (FeedbackProfile::Full, _) => true,
        }
    }
}

/// String-keyed enumeration of every setting the crate knows about.
/// The strum-derived `Display` impl supplies the database key
/// (snake-case) and the `EnumString` impl parses it back when loading.
/// Add a variant here to register a new setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumString)]
#[strum(serialize_all = "snake_case")]
pub enum SettingKey {
    SoundProfile,
    HapticsProfile,
    LastSeenVersion,
    PrivacyAcknowledgedAt,
    TelemetryOptIn,
}

/// Trait implemented by a zero-sized marker per setting. Binds the
/// marker to its key, its value type, and its initial value.
pub trait Setting: 'static {
    type Value: Serialize + DeserializeOwned + Default + Clone + Send + Sync + 'static;

    fn key() -> SettingKey;

    /// Initial value when the setting has never been written. Override
    /// for any setting whose initial value differs from
    /// `Value::default()`.
    fn default_value() -> Self::Value {
        Self::Value::default()
    }
}

pub struct SoundProfileSetting;
impl Setting for SoundProfileSetting {
    type Value = FeedbackProfile;
    fn key() -> SettingKey {
        SettingKey::SoundProfile
    }
}

pub struct HapticsProfileSetting;
impl Setting for HapticsProfileSetting {
    type Value = FeedbackProfile;
    fn key() -> SettingKey {
        SettingKey::HapticsProfile
    }
}

pub struct LastSeenVersionSetting;
impl Setting for LastSeenVersionSetting {
    type Value = Option<String>;
    fn key() -> SettingKey {
        SettingKey::LastSeenVersion
    }
}

pub struct PrivacyAcknowledgedAtSetting;
impl Setting for PrivacyAcknowledgedAtSetting {
    type Value = Option<i64>;
    fn key() -> SettingKey {
        SettingKey::PrivacyAcknowledgedAt
    }
}

pub struct TelemetryOptInSetting;
impl Setting for TelemetryOptInSetting {
    type Value = Option<bool>;
    fn key() -> SettingKey {
        SettingKey::TelemetryOptIn
    }
}

/// In-memory cache of every persisted setting plus a dirty set
/// tracking which keys need to be flushed.
///
/// The cache stores raw JSON strings so heterogeneous value types can
/// coexist without runtime downcasts. Reads deserialize on demand;
/// failures fall back to [`Setting::default_value`] with a warning so
/// a single corrupt row never blocks startup.
#[derive(Resource, Debug, Clone, Default)]
pub struct SettingsResource {
    cache: HashMap<SettingKey, String>,
    dirty: HashSet<SettingKey>,
}

impl SettingsResource {
    /// Read a setting, falling back to its declared default if the row
    /// is missing or its JSON fails to deserialize as the target type.
    pub fn get<SettingType: Setting>(&self) -> SettingType::Value {
        let Some(json) = self.cache.get(&SettingType::key()) else {
            return SettingType::default_value();
        };
        match serde_json::from_str::<SettingType::Value>(json) {
            Ok(value) => value,
            Err(deserialize_error) => {
                warn!(
                    "Setting {:?} stored as {json:?} failed to deserialize: {deserialize_error}; \
                     falling back to default",
                    SettingType::key()
                );
                SettingType::default_value()
            }
        }
    }

    /// Update a setting and mark its key dirty for the next flush.
    /// Serialization failures are logged and skipped (no setting type
    /// shipped with the crate should ever fail to serialize).
    pub fn set<SettingType: Setting>(&mut self, value: SettingType::Value) {
        match serde_json::to_string(&value) {
            Ok(json) => {
                self.cache.insert(SettingType::key(), json);
                self.dirty.insert(SettingType::key());
            }
            Err(serialize_error) => {
                warn!(
                    "Setting {:?} failed to serialize: {serialize_error}; not persisted",
                    SettingType::key()
                );
            }
        }
    }

    /// Set a value and clear the dirty flag — useful for tests that
    /// populate the cache without wanting a write-through to run.
    pub fn with_setting<SettingType: Setting>(mut self, value: SettingType::Value) -> Self {
        self.set::<SettingType>(value);
        self.dirty.clear();
        self
    }

    pub(crate) fn from_loaded(cache: HashMap<SettingKey, String>) -> Self {
        Self {
            cache,
            dirty: HashSet::new(),
        }
    }

    pub(crate) fn drain_dirty(&mut self) -> Vec<(SettingKey, String)> {
        let dirty_keys: Vec<SettingKey> = self.dirty.drain().collect();
        dirty_keys
            .into_iter()
            .filter_map(|key| self.cache.get(&key).map(|json| (key, json.clone())))
            .collect()
    }

    pub(crate) fn is_dirty(&self) -> bool {
        !self.dirty.is_empty()
    }

    pub(crate) fn load_on_startup(
        mut commands: Commands,
        database: Option<Res<PersistenceDatabase>>,
        mut loaded_writer: MessageWriter<PersistenceLoaded>,
        mut failed_writer: MessageWriter<PersistenceFailed>,
    ) {
        debug!("SettingsResource::load_on_startup");
        let cache = match database.as_deref() {
            Some(database) => match database.settings().load_all() {
                Ok(loaded) => {
                    loaded_writer.write(PersistenceLoaded {
                        kind: PersistenceKind::Settings,
                    });
                    loaded
                }
                Err(load_error) => {
                    warn!("Failed to load settings, using defaults: {load_error}");
                    failed_writer.write(PersistenceFailed {
                        kind: PersistenceKind::Settings,
                        operation: PersistenceOperation::Load,
                        error: load_error.to_string(),
                    });
                    HashMap::new()
                }
            },
            None => HashMap::new(),
        };

        commands.insert_resource(Self::from_loaded(cache));
    }

    pub(crate) fn persist_on_change(
        database: Option<Res<PersistenceDatabase>>,
        mut settings: ResMut<SettingsResource>,
        mut saved_writer: MessageWriter<PersistenceSaved>,
        mut failed_writer: MessageWriter<PersistenceFailed>,
    ) {
        debug!("SettingsResource::persist_on_change");
        if !settings.is_dirty() {
            return;
        }
        let Some(database) = database.as_deref() else {
            settings.dirty.clear();
            return;
        };

        let pending = settings.drain_dirty();
        let setting_store = database.settings();
        let mut any_failed = false;
        for (key, json) in pending {
            if let Err(write_error) = setting_store.upsert(key, &json) {
                warn!("Failed to write setting {key:?}: {write_error}");
                failed_writer.write(PersistenceFailed {
                    kind: PersistenceKind::Settings,
                    operation: PersistenceOperation::Save,
                    error: write_error.to_string(),
                });
                any_failed = true;
            }
        }
        if !any_failed {
            saved_writer.write(PersistenceSaved {
                kind: PersistenceKind::Settings,
            });
        }
    }
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        debug!("SettingsPlugin::build");
        app.add_systems(Startup, SettingsResource::load_on_startup)
            .add_systems(Update, SettingsResource::persist_on_change);
    }
}
