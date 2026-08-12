use bevy::{
    app::App,
    prelude::{Plugin as BevyPlugin, *},
};

use super::loading;
use crate::shared::map;
use crate::state::GameState;

pub mod layout;

pub struct Plugin;

impl BevyPlugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(loading::Plugin)
            .init_asset::<map::chunk::Chunk>()
            .init_asset_loader::<map::chunk::Chunk>();

        app.init_resource::<layout::LayoutCalibration>()
            .init_resource::<layout::ShowDebug>()
            .init_resource::<layout::LayoutComputed>()
            .add_systems(
                OnEnter(GameState::Exploration),
                layout::spawn_exploration_ui,
            )
            .add_systems(
                Update,
                (layout::update_layout, layout::update_handle_opacity)
                    .run_if(in_state(GameState::Exploration)),
            )
            .add_systems(
                OnExit(GameState::Exploration),
                layout::despawn_exploration_ui,
            );

        #[cfg(debug_assertions)]
        app.init_gizmo_group::<map::debug::MapGizmos>().add_systems(
            Update,
            (
                map::debug::draw_player_chunk_gizmo,
                map::debug::draw_player_tile_gizmo,
            )
                .run_if(in_state(GameState::Exploration)),
        );
    }
}
