use crate::{
    ProcessArgs,
    exploration::{CurrentMap, player},
};
use bevy::prelude::*;

mod coordinates;
pub mod grid;
pub mod tile;

pub use coordinates::Coordinate;
pub use grid::Grid;
pub use tile::Tile;

pub fn init(app: &mut App) {
    app.init_asset::<Grid>().register_asset_loader(grid::Loader);
}

#[derive(Component)]
struct MapComponent;

pub struct Map {
    pub grid: Handle<Grid>,
    pub background: Handle<Image>,
}

pub fn spawn_map(
    args: Res<ProcessArgs>,
    mut commands: Commands,
    current_map: Res<CurrentMap>,
    player_location: Res<player::Location>,
    grid_assets: Res<Assets<Grid>>,
    tile_handles: Res<tile::Handles>,
    q_2d_camera: Query<Entity, With<Camera2d>>,
) {
    if args.show_grid {
        let map_location = player_location.0.to_map();
        let grid = grid_assets
            .get(current_map.0.grid.id())
            .expect("Grid should be loaded");
        for z in 0..grid::SIZE_Z {
            for x in 0..grid::SIZE_X {
                let tile_coord = tile::Coordinate::<tile::AbsoluteSpace>::new(
                    map_location.x * grid::SIZE_X as i32 + x as i32,
                    map_location.z * grid::SIZE_Z as i32 + z as i32,
                );
                let tile = grid.get_tile(tile_coord.to_local()).unwrap().clone();
                tile::spawn(&mut commands, &tile_handles, tile, tile_coord.to_world());
            }
        }
    }
    // Background
    // 2,636 × 1,362
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            UiTargetCamera(
                q_2d_camera
                    .single()
                    .expect("2D Camera should be present to render background image"),
            ),
            MapComponent,
        ))
        .with_child((
            ImageNode::new(current_map.0.background.clone()),
            Node {
                position_type: PositionType::Absolute,
                top: Val::ZERO,
                bottom: Val::ZERO,
                aspect_ratio: Some(2636.0 / 1362.0),
                ..default()
            },
            MapComponent,
        ));
    // Sky light
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 500.0,
        affects_lightmapped_meshes: false,
    });
    // Sun light
    commands.spawn((
        DirectionalLight {
            illuminance: 20_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform {
            translation: Vec3::new(0.0, 2.0, 0.0),
            rotation: Quat::from_euler(
                EulerRot::YXZ,
                std::f32::consts::FRAC_PI_4 * 3.0,
                -std::f32::consts::FRAC_PI_4,
                0.0,
            ),
            ..default()
        },
        bevy::pbr::CascadeShadowConfig::default(),
    ));
}
