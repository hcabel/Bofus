use crate::{GameState, exploration::map::Map, save_file::SaveFile};
use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*, render::camera::ScalingMode};

mod loading;
pub mod map;
mod path_finding;
pub mod player;

pub fn init(app: &mut App) {
    loading::init(app);
    map::init(app);
    path_finding::init(app);
    player::init(app);
    app.add_systems(
        OnEnter(GameState::Exploration),
        (
            spawn_camera,
            move_camera_to_map_center.after(spawn_camera),
            map::spawn_map.after(spawn_camera),
        ),
    );
}

#[derive(Resource)]
pub struct CurrentMap(pub Map);

#[derive(Component)]
pub struct CameraPivot;

fn spawn_camera(mut commands: Commands, q_camera: Query<Entity, With<Camera3d>>) {
    if q_camera.iter().next().is_some() {
        // If a camera already exists, we don't need to spawn another one.
        return;
    }
    let camera_pivot = commands
        .spawn((
            CameraPivot,
            Transform {
                rotation: Quat::from_rotation_x(-30.0f32.to_radians()),
                ..default()
            },
            Visibility::Hidden,
        ))
        .id();
    commands.spawn((
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::None,
            order: 5,
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: (20.0 * map::tile::SPACING_Z) / 100.0 * 116.0,
            },
            area: Rect {
                min: Vec2::new(0.0, 0.0),
                max: Vec2::new(0.0, (20.0 * map::tile::SPACING_Z) / 100.0 * 116.0),
            },
            viewport_origin: Vec2::new(0.5, 0.555),
            ..OrthographicProjection::default_2d()
        }),
        Tonemapping::None,
        Transform::from_translation(Vec3::new(0.0, 0.0, -10.0)),
        ChildOf(camera_pivot),
    ));
    commands.spawn((
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::hsl(0.0, 0.5, 0.5)),
            order: 3,
            ..default()
        },
        Tonemapping::None,
    ));
}

fn move_camera_to_map_center(
    mut q_camera_pivot: Query<&mut Transform, With<CameraPivot>>,
    player_location: Res<player::Location>,
) {
    if let Ok(mut pivot_transform) = q_camera_pivot.single_mut() {
        pivot_transform.translation = player_location.0.to_map().world_center();
    }
}
