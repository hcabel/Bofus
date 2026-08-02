use bevy::{
    app::App,
    prelude::{Plugin as BevyPlugin, *},
};

use super::loading;
use crate::state::GameState;
use crate::{loading::MyRoundGizmos, shared::map};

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
                OnExit(GameState::Exploration),
                layout::despawn_exploration_ui,
            )
            .init_gizmo_group::<MyRoundGizmos>()
            .add_systems(
                Update,
                (
                    layout::debug_input,
                    layout::update_layout,
                    layout::update_handle_opacity,
                    layout::update_debug,
                )
                    .chain()
                    .run_if(in_state(GameState::Exploration)),
            );
    }
}
