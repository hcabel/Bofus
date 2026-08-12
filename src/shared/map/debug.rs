use crate::{map, player::MainPlayer};
use bevy::prelude::*;

#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct MapGizmos;

pub fn draw_player_tile_gizmo(
    player_transform: Single<&Transform, With<MainPlayer>>,
    mut gizmos: Gizmos<MapGizmos>,
) {
    let tile_coord = map::TileCoordinate::from_world(player_transform.translation);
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
        Vec2::new(map::tile::EDGE_LENGTH, map::tile::EDGE_LENGTH),
        if tile_coord.is_odd_row() {
            Color::hsl(0.0, 1.0, 0.5)
        } else {
            Color::hsl(200.0, 1.0, 0.5)
        },
    );
}

pub fn draw_player_chunk_gizmo(
    player_transform: Single<&Transform, With<MainPlayer>>,
    mut gizmos: Gizmos<MapGizmos>,
) {
    let chunk_coord = map::ChunkCoordinate::from_world(player_transform.translation);
    let end = chunk_coord.end();
    gizmos.sphere(
        Isometry3d::new(end, default()),
        0.1,
        Color::hsl(50.0, 1.0, 0.5),
    );

    let chunk_coord = map::ChunkCoordinate::from_world(player_transform.translation);
    let start = chunk_coord.start();
    gizmos.sphere(
        Isometry3d::new(start, default()),
        0.1,
        Color::hsl(50.0, 1.0, 0.5),
    );

    let chunk_coord = map::ChunkCoordinate::from_world(player_transform.translation);
    let center = chunk_coord.center();
    gizmos.sphere(
        Isometry3d::new(center, default()),
        0.1,
        Color::hsl(150.0, 1.0, 0.5),
    );

    let center = map::chunk::world_center();
    let sizes = map::chunk::world_size();
    gizmos.rect(
        Isometry3d::new(
            Vec3::new(center.x, 0.0, center.y),
            Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        ),
        Vec2::new(sizes.x, sizes.y),
        Color::hsl(150.0, 1.0, 0.5),
    );
}
