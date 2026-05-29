use bevy::prelude::*;

/// Top-level lifecycle states. The graph is intentionally small:
/// per-screen sub-pages live as variants of [`crate::HomeSubState`] or
/// [`crate::GameSubState`] rather than top-level entries so adding a
/// dialog or game phase never touches this enum.
///
/// * [`AppState::Splash`] — initial launch frame; [`crate::PrivacyGatePlugin`]
///   routes out of it on the first state-transition pass.
/// * [`AppState::PrivacyGate`] — privacy notice shown until the user
///   acknowledges it (acknowledgment persisted via
///   `PrivacyAcknowledgedAtSetting`).
/// * [`AppState::Home`] — main hub with dialogs and sub-pages addressed
///   by [`crate::HomeSubState`].
/// * [`AppState::Game`] — active gameplay with phases addressed by
///   [`crate::GameSubState`].
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Splash,
    PrivacyGate,
    Home,
    Game,
}
