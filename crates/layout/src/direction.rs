//! Layout writing direction (LTR vs RTL) sourced from the system locale.

/// Writing direction of the current locale.
///
/// On Android this mirrors `Configuration.getLayoutDirection()`; on desktop
/// it stays at the default until a system source is wired in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LayoutDirection {
    /// Left-to-right scripts (English, French, German, ...).
    #[default]
    LeftToRight,
    /// Right-to-left scripts (Arabic, Hebrew, Persian, ...).
    RightToLeft,
}
