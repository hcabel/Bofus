use crate::exploration::map::tile;
use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    prelude::*,
};
use serde::{Deserialize, Serialize};
use std::io::Write;

pub fn init(app: &mut App) {
    app.init_asset::<SaveFile>()
        .register_asset_loader(SaveFileLoader);
}

/// Each save file represent a character
#[derive(Asset, TypePath, Debug, Clone, Deserialize, Serialize)]
pub struct SaveFile {
    pub name: String,
    pub last_location: tile::Coordinate<tile::AbsoluteSpace>,
}

impl SaveFile {
    pub fn save(&self, file_name: &str) -> Result<(), ron::error::Error> {
        let str = ron::ser::to_string(self)?;
        let mut file =
            std::fs::File::create(format!("assets/{}_character.ron", file_name)).unwrap();
        file.write_all(str.as_bytes()).unwrap();
        Ok(())
    }
}

pub struct SaveFileLoader;

impl AssetLoader for SaveFileLoader {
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
        let save_data = ron::de::from_bytes::<Self::Asset>(&bytes)?;
        Ok(save_data)
    }

    fn extensions(&self) -> &[&str] {
        &["ron"]
    }
}
