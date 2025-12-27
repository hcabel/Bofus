use crate::{
    GameState, ProcessArgs,
    exploration::{
        CurrentMap,
        map::{self, Map},
        player,
    },
    shaders::GridMaterial,
};
use bevy::prelude::*;

pub fn init(app: &mut App) {
    app.add_systems(
        Update,
        move_to_loading_state
            .run_if(in_state(GameState::Exploration))
            .run_if(resource_exists_and_changed::<player::Location>),
    )
    .add_systems(OnEnter(GameState::Exploration_Loading), load_map)
    .add_systems(
        Update,
        check_if_map_loaded.run_if(in_state(GameState::Exploration_Loading)),
    );
}

fn move_to_loading_state(
    last_map_coordinate: Local<Option<map::Coordinate>>,
    current_map_coordinate: Res<player::Location>,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    if last_map_coordinate.is_some_and(|last| last == current_map_coordinate.0.to_map()) {
        return; // No change in map, no need to load again
    }
    info!("Map changed");
    next_game_state.set(GameState::Exploration_Loading);
}

fn load_map(
    args: Res<ProcessArgs>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    player_location: Res<player::Location>,
    tile_handles: Option<Res<map::tile::Handles>>,
    mut grid_material_assets: ResMut<Assets<GridMaterial>>,
    mut standard_material_assets: ResMut<Assets<StandardMaterial>>,
    mut mesh_assets: ResMut<Assets<Mesh>>,
) {
    let map_location = player_location.0.to_map();
    info!("Loading map {}", map_location);
    let background_handle =
        asset_server.load::<Image>(format!("map/{},{}.png", map_location.x, map_location.z));
    let grid_handle =
        asset_server.load::<map::Grid>(format!("map/{},{}.ron", map_location.x, map_location.z));
    commands.insert_resource(CurrentMap(Map {
        grid: grid_handle.clone(),
        background: background_handle.clone(),
    }));
    if tile_handles.is_none() && args.show_grid {
        let half_tile_size = map::tile::SIZE / 2.0;
        commands.insert_resource(map::tile::Handles {
            ground_material: grid_material_assets.add(GridMaterial {
                color: LinearRgba::new(0.1, 0.1, 0.1, 0.5),
                thickness: 0.05,
            }),
            ground_mesh: mesh_assets.add(Plane3d::new(
                Vec3::Y,
                Vec2::new(half_tile_size, half_tile_size),
            )),
            block_material: standard_material_assets.add(StandardMaterial {
                base_color: Color::srgb(0.25, 0.25, 0.25),
                ..default()
            }),
            block_mesh: mesh_assets.add(Cuboid::new(map::tile::SIZE, 0.5, map::tile::SIZE)),
        });
    }
}

fn check_if_map_loaded(
    asset_server: Res<AssetServer>,
    map_loading_handles: Res<CurrentMap>,
    // tile_handles: Res<map::tile::Handles>,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    if asset_server
        .load_state(map_loading_handles.0.grid.id())
        .is_loaded()
        && asset_server
            .load_state(map_loading_handles.0.background.id())
            .is_loaded()
    // && asset_server
    //     .load_state(tile_handles.ground_material.id())
    //     .is_loaded()
    // && asset_server
    //     .load_state(tile_handles.ground_mesh.id())
    //     .is_loaded()
    // && asset_server
    //     .load_state(tile_handles.block_material.id())
    //     .is_loaded()
    // && asset_server
    //     .load_state(tile_handles.block_mesh.id())
    //     .is_loaded()
    {
        info!("Map loaded successfully");
        next_game_state.set(GameState::Exploration);
    }
}
