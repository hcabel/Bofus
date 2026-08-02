use bevy::{
    app::Plugin as BevyPlugin,
    asset::{AssetLoader, LoadContext, RenderAssetUsages, io::Reader},
    camera::{RenderTarget, ScalingMode, visibility::RenderLayers},
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

use crate::{
    exploration::layout::{self, ExplorationAssets},
    map,
    materials::{grid::GridMaterial, player_shadow::PlayerShadowMaterial},
    shared::player::{self, PLAYER_SIZES},
    state::GameState,
};

const UI_RENDER_LAYER: RenderLayers = RenderLayers::layer(1);

#[derive(SubStates, Debug, Clone, PartialEq, Eq, Hash, Default)]
#[source(GameState = GameState::Loading)]
pub enum Phase {
    #[default]
    LoadSaveFile,
    LoadMap,
    Spawning,
    Finalize,
}

#[derive(Resource, Default)]
pub struct Data {
    pub save_handle: Option<Handle<SaveFile>>,
    pub map_grid: Option<Handle<map::chunk::Chunk>>,
    pub map_background: Option<Handle<Image>>,
    pub finalize_timer: Option<Timer>,
}

#[derive(Resource, Default)]
pub struct SpawningQueue {
    pub pending_tiles: Vec<(usize, usize, map::tile::Tile)>,
}

#[derive(Asset, Default, TypePath, Deserialize, Serialize)]
pub struct SaveFile {
    pub player_info: player::Info,
    pub player_position: map::TileCoordinate<map::tile::AbsoluteSpace>,
}

impl AssetLoader for SaveFile {
    type Asset = SaveFile;
    type Settings = ();
    type Error = ron::de::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let save_data = ron::de::from_bytes::<SaveFile>(&bytes)?;
        Ok(save_data)
    }

    fn extensions(&self) -> &[&str] {
        &["ron"]
    }
}

// pub fn save(data: &SaveFile) {
//     info!("Saving...");
//     let bytes = ron::ser::to_string_pretty(data, ron::ser::PrettyConfig::default()).unwrap();
//     std::fs::write(save_file_path(), bytes).unwrap();
// }

#[derive(Component)]
pub struct UiRoot;

pub struct Plugin;

impl BevyPlugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<Phase>()
            .init_resource::<Data>()
            .init_asset::<SaveFile>()
            .init_asset_loader::<SaveFile>()
            .init_resource::<SpawningQueue>();

        app.add_systems(OnEnter(GameState::Loading), setup_ui)
            .add_systems(OnExit(GameState::Loading), cleanup_ui);

        app.add_systems(OnEnter(Phase::LoadSaveFile), start)
            .add_systems(
                Update,
                wait_loading_save_file.run_if(in_state(Phase::LoadSaveFile)),
            )
            .add_systems(Update, wait_loading_map.run_if(in_state(Phase::LoadMap)));

        app.add_systems(
            OnEnter(Phase::Spawning),
            (map::setup, prepare_spawning).chain(),
        )
        .add_systems(Update, process_spawning.run_if(in_state(Phase::Spawning)));

        app.add_systems(Update, wait_finalize.run_if(in_state(Phase::Finalize)));
    }
}

pub fn start(mut loading_data: ResMut<Data>, asset_server: Res<AssetServer>) {
    info!("Loading save file...");
    // TODO [hcabel 2026-07-25]: Make sure the file exist, it should be created in the menu.
    // TODO [hcabel 2026-07-25]: Load correct player save_file
    loading_data.save_handle = Some(asset_server.load::<SaveFile>("player_info.ron"));
}

pub fn wait_loading_save_file(
    mut loading_data: ResMut<Data>,
    mut next_phase: ResMut<NextState<Phase>>,
    asset_server: Res<AssetServer>,
    save_data_assets: Res<Assets<SaveFile>>,
) {
    let Some(save_handle) = &loading_data.save_handle else {
        return;
    };

    if asset_server.is_loaded_with_dependencies(save_handle) {
        info!("Save file loaded. Requesting map assets...");
        let save_data = save_data_assets.get(save_handle).unwrap();
        let player_chunk_coords = save_data.player_position.to_chunk();
        let chunk = map::chunk::load(player_chunk_coords, &asset_server).unwrap();

        loading_data.map_grid = Some(chunk.grid);
        loading_data.map_background = Some(chunk.background);

        next_phase.set(Phase::LoadMap);
    }
}

