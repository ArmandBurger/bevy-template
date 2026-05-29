//! Bevy [`Message`]s emitted by the persistence systems so that UI,
//! diagnostics, and analytics subsystems can react without polling.
//! Registered by [`PersistencePlugin`] in `lib.rs`; written to by the
//! settings systems in `settings.rs`. Application code is free to emit
//! these from its own systems when it performs persistence operations
//! through [`PersistenceDatabase`] directly.

use bevy::prelude::*;

/// Which persistence domain produced an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PersistenceKind {
    Settings,
    KeyValue,
    Event,
    Flag,
}

/// Which operation failed. Always paired with a [`PersistenceFailed`]
/// message; never used on success messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PersistenceOperation {
    Load,
    Save,
    Delete,
    Query,
}

/// Emitted when a domain successfully read its state from disk. The
/// settings plugin emits this once at startup; application code can
/// emit it from custom load systems.
#[derive(Message, Debug, Clone)]
pub struct PersistenceLoaded {
    pub kind: PersistenceKind,
}

/// Emitted when a domain successfully wrote its state to disk.
#[derive(Message, Debug, Clone)]
pub struct PersistenceSaved {
    pub kind: PersistenceKind,
}

/// Emitted when any persistence operation fails. The `error` field
/// holds the rendered error message — the raw [`crate::PersistenceError`]
/// is not cloneable because `rusqlite::Error` isn't.
#[derive(Message, Debug, Clone)]
pub struct PersistenceFailed {
    pub kind: PersistenceKind,
    pub operation: PersistenceOperation,
    pub error: String,
}
