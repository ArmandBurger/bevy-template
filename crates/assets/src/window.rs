//! Window-system assets bundled directly into the binary via
//! `include_bytes!`. The macro fails compilation if any referenced
//! file is missing, so these don't need extra build-time validation.

/// Launcher icon embedded as raw PNG bytes for runtime decoding by the
/// windowing crate. The asset itself lives at `assets/icons/ic_launcher_64.png`.
pub const LAUNCHER_ICON_64: &[u8] = include_bytes!("../../../assets/icons/ic_launcher_64.png");
