use crate::exploration::map;

use super::{Tile, tile};
use bevy::{
    asset::{Asset, AssetLoader, LoadContext, io::Reader},
    reflect::TypePath,
};
use serde::{Deserialize, Serialize};

pub const SIZE_X: usize = 14;
pub const SIZE_Z: usize = 40;

#[derive(Asset, TypePath, Debug, Clone, Copy)]
pub struct Grid(pub [[Tile; SIZE_X]; SIZE_Z]);

impl Grid {
    pub fn get_tile(&self, tile: tile::Coordinate<tile::LocalSpace>) -> Option<&Tile> {
        let tile = self.0.get(tile.z as usize)?.get(tile.x as usize)?;
        Some(tile)
    }
    pub fn get_tile_mut(&mut self, tile: tile::Coordinate<tile::LocalSpace>) -> Option<&mut Tile> {
        let tile = self.0.get_mut(tile.z as usize)?.get_mut(tile.x as usize)?;
        Some(tile)
    }
}

impl Serialize for Grid {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        #[derive(Serialize)]
        struct FileStructure<'a>(Vec<Vec<&'a map::Tile>>);

        let tiles = FileStructure(self.0.iter().map(|row| row.iter().collect()).collect());
        tiles.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Grid {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct FileStructure(Vec<Vec<map::Tile>>);

        let mut map = Grid([[map::Tile::Empty; SIZE_X]; SIZE_Z]);
        let data = FileStructure::deserialize(deserializer)?;
        for (z, row) in data.0.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                map.0[z][x] = *tile;
            }
        }
        Ok(map)
    }
}

pub struct Loader;

impl AssetLoader for Loader {
    type Asset = Grid;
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
        let map_asset = ron::de::from_bytes::<Grid>(&bytes)?;
        Ok(map_asset)
    }

    fn extensions(&self) -> &[&str] {
        &["ron"]
    }
}
