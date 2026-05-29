//! Cached sound-effect handles. Add one field per sound effect your project
//! uses; the placeholder wires everything to a single stub OGG so `cargo
//! check` passes on a fresh clone. Replace with real paths once you have
//! production audio assets.

use bevy::audio::AudioSource;
use bevy::prelude::*;

pub struct SoundCache {
    pub placeholder: Handle<AudioSource>,
}

impl SoundCache {
    pub fn load(asset_server: &AssetServer) -> Self {
        Self {
            placeholder: asset_server.load(__APP_CRATE_NAME_SNAKE___assets::sfx::PLACEHOLDER),
        }
    }
}
