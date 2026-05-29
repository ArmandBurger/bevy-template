//! Legal / policy text bundled into the binary via `include_str!`. The
//! macro fails compilation if the referenced file is missing, so these
//! don't need extra build-time validation.

/// Privacy policy markdown bundled at compile time. The asset itself
/// lives at `assets/PRIVACY_POLICY.md`; the README links to that path
/// for the public-URL hosting required by the Play Store.
pub const PRIVACY_POLICY: &str = include_str!("../../../assets/PRIVACY_POLICY.md");
