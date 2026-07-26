use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    prelude::*,
};
use serde::{Deserialize, Serialize};

use crate::{player::Info, shared::map};

#[derive(Resource, Asset, Default, TypePath, Deserialize, Serialize)]
pub struct Data {
    pub player_info: Info,
    pub player_position: map::TileCoordinate<map::tile::AbsoluteSpace>,
}

impl AssetLoader for Data {
    type Asset = Data;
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
        let save_data = ron::de::from_bytes::<Data>(&bytes)?;
        Ok(save_data)
    }

    fn extensions(&self) -> &[&str] {
        &["ron"]
    }
}

pub fn load<'a>(asset_server: &Res<AssetServer>) -> Handle<Data> {
    info!("Loading");
    let saved_data = asset_server.load::<Data>(save_file_path());
    saved_data
}

pub fn save(data: &Data) {
    info!("Saving...");
    let bytes = ron::ser::to_string_pretty(data, ron::ser::PrettyConfig::default()).unwrap();
    std::fs::write(save_file_path(), bytes).unwrap();
}

fn save_file_path() -> String {
    "player_info.ron".to_string()
}
