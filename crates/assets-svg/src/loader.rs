//! Bevy asset loader that rasterizes `.svg` files into [`Image`] textures.
//!
//! The `load` method is a thin orchestrator over four focused steps —
//! reading bytes, parsing the SVG, rasterizing the tree to a pixmap, and
//! wrapping the pixmap as a Bevy `Image`. Sizing decisions live on
//! [`SvgLoaderSettings`] because that's what owns the policy.

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::image::Image;
use bevy::reflect::TypePath;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::error::SvgLoaderError;
use crate::settings::SvgLoaderSettings;

/// Bevy asset loader that rasterizes SVG files into [`Image`] textures.
#[derive(Default, TypePath)]
pub struct SvgAssetLoader;

impl AssetLoader for SvgAssetLoader {
    type Asset = Image;
    type Settings = SvgLoaderSettings;
    type Error = SvgLoaderError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        settings: &Self::Settings,
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Self::read_bytes(reader).await?;
        if let Some(mutation) = &settings.mutation {
            bytes = mutation.apply(&bytes)?;
        }
        let tree = Self::parse_tree(&bytes)?;
        let svg_size = tree.size();
        let (width, height) =
            settings.sizing.resolve_dimensions(svg_size.width() as f64, svg_size.height() as f64);
        let pixmap = Self::rasterize(&tree, width, height)?;

        let image = Self::pixmap_to_image(&pixmap, width, height);
        Ok(image)
    }

    fn extensions(&self) -> &[&str] {
        &["svg"]
    }
}

impl SvgAssetLoader {
    /// Drain the reader into a byte buffer.
    async fn read_bytes(reader: &mut dyn Reader) -> Result<Vec<u8>, SvgLoaderError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(bytes)
    }

    /// Parse raw SVG bytes into a `usvg` document tree.
    fn parse_tree(bytes: &[u8]) -> Result<resvg::usvg::Tree, SvgLoaderError> {
        resvg::usvg::Tree::from_data(bytes, &resvg::usvg::Options::default())
            .map_err(|error| SvgLoaderError::Parse(error.to_string()))
    }

    /// Rasterize the tree into a `tiny_skia` pixmap at the requested target
    /// pixel dimensions. The pixmap is the source of truth for the final
    /// `Image`'s RGBA buffer.
    fn rasterize(
        tree: &resvg::usvg::Tree,
        width: u32,
        height: u32,
    ) -> Result<resvg::tiny_skia::Pixmap, SvgLoaderError> {
        let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
            .ok_or_else(|| SvgLoaderError::Render("failed to create pixmap".into()))?;

        let svg_size = tree.size();
        let scale_x = width as f32 / svg_size.width();
        let scale_y = height as f32 / svg_size.height();
        let transform = resvg::tiny_skia::Transform::from_scale(scale_x, scale_y);

        resvg::render(tree, transform, &mut pixmap.as_mut());
        Ok(pixmap)
    }

    /// Wrap a rasterized pixmap as a Bevy `Image` with the standard sRGB
    /// 2D texture format.
    fn pixmap_to_image(pixmap: &resvg::tiny_skia::Pixmap, width: u32, height: u32) -> Image {
        Image::new(
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixmap.data().to_vec(),
            TextureFormat::Rgba8UnormSrgb,
            Default::default(),
        )
    }
}
