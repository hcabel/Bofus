use bevy::{app::App, pbr::MaterialPlugin, prelude::Plugin as BevyPlugin};

use crate::materials::{grid::GridMaterial, player_shadow::PlayerShadowMaterial};

pub mod grid;
pub mod player_shadow;

pub struct Plugin;

impl BevyPlugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<PlayerShadowMaterial>::default(),
            MaterialPlugin::<GridMaterial>::default(),
        ));
    }
}
