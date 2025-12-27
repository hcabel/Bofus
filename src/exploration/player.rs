use bevy::prelude::*;

use crate::{GameState, save_file::SaveFile};

use super::map;

pub fn init(app: &mut App) {
    app.add_systems(OnEnter(GameState::Exploration), spawn_character)
        .add_systems(
            PreUpdate,
            update_cursor_target.run_if(in_state(GameState::Exploration)),
        )
        .add_systems(
            Update,
            move_player_on_click.run_if(in_state(GameState::Exploration)),
        );
    // app.add_systeSaveFilms(
    //     Update,
    //     (move_camera_to_map_center, update_camera_pivot).run_if(in_state(GameState::Exploration)),
    // );
}

pub const PLAYER_SIZES: Vec3 = Vec3::new(0.5, 1.0, 0.5);

#[derive(Resource)]
pub struct Info(pub SaveFile);

#[derive(Resource)]
pub struct Location(pub map::tile::Coordinate);

/// The tile the player cursor is currently pointing at.
#[derive(Resource)]
pub struct CursorTarget(pub map::tile::Coordinate);

fn spawn_character(
    mut commands: Commands,
    location: Res<Location>,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<StandardMaterial>>,
) {
    let position = location.0.to_world();
    commands.spawn((
        Mesh3d(mesh_assets.add(Cuboid::new(PLAYER_SIZES.x, PLAYER_SIZES.y, PLAYER_SIZES.z))),
        MeshMaterial3d(material_assets.add(Color::srgb(0.8, 0.7, 0.6))),
        Transform::from_translation(Vec3::new(position.x, PLAYER_SIZES.y / 2.0, position.z)),
    ));
}

fn update_cursor_target(
    mut commands: Commands,
    q_camera_3d: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    q_window: Query<&Window>,
    #[cfg(debug_assertions)] mut gizmos: Gizmos,
) {
    let curson_ray = {
        let (camera, camera_transform) = q_camera_3d.single().expect("No camera found");
        let window = q_window.single().expect("No window found");
        let Some(cursor_position) = window.cursor_position() else {
            commands.remove_resource::<CursorTarget>();
            return; // cursor probably outside viewport, that's fine
        };
        let Ok(cursor_ray) = camera.viewport_to_world(camera_transform, cursor_position) else {
            commands.remove_resource::<CursorTarget>();
            return; // cursor probably outside viewport, that's fine
        };
        cursor_ray
    };
    let hit_location = {
        let origin = curson_ray.origin;
        let distance = -curson_ray.origin.y / curson_ray.direction.as_vec3().y;
        origin + curson_ray.direction * distance
    };
    let tile_coord = map::tile::Coordinate::from_world(hit_location);
    commands.insert_resource(CursorTarget(tile_coord));

    #[cfg(debug_assertions)]
    gizmos.rect(
        Isometry3d::new(
            tile_coord.to_world() + Vec3::new(0.0, 0.01, 0.0),
            Quat::from_euler(
                EulerRot::YXZ,
                std::f32::consts::FRAC_PI_4,
                -std::f32::consts::FRAC_PI_2,
                0.0,
            ),
        ),
        Vec2::new(map::tile::SIZE, map::tile::SIZE),
        if tile_coord.on_odd_row() {
            Color::hsl(0.0, 1.0, 0.5)
        } else {
            Color::hsl(200.0, 1.0, 0.5)
        },
    );
}

fn move_player_on_click(
    mut commands: Commands,
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    location: Res<Location>,
    cursor_target: Option<Res<CursorTarget>>,
) {
    if mouse_button_input.just_pressed(MouseButton::Left) {
        let Some(target) = cursor_target else {
            return;
        };
        if target.0 == location.0 {
            return;
        }
        info!("Moving player to {:?}", target.0);
        commands.insert_resource(Location(target.0));
    }
}
