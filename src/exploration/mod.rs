use bevy::{
    app::App,
    asset::{Assets, RenderAssetUsages},
    camera::{RenderTarget, ScalingMode, visibility::RenderLayers},
    color::Color,
    core_pipeline::tonemapping::Tonemapping,
    ecs::system::{Commands, ResMut},
    image::Image,
    log::info,
    math::{
        Quat, Vec2, Vec3,
        primitives::{Cuboid, Plane3d},
    },
    mesh::{Mesh, Mesh3d},
    pbr::{MeshMaterial3d, StandardMaterial},
    prelude::{Plugin as BevyPlugin, *},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    transform::components::Transform,
};

use super::loading;
use crate::{
    materials::player_shadow::PlayerShadowMaterial,
    shared::{
        map::{self, ChunkCoordinate, CurrentChunk, TileCoordinate},
        player::PLAYER_SIZES,
    },
};

#[derive(Event)]
pub struct SpawnMainCharacterEvent;

#[derive(Event)]
pub struct SpawnIsometricCameraEvent;

pub struct Plugin;

impl BevyPlugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(loading::Plugin)
            .init_asset::<map::chunk::Chunk>()
            .init_asset_loader::<map::chunk::Chunk>();

        // Assuming you converted these to observers as discussed earlier
        app.add_observer(spawn_main_character);
        app.add_observer(spawn_isometric_camera);
    }
}

// fn spawn_chunk(
//     mut commands: Commands,
//     map_handles: Res<map::Handles>,
//     current_chunk: Res<CurrentChunk>,
//     assets_chunk: Res<Assets<map::chunk::Chunk>>,
// ) {
//     let chunk = assets_chunk
//         .get(&current_chunk.grid)
//         .expect("Current chunk should be loaded");
//     chunk.0.iter().enumerate().for_each(|(z, row)| {
//         row.iter().enumerate().for_each(|(x, tile)| {
//             map::tile::spawn(
//                 &mut commands,
//                 &map_handles,
//                 *tile,
//                 TileCoordinate::new(x as i32, z as i32).to_vec(),
//             );
//         });
//     });

//     commands
//         .spawn((
//             Node {
//                 position_type: PositionType::Absolute,
//                 top: Val::ZERO,
//                 bottom: Val::ZERO,
//                 left: Val::ZERO,
//                 right: Val::ZERO,
//                 justify_content: JustifyContent::Center,
//                 align_items: AlignItems::Center,
//                 ..default()
//             },
//             ZIndex(-1),
//             RenderLayers::layer(1),
//         ))
//         .with_children(|parent| {
//             parent.spawn((
//                 ImageNode::new(current_chunk.background.clone()),
//                 Node {
//                     height: Val::Percent(100.0),
//                     width: Val::Auto,
//                     ..default()
//                 },
//                 RenderLayers::layer(1),
//             ));
//         });
// }

fn spawn_main_character(
    _: On<SpawnMainCharacterEvent>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut player_shadow_materials: ResMut<Assets<PlayerShadowMaterial>>,
    // player: Player,
    // position: Vec3,
) {
    info!("Spawning main character");
    let position = ChunkCoordinate::new(0, 0).center();
    commands
        .spawn((
            Mesh3d(meshes.add(Cuboid::new(PLAYER_SIZES.x, PLAYER_SIZES.y, PLAYER_SIZES.z))),
            MeshMaterial3d(materials.add(Color::srgb(0.8, 0.7, 0.6))),
            Transform::from_translation(Vec3::new(position.x, PLAYER_SIZES.y / 2.0, position.z)),
            // player,
            // RaycastMesh::<()>::default(),
        ))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d(meshes.add(Plane3d::new(
                    Vec3::Y,
                    Vec2::new(PLAYER_SIZES.x * 2.0, PLAYER_SIZES.z * 2.0),
                ))),
                Transform::from_translation(Vec3::new(0.0, -(PLAYER_SIZES.y / 2.0), 0.0)),
                MeshMaterial3d(player_shadow_materials.add(PlayerShadowMaterial {})),
            ));
        });
}

fn spawn_isometric_camera(
    _: On<SpawnIsometricCameraEvent>,
    mut commands: Commands,
    mut image_assets: ResMut<Assets<Image>>,
) {
    info!("Spawn isometric camera");

    let magic = (20.0 * map::tile::SPACING_Z) / 100.0 * (100.0); // + 16.0); // 16% for the UI
    warn!("Magic number for camera: {}", magic);

    let mut image = Image::new_fill(
        Extent3d {
            width: 1000, // TODO [hcabel 2026-07-29]: Calculate the size based on the window size and the magic number
            height: 1000,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    let image_handle = image_assets.add(image);

    commands
        .spawn((
            Transform {
                translation: ChunkCoordinate::new(0, 0).center(),
                rotation: Quat::from_rotation_x(-30.0f32.to_radians()),
                ..default()
            },
            Visibility::Inherited,
        ))
        .with_children(|parent| {
            parent.spawn((
                Camera3d::default(),
                Camera {
                    clear_color: ClearColorConfig::Custom(Color::NONE),
                    order: 1,
                    ..default()
                },
                Projection::Orthographic(OrthographicProjection {
                    scaling_mode: ScalingMode::AutoMin {
                        // viewport_height: magic,
                        min_width: 20.0 * map::tile::SPACING_X,
                        min_height: 20.0 * map::tile::SPACING_Z,
                    },
                    // area: Rect {
                    //     min: Vec2::new(0.0, 0.0),
                    //     max: Vec2::new(0.0, magic),
                    // },
                    // viewport_origin: Vec2::new(0.5, 0.5),
                    ..OrthographicProjection::default_2d()
                }),
                Tonemapping::None,
                Transform::from_translation(Vec3::new(0.0, 0.0, -10.0)),
                RenderTarget::Image(image_handle.clone().into()),
            ));
        });

    commands.spawn((
        ImageNode::new(image_handle.clone()),
        Node {
            position_type: PositionType::Absolute,
            top: Val::ZERO,
            bottom: Val::ZERO,
            left: Val::ZERO,
            right: Val::ZERO,
            ..default()
        },
        RenderLayers::layer(1),
        map::MapComponent,
    ));
}
