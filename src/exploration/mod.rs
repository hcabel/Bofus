use bevy::{
    app::{App, Update},
    asset::{AssetApp, Assets},
    camera::{ScalingMode, visibility::RenderLayers},
    color::Color,
    core_pipeline::tonemapping::Tonemapping,
    ecs::{
        schedule::IntoScheduleConfigs,
        system::{Commands, ResMut},
    },
    image::Image,
    log::info,
    math::{
        Quat, Vec2, Vec3,
        primitives::{Cuboid, Plane3d},
    },
    mesh::{Mesh, Mesh3d},
    pbr::{MeshMaterial3d, StandardMaterial},
    prelude::{Plugin as BevyPlugin, *},
    state::{
        condition::in_state,
        state::{OnEnter, OnExit},
    },
    transform::components::Transform,
};

use super::loading;
use crate::{
    materials::player_shadow::PlayerShadowMaterial,
    shared::{
        map::{self},
        player::PLAYER_SIZES,
        save_file,
    },
    state::GameState,
};

pub struct Plugin;

impl BevyPlugin for Plugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<save_file::Data>()
            .init_asset_loader::<save_file::Data>()
            .init_asset::<map::chunk::Chunk>()
            .init_asset_loader::<map::chunk::Chunk>();

        // loading
        app.add_systems(OnEnter(GameState::Loading), loading::start)
            .add_systems(Update, loading::poll.run_if(in_state(GameState::Loading)))
            .add_systems(OnExit(GameState::Loading), loading::cleanup);

        // exploration
        app.add_systems(
            OnEnter(GameState::Exploration),
            (map::setup, spawn_camera, spawn_main_character),
        );
    }
}

fn spawn_main_character(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut player_shadow_materials: ResMut<Assets<PlayerShadowMaterial>>,
    // player: Player,
    // position: Vec3,
) {
    let position = Vec3::new(0.0, 0.0, 0.0); // Replace with actual player position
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

fn spawn_camera(mut commands: Commands, mut image_assets: ResMut<Assets<Image>>) {
    info!("Spawn camera");
    // let image_handle = {
    //     let mut image = Image::default();
    //     image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING
    //         | TextureUsages::COPY_DST
    //         | TextureUsages::RENDER_ATTACHMENT;
    //     image_assets.add(image)
    // };
    // commands.insert_resource(RenderTargetImage(image_handle.clone()));
    commands
        .spawn((
            // CameraPivot,
            Transform {
                rotation: Quat::from_rotation_x(-30.0f32.to_radians()),
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_children(|parent| {
            parent.spawn((
                Camera3d::default(),
                Camera {
                    clear_color: ClearColorConfig::None,
                    order: 3,
                    ..default()
                },
                RenderLayers::layer(0),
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
                // GpuCulling,
            ));
        });
}
