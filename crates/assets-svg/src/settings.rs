//! Per-asset loader settings for SVG rasterization.
//!
//! `SvgLoaderSettings` carries two orthogonal concerns:
//! - `sizing`: how the SVG's native dimensions are mapped to output pixels.
//! - `mutation`: an optional in-text transform applied to the raw SVG
//!   before parse. Bevy requires `Settings: Serialize + Deserialize`, so
//!   mutations are typed enum variants (not closures).

use serde::{Deserialize, Serialize};

use crate::error::SvgLoaderError;

/// Loader settings for an SVG asset.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SvgLoaderSettings {
    pub sizing: SvgSizing,
    pub mutation: Option<SvgMutation>,
}

/// Controls how an SVG is rasterized when loaded.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub enum SvgSizing {
    /// Use the SVG's native viewBox dimensions (default).
    #[default]
    Native,
    /// Override with an explicit pixel resolution.
    Resolution { width: u32, height: u32 },
    /// Scale the SVG's native dimensions by a factor.
    ///
    /// For example, `0.1` produces a tiny (blurry when stretched) texture,
    /// while `2.0` produces a HiDPI-quality texture.
    Scale(f32),
}

impl SvgSizing {
    /// Resolve the target pixel dimensions for an SVG of the given native
    /// size. The result is always at least `(1, 1)` so the rasterizer never
    /// gets a zero-sized pixmap.
    pub fn resolve_dimensions(&self, svg_width: f64, svg_height: f64) -> (u32, u32) {
        let (width, height) = match self {
            SvgSizing::Native => (svg_width.ceil() as u32, svg_height.ceil() as u32),
            SvgSizing::Resolution { width, height } => (*width, *height),
            SvgSizing::Scale(scale) => {
                let scale = *scale as f64;
                (
                    (svg_width * scale).ceil().max(1.0) as u32,
                    (svg_height * scale).ceil().max(1.0) as u32,
                )
            }
        };
        (width.max(1), height.max(1))
    }
}

/// An in-text transform applied to an SVG's raw bytes before parsing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SvgMutation {
    /// Show the `<g id="dN">` group for day-of-month `N` (1..=31) on a
    /// calendar SVG that follows the "exactly one group with
    /// `display="block"`, all other day groups with `display="none"`"
    /// contract. Attribute order inside each day group must be exactly
    /// `id="dN" display="..."` with a single ASCII space — the swap
    /// silently no-ops if this drifts.
    CalendarDay(u8),
}

impl SvgMutation {
    /// Run the mutation against the raw SVG bytes, returning the mutated
    /// bytes. Caller passes the result on to the SVG parser.
    pub fn apply(&self, bytes: &[u8]) -> Result<Vec<u8>, SvgLoaderError> {
        let text = std::str::from_utf8(bytes)
            .map_err(|error| SvgLoaderError::Mutation(error.to_string()))?;
        let mutated = match self {
            SvgMutation::CalendarDay(day) => Self::set_calendar_day(text, *day),
        };
        Ok(mutated.into_bytes())
    }

    fn set_calendar_day(svg: &str, day: u8) -> String {
        let day = day.clamp(1, 31);
        let svg = svg.replacen(r#"display="block""#, r#"display="none""#, 1);
        svg.replacen(
            &format!(r#"id="d{day}" display="none""#),
            &format!(r#"id="d{day}" display="block""#),
            1,
        )
    }
}