pub fn wait_loading_map(
    loading_data: Res<Data>,
    mut next_phase: ResMut<NextState<Phase>>,
    asset_server: Res<AssetServer>,
) {
    let Some(grid) = &loading_data.map_grid else {
        return;
    };
    let Some(bg) = &loading_data.map_background else {
        return;
    };

    if asset_server.is_loaded_with_dependencies(grid)
        && asset_server.is_loaded_with_dependencies(bg)
    {
        info!("Map assets loaded.");
        next_phase.set(Phase::Spawning);
    }
}

pub fn prepare_spawning(
    mut commands: Commands,
    mut queue: ResMut<SpawningQueue>,
    loading_data: Res<Data>,
    assets_chunk: Res<Assets<map::chunk::Chunk>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut tile_materials: ResMut<Assets<GridMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    info!("Preparing chunk data for incremental spawning...");

    let half_tile_size = map::tile::SIZE / 2.0;
    commands.insert_resource(map::Handles {
        ground_material: tile_materials.add(GridMaterial {
            color: LinearRgba::new(0.1, 0.1, 0.1, 1.0),
            thickness: 0.025,
        }),
        ground_mesh: meshes.add(Plane3d::new(
            Vec3::Y,
            Vec2::new(half_tile_size, half_tile_size),
        )),
        block_material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.25, 0.25, 0.25),
            ..default()
        }),
        block_mesh: meshes.add(Cuboid::new(map::tile::SIZE, 0.5, map::tile::SIZE)),
        ..default()
    });

    let grid_handle = loading_data.map_grid.as_ref().unwrap();
    let chunk = assets_chunk.get(grid_handle).unwrap();

    let mut pending = Vec::new();
    for (z, row) in chunk.0.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            pending.push((x, z, *tile));
        }
    }
    queue.pending_tiles = pending;
}

#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct MyRoundGizmos;

