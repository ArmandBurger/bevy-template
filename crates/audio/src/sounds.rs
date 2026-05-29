use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sfx {
    Placeholder,
}

impl Sfx {
    pub fn asset_path(self) -> &'static str {
        match self {
            Sfx::Placeholder => "sfx/placeholder.ogg",
        }
    }
}
