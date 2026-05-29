pub mod sounds;

use bevy::prelude::*;

pub use sounds::Sfx;

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
    }
}