pub fn process_spawning(
    mut commands: Commands,
    mut queue: ResMut<SpawningQueue>,
    mut loading_data: ResMut<Data>,
    map_handles: Res<map::Handles>,
    mut next_phase: ResMut<NextState<Phase>>,
    mut assets_meshes: ResMut<Assets<Mesh>>,
    assets_save_file: Res<Assets<SaveFile>>,
    mut assets_materials: ResMut<Assets<StandardMaterial>>,
    mut assets_player_shadow_materials: ResMut<Assets<PlayerShadowMaterial>>,
    mut image_assets: ResMut<Assets<Image>>,
    mut gizmos: Gizmos<MyRoundGizmos>,
) {
    // We give this system a maximum of 10 milliseconds to do work.
    // 60 FPS means we have 16.6ms per frame total. 10ms leaves room for rendering and other systems.
    let max_time = Duration::from_millis(10);
    let start_time = Instant::now();

    let before_count = queue.pending_tiles.len();
    while start_time.elapsed() < max_time {
        if let Some((x, z, tile)) = queue.pending_tiles.pop() {
            map::tile::spawn(
                &mut commands,
                &map_handles,
                tile,
                map::TileCoordinate::new(x as i32, z as i32).to_vec(),
            );
        } else {
            break;
        }
    }

    debug!(
        "Entity spawned {}/{}",
        before_count - queue.pending_tiles.len(),
        queue.pending_tiles.len()
    );
    if !queue.pending_tiles.is_empty() {
        return;
    }
    info!("Finished spawning tiles. Triggering final elements...");

    // WORLD RENDER TARGET ////////////////////////////////////////////////////////////////////

    // The 3D world is drawn into this transparent texture; the exploration UI then composites it
    // over the background painting (see `exploration::layout`). Its resolution matches the content
    // aspect ratio so the isometric tiles are never squished.
    let render_size = layout::render_target_size();
    let mut world_rendering_target = Image::new_fill(
        Extent3d {
            width: render_size.x,
            height: render_size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    world_rendering_target.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    let image_handle = image_assets.add(world_rendering_target);

    // Hand the render target + background painting to the exploration layout, which builds the
    // layered UI on `OnEnter(GameState::Exploration)`.
    commands.insert_resource(ExplorationAssets {
        world_render: image_handle.clone(),
        background: loading_data.map_background.clone().unwrap(),
        overlay: None,
    });

    // PLAYER ////////////////////////////////////////////////////////////////////////////////////

    let player_position = assets_save_file
        .get(loading_data.save_handle.as_ref().unwrap())
        .expect("Save file should be loaded at this point")
        .player_position;
    let player_world_position = player_position.to_chunk().center(); //..to_vec();
    commands
        .spawn((
            Mesh3d(assets_meshes.add(Cuboid::new(PLAYER_SIZES.x, PLAYER_SIZES.y, PLAYER_SIZES.z))),
            MeshMaterial3d(assets_materials.add(Color::srgb(0.8, 0.7, 0.6))),
            Transform::from_translation(Vec3::new(
                player_world_position.x,
                PLAYER_SIZES.y / 2.0,
                player_world_position.z,
            )),
            // player,
            // RaycastMesh::<()>::default(),
        ))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d(assets_meshes.add(Plane3d::new(
                    Vec3::Y,
                    Vec2::new(PLAYER_SIZES.x * 2.0, PLAYER_SIZES.z * 2.0),
                ))),
                Transform::from_translation(Vec3::new(0.0, -(PLAYER_SIZES.y / 2.0), 0.0)),
                MeshMaterial3d(assets_player_shadow_materials.add(PlayerShadowMaterial {})),
            ));
        });

    // 3D WOLRD ////////////////////////////////////////////////////////////////////////////////////

    #[cfg(debug_assertions)]
    {
        gizmo().sphere(
            player_position.to_chunk().center(),
            0.1,
            Color::srgb(0.8, 0.7, 0.6),
        );
    }

    // Camera
    commands
        .spawn((
            Transform {
                translation: layout::camera_focus(player_position.to_chunk().center()),
                rotation: Quat::from_rotation_x(-layout::CAMERA_PITCH_RAD),
                ..default()
            },
            Visibility::Inherited,
        ))
        .with_children(|parent| {
            parent.spawn((
                Camera3d::default(),
                Camera {
                    clear_color: ClearColorConfig::Custom(Color::NONE),
                    order: -1, // Render before the UI camera
                    ..default()
                },
                Projection::Orthographic(OrthographicProjection {
                    scaling_mode: ScalingMode::Fixed {
                        width: layout::world_view_size().x,
                        height: layout::world_view_size().y,
                    },
                    ..OrthographicProjection::default_2d()
                }),
                Tonemapping::None,
                Transform::from_translation(Vec3::new(0.0, 0.0, -10.0)),
                RenderTarget::Image(image_handle.clone().into()),
            ));
        });

    // Sky light
    commands.insert_resource(GlobalAmbientLight {
        color: Color::WHITE,
        brightness: 500.0,
        ..default()
    });
    // Sun light
    commands.spawn((
        DirectionalLight {
            illuminance: 20_000.0,
            shadow_maps_enabled: true,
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
    ));

    // For some reason, the assets wont appear imediately, so I make a small delay to unsure
    // everything is on screen when the loading screen disappears
    loading_data.finalize_timer = Some(Timer::from_seconds(1.0, TimerMode::Once));
    next_phase.set(Phase::Finalize);
}

pub fn wait_finalize(
    mut loading_data: ResMut<Data>,
    mut next_game_state: ResMut<NextState<GameState>>,
    time: Res<Time>,
) {
    let Some(timer) = &mut loading_data.finalize_timer else {
        return;
    };

    timer.tick(time.delta());
    if timer.just_finished() {
        info!("Loading completed. Transitioning to Exploration.");
        next_game_state.set(GameState::Exploration);
    }
}

pub fn setup_ui(mut commands: Commands) {
    warn!("Setting up loading UI");
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            ZIndex(999),
            BackgroundColor(Color::BLACK),
            UiRoot,
            UI_RENDER_LAYER,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text("Entering World...".to_string()),
                TextColor(Color::WHITE),
                UI_RENDER_LAYER,
            ));
        });
}

pub fn cleanup_ui(mut commands: Commands, q_ui_root: Single<Entity, With<UiRoot>>) {
    warn!("Cleaning up loading UI");
    commands.entity(q_ui_root.entity()).despawn();
}
