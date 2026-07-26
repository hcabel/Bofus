use bevy::{log::tracing::Instrument, prelude::*};

use crate::{
    map,
    shared::{
        map::{Chunk, CurrentChunk},
        player, save_file,
    },
    state::GameState,
};

#[derive(Resource)]
pub enum LoadingStage {
    LoadingSaveFile(Handle<save_file::Data>),
    LoadingMapAssets {
        save_file: Handle<save_file::Data>,
        map_grid: Handle<Chunk>,
        map_background: Handle<Image>,
    },
}

pub fn start(mut commands: Commands, asset_server: Res<AssetServer>) {
    // TODO [hcabel 2026-07-25]: Make sure the file exist, it should be created in the menu.
    // TODO [hcabel 2026-07-25]: Load correct player save_file
    info!("Loading exploration mode...");
    let save_handle = save_file::load(&asset_server);
    commands.insert_resource(LoadingStage::LoadingSaveFile(save_handle));
}

pub fn poll(
    mut stage: ResMut<LoadingStage>,
    asset_server: Res<AssetServer>,
    save_data_assets: Res<Assets<save_file::Data>>,
    mut next_loading_state: ResMut<NextState<GameState>>,
) {
    match &*stage {
        LoadingStage::LoadingSaveFile(save_handle) => {
            if asset_server.is_loaded(save_handle) {
                info!("Save file loaded.");
                if let Some(save_data) = save_data_assets.get(save_handle) {
                    let player_chunk_coords = save_data.player_position.to_chunk();
                    let chunk = map::chunk::load(player_chunk_coords, &asset_server).expect(
                        &format!("Failed to load chunk at {:?}.", player_chunk_coords),
                    );
                    *stage = LoadingStage::LoadingMapAssets {
                        save_file: save_handle.clone(),
                        map_grid: chunk.grid.clone(),
                        map_background: chunk.background.clone(),
                    };
                }
            }
        }
        LoadingStage::LoadingMapAssets {
            save_file: _,
            map_grid,
            map_background,
        } => {
            if asset_server.is_loaded(map_grid) && asset_server.is_loaded(map_background) {
                info!("Map assets loaded.");
                next_loading_state.set(GameState::Exploration);
            }
        }
    }
}

pub fn cleanup(mut commands: Commands, loading_stage: Res<LoadingStage>) {
    info!("Exiting loading screen...");
    match &*loading_stage {
        LoadingStage::LoadingSaveFile(_) => {
            error!("Cleanup called while still loading save file")
        }
        LoadingStage::LoadingMapAssets {
            save_file: _,
            map_grid,
            map_background,
        } => {
            commands.insert_resource(CurrentChunk {
                grid: map_grid.clone(),
                background: map_background.clone(),
            });
            // commands.insert_resource(player::Info {
            //     name: "Player".to_string(),
            //     health: 100,
            //     mana: 100,
            // });
        }
    };
    commands.remove_resource::<LoadingStage>();
}
