//! Errors that can surface from [`SvgAssetLoader`](crate::SvgAssetLoader).

/// Errors that can occur when loading an SVG asset.
#[derive(Debug)]
pub enum SvgLoaderError {
    Io(std::io::Error),
    Parse(String),
    Render(String),
    Mutation(String),
}

impl std::fmt::Display for SvgLoaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SvgLoaderError::Io(error) => write!(f, "IO error: {error}"),
            SvgLoaderError::Parse(error) => write!(f, "SVG parse error: {error}"),
            SvgLoaderError::Render(error) => write!(f, "SVG render error: {error}"),
            SvgLoaderError::Mutation(error) => write!(f, "SVG mutation error: {error}"),
        }
    }
}

impl std::error::Error for SvgLoaderError {}

impl From<std::io::Error> for SvgLoaderError {
    fn from(error: std::io::Error) -> Self {
        SvgLoaderError::Io(error)
    }
}
