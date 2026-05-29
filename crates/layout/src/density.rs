//! Display density bucket classification.
//!
//! Maps a continuous DPI or scale factor onto Android's standard density
//! buckets so asset selection and sizing decisions can branch on a small
//! discrete enum instead of comparing floats.

/// Android-style density bucket. Boundaries match Android's
/// `Configuration.DENSITY_DPI_*` constants:
///
/// - `Mdpi`: 160 dpi (baseline, scale factor 1.0)
/// - `Hdpi`: 240 dpi (scale factor 1.5)
/// - `Xhdpi`: 320 dpi (scale factor 2.0)
/// - `Xxhdpi`: 480 dpi (scale factor 3.0)
/// - `Xxxhdpi`: 640 dpi (scale factor 4.0)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DensityBucket {
    #[default]
    Mdpi,
    Hdpi,
    Xhdpi,
    Xxhdpi,
    Xxxhdpi,
}

impl DensityBucket {
    /// Pick the bucket from a logical pixel scale factor (1.0 = mdpi).
    pub fn from_scale(scale: f32) -> Self {
        if scale >= 3.5 {
            DensityBucket::Xxxhdpi
        } else if scale >= 2.5 {
            DensityBucket::Xxhdpi
        } else if scale >= 1.75 {
            DensityBucket::Xhdpi
        } else if scale >= 1.25 {
            DensityBucket::Hdpi
        } else {
            DensityBucket::Mdpi
        }
    }

    /// Pick the bucket from a raw Android `densityDpi` integer.
    pub fn from_dpi(density_dpi: i32) -> Self {
        Self::from_scale(density_dpi as f32 / 160.0)
    }
}
