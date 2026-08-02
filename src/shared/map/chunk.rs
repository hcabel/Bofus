use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::ops::{Add, Div, Mul, Sub};

use bevy::{
    asset::{Asset, AssetLoader, AssetServer, LoadContext, io::Reader},
    image::Image,
    math::Vec3,
    prelude::Res,
    reflect::Reflect,
};

use super::CurrentChunk;
use crate::map;

pub const SIZE_X: usize = 14;
pub const SIZE_Z: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkCoordinate {
    pub x: i32,
    pub z: i32,
}

impl ChunkCoordinate {
    pub fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }

    pub fn from_tile(tile: map::TileCoordinate<map::tile::AbsoluteSpace>) -> Self {
        let x = (tile.x as f32 / SIZE_X as f32).floor() as i32;
        let z = (tile.z as f32 / SIZE_Z as f32).floor() as i32;
        Self::new(x, z)
    }

    pub fn from_vec(world_coordinate: Vec3) -> Self {
        // let x = (world_coordinate.x / map::chunk::SIZE_X as f32).floor() as i32;
        // let z = (world_coordinate.z / map::chunk::SIZE_Z as f32).floor() as i32;
        // Self::new(x, z)
        map::TileCoordinate::from_vec(world_coordinate).to_chunk()
    }

    pub fn sizes() -> Vec3 {
        Vec3::new(
            SIZE_X as f32 * map::tile::SPACING_X,
            0.0,
            SIZE_Z as f32 * map::tile::SPACING_Z,
        )
    }

    pub fn start(self) -> Vec3 {
        Vec3::new(self.x as f32, 0.0, self.z as f32) * Self::sizes()
    }

    pub fn end(self) -> Vec3 {
        self.start() + Self::sizes()
    }

    pub fn center(self) -> Vec3 {
        (self.start() + self.end()) / 2.0
    }
}

impl Add for ChunkCoordinate {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.z + rhs.z)
    }
}

impl Sub for ChunkCoordinate {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.z - rhs.z)
    }
}

impl Mul for ChunkCoordinate {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Self::new(self.x * rhs.x, self.z * rhs.z)
    }
}

impl Mul<i32> for ChunkCoordinate {
    type Output = Self;
    fn mul(self, rhs: i32) -> Self::Output {
        Self::new(self.x * rhs, self.z * rhs)
    }
}

impl Div for ChunkCoordinate {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Self::new(self.x / rhs.x, self.z / rhs.z)
    }
}

impl Div<i32> for ChunkCoordinate {
    type Output = Self;
    fn div(self, rhs: i32) -> Self::Output {
        Self::new(self.x / rhs, self.z / rhs)
    }
}

#[derive(Asset, Reflect, Debug, Clone, Copy)]
pub struct Chunk(pub [[map::Tile; SIZE_X]; SIZE_Z]);

impl Chunk {
    pub fn get_tile(&self, tile: map::TileCoordinate<map::tile::LocalSpace>) -> Option<&map::Tile> {
        let tile = self.0.get(tile.z as usize)?.get(tile.x as usize)?;
        Some(tile)
    }
    pub fn get_tile_mut(
        &mut self,
        tile: map::TileCoordinate<map::tile::LocalSpace>,
    ) -> Option<&mut map::Tile> {
        let tile = self.0.get_mut(tile.z as usize)?.get_mut(tile.x as usize)?;
        Some(tile)
    }
}

pub fn load(coord: ChunkCoordinate, asset_server: &Res<AssetServer>) -> Result<CurrentChunk> {
    let background_path = map_background_file_path(coord);
    let data_path = map_data_file_path(coord);
    // if std::path::Path::new(&background_path).exists() == false
    //     && std::path::Path::new(&data_path).exists() == false
    // {
    //     return Err(anyhow!("Map does not exist for this chunk coordinate"));
    // }
    // #[cfg(debug_assertions)]
    // if std::path::Path::new(&background_path).exists() == false
    //     || std::path::Path::new(&data_path).exists() == false
    // {
    //     panic!("Missing map files for chunk {:?}", coord);
    // }
    let background = asset_server.load::<Image>(background_path);
    let grid = asset_server.load::<Chunk>(data_path);
    Ok(CurrentChunk { grid, background })
}

pub fn save(chunk: &Chunk, coord: ChunkCoordinate) -> Result<()> {
    std::fs::write(
        map_data_file_path(coord),
        ron::ser::to_string_pretty(chunk, ron::ser::PrettyConfig::default())?,
    )?;
    Ok(())
}

