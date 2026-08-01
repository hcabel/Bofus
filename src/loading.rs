use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    camera::visibility::RenderLayers,
    prelude::*,
};
use serde::{Deserialize, Serialize};

use crate::{map, shared::player, state::GameState};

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
    pub frames_to_wait: u8,
}

#[derive(Resource, Asset, Default, TypePath, Deserialize, Serialize)]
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

pub fn start(mut loading_data: ResMut<Data>, asset_server: Res<AssetServer>) {
    info!("Loading save file...");
    // TODO [hcabel 2026-07-25]: Make sure the file exist, it should be created in the menu.
    // TODO [hcabel 2026-07-25]: Load correct player save_file
    loading_data.save_handle = Some(asset_server.load::<SaveFile>("player_info.ron"));
}

pub fn poll(
    loading_phase: Res<State<Phase>>,
    mut loading_data: ResMut<Data>,
    mut next_phase: ResMut<NextState<Phase>>,
    asset_server: Res<AssetServer>,
    save_data_assets: Res<Assets<SaveFile>>,
) {
    match loading_phase.get() {
        Phase::LoadSaveFile => {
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
        Phase::LoadMap => {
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
        Phase::Spawning => {}
        Phase::Finalize => {
            // TODO [hcabel 2026-07-25]: Wait for render to finish
            next_phase.set(Phase::Finalize);
        }
    }
}

pub fn setup_ui(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK),
            UiRoot,
            RenderLayers::layer(1),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text("Entering World...".to_string()),
                TextColor(Color::WHITE),
                RenderLayers::layer(1),
            ));
        });
}

pub fn cleanup_ui(mut commands: Commands, q_ui_root: Single<Entity, With<UiRoot>>) {
    commands.entity(q_ui_root.entity()).despawn();
}
