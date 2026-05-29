//! Responsive breakpoint tiers driven purely by viewport width, following
//! Material Design 3's five-tier window-size class scheme.

/// Responsive layout breakpoint tiers (Material Design 3).
///
/// Thresholds are measured in logical (density-independent) pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum Breakpoint {
    /// Width `< 600`. Phones in portrait, single-column layouts.
    #[default]
    Compact,
    /// Width `600..840`. Small tablets, phones in landscape.
    Medium,
    /// Width `840..1200`. Large tablets, foldables unfolded, small laptops.
    Expanded,
    /// Width `1200..1600`. Laptops, small desktop monitors.
    Large,
    /// Width `>= 1600`. Large desktop monitors, ultrawide displays.
    ExtraLarge,
}

impl Breakpoint {
    /// Determine the breakpoint tier from a logical pixel width.
    pub fn from_width(width: f32) -> Self {
        if width >= 1600.0 {
            Breakpoint::ExtraLarge
        } else if width >= 1200.0 {
            Breakpoint::Large
        } else if width >= 840.0 {
            Breakpoint::Expanded
        } else if width >= 600.0 {
            Breakpoint::Medium
        } else {
            Breakpoint::Compact
        }
    }
}
