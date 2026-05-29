//! Window orientation derived from viewport dimensions.

/// Window orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Orientation {
    /// Height > width.
    #[default]
    Portrait,
    /// Width >= height.
    Landscape,
}

impl Orientation {
    /// Pick the orientation from raw window dimensions.
    pub fn from_dimensions(width: f32, height: f32) -> Self {
        if height > width {
            Orientation::Portrait
        } else {
            Orientation::Landscape
        }
    }
}