pub fn map_background_file_path(coord: ChunkCoordinate) -> String {
    format!("map/{},{}.png", coord.x, coord.z)
}

pub fn map_data_file_path(coord: ChunkCoordinate) -> String {
    format!("map/{},{}.chunk.ron", coord.x, coord.z)
}

impl AssetLoader for Chunk {
    type Asset = Chunk;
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
        let map_asset = ron::de::from_bytes::<Chunk>(&bytes)?;
        Ok(map_asset)
    }

    fn extensions(&self) -> &[&str] {
        &["chunk.ron"]
    }
}

impl Serialize for Chunk {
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

impl<'de> Deserialize<'de> for Chunk {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct FileStructure(Vec<Vec<map::Tile>>);

        let data = FileStructure::deserialize(deserializer)?;

        // Validate the file shape in debug builds so authoring mistakes surface immediately.
        // A single `Empty` cell is fine (e.g. the staggered border), but a wrong row/column count
        // or a fully-empty row means the map data is incomplete.
        #[cfg(debug_assertions)]
        {
            use serde::de::Error as _;

            if data.0.len() != SIZE_Z {
                return Err(D::Error::custom(format!(
                    "invalid chunk: expected {SIZE_Z} rows, found {}",
                    data.0.len()
                )));
            }
            for (z, row) in data.0.iter().enumerate() {
                if row.len() != SIZE_X {
                    return Err(D::Error::custom(format!(
                        "invalid chunk: row {z} must have {SIZE_X} columns, found {}",
                        row.len()
                    )));
                }
                if row.iter().all(|tile| *tile == map::Tile::Empty) {
                    return Err(D::Error::custom(format!(
                        "invalid chunk: row {z} is entirely Empty (missing map data)"
                    )));
                }
            }
        }

        let mut chunk = Chunk([[map::Tile::default(); SIZE_X]; SIZE_Z]);
        for (z, row) in data.0.iter().enumerate().take(SIZE_Z) {
            for (x, tile) in row.iter().enumerate().take(SIZE_X) {
                chunk.0[z][x] = *tile;
            }
        }
        Ok(chunk)
    }
}

impl Default for Chunk {
    fn default() -> Self {
        Self([[map::Tile::default(); SIZE_X]; SIZE_Z])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a chunk RON string; rows in `empty_rows` are emitted as an entire row of `Empty`.
    fn chunk_ron(rows: usize, cols: usize, empty_rows: &[usize]) -> String {
        let mut out = String::from("([");
        for z in 0..rows {
            out.push('[');
            for x in 0..cols {
                let tile = if empty_rows.contains(&z) {
                    "Empty"
                } else {
                    "Ground"
                };
                out.push_str(tile);
                if x + 1 < cols {
                    out.push(',');
                }
            }
            out.push(']');
            if z + 1 < rows {
                out.push(',');
            }
        }
        out.push_str("])");
        out
    }

    fn parse(ron: &str) -> Result<Chunk, ron::de::SpannedError> {
        ron::de::from_bytes::<Chunk>(ron.as_bytes())
    }

    #[test]
    fn valid_full_chunk_is_accepted() {
        assert!(parse(&chunk_ron(SIZE_Z, SIZE_X, &[])).is_ok());
    }

    #[test]
    fn single_empty_cell_is_allowed() {
        // A lone staggered-border Empty must NOT be rejected.
        let mut ron = chunk_ron(SIZE_Z, SIZE_X, &[]);
        ron = ron.replacen("[Ground,", "[Empty,", 1);
        assert!(parse(&ron).is_ok());
    }

    #[test]
    fn fully_empty_row_is_rejected() {
        assert!(parse(&chunk_ron(SIZE_Z, SIZE_X, &[0])).is_err());
        assert!(parse(&chunk_ron(SIZE_Z, SIZE_X, &[SIZE_Z - 1])).is_err());
    }

    #[test]
    fn wrong_row_count_is_rejected() {
        assert!(parse(&chunk_ron(SIZE_Z - 1, SIZE_X, &[])).is_err());
        assert!(parse(&chunk_ron(SIZE_Z + 1, SIZE_X, &[])).is_err());
    }

    #[test]
    fn wrong_column_count_is_rejected() {
        assert!(parse(&chunk_ron(SIZE_Z, SIZE_X - 1, &[])).is_err());
        assert!(parse(&chunk_ron(SIZE_Z, SIZE_X + 1, &[])).is_err());
    }
}
