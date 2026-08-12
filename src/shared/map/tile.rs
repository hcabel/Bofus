#![allow(dead_code)]

use core::f32;
use std::{
    fmt::Display,
    ops::{Add, Div, Mul, Sub},
};

use bevy::{light::NotShadowCaster, prelude::*};
use serde::{Deserialize, Serialize};

use crate::map;

/// Full width of a diamond tile along the X axis (its horizontal diagonal).
/// Equals the X distance between the centers of two horizontally-adjacent tiles.
pub const DIAGONAL_WIDTH: f32 = 2.0;
/// X distance between two consecutive columns
pub const COLUMN_SPACING: f32 = DIAGONAL_WIDTH;
/// Full depth of a diamond tile along the Z axis (its vertical diagonal).
/// Not equal to the Z distance between the centers of two vertically-adjacent tiles, because rows overlap.
pub const DIAGONAL_DEPTH: f32 = DIAGONAL_WIDTH / 2.0;
/// Z distance between two consecutive rows (rows overlap, so this is half the depth).
pub const ROW_SPACING: f32 = DIAGONAL_DEPTH / 2.0;
/// X offset of odd rows relative to even rows
pub const ODD_ROW_OFFSET: f32 = DIAGONAL_WIDTH / 2.0;
/// Side length of the (un-rotated) square mesh used to render a tile.
pub const EDGE_LENGTH: f32 = DIAGONAL_WIDTH / std::f32::consts::SQRT_2;

/// Relative to the chunk min corner
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalSpace;
// Relative to the world tile center
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldSpace;

pub trait Space {}
impl Space for LocalSpace {}
impl Space for WorldSpace {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coordinate<S: Space = WorldSpace> {
    pub x: i32,
    pub z: i32,
    state: std::marker::PhantomData<S>,
}

impl<S: Space> Default for Coordinate<S> {
    fn default() -> Self {
        Self::new(0, 0)
    }
}

impl Display for Coordinate<LocalSpace> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Coordinate<Local>({}, {})", self.x, self.z)
    }
}

impl Display for Coordinate<WorldSpace> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Coordinate<Absolute>({}, {})", self.x, self.z)
    }
}

impl<S: Space> Coordinate<S> {
    pub fn new(x: i32, z: i32) -> Self {
        Self {
            x,
            z,
            state: std::marker::PhantomData,
        }
    }
}

impl Coordinate<WorldSpace> {
    pub fn from_world(world_position: Vec3) -> Self {
        let z = (world_position.z / ROW_SPACING).round() as i32;
        let x =
            ((world_position.x - (z % 2) as f32 * ODD_ROW_OFFSET) / COLUMN_SPACING).round() as i32;
        Self::new(x, z)
    }

    pub fn to_world(self) -> Vec3 {
        let x = self.x as f32 * COLUMN_SPACING + (self.z % 2) as f32 * ODD_ROW_OFFSET;
        let z = self.z as f32 * DIAGONAL_DEPTH;
        Vec3::new(x, 0.0, z)
    }

    pub fn to_chunk(self) -> map::ChunkCoordinate {
        map::ChunkCoordinate::from_tile(self)
    }

    pub fn to_localspace(self) -> Coordinate<LocalSpace> {
        let local_x = self.x.abs() % map::chunk::SIZE_X as i32;
        let local_z = self.z.abs() % map::chunk::SIZE_Z as i32;
        Coordinate::new(local_x, local_z)
    }

    pub fn is_odd_row(self) -> bool {
        self.z % 2 == 1
    }
}

impl Coordinate<LocalSpace> {
    pub fn to_worldspace(self, chunk: map::ChunkCoordinate) -> Coordinate<WorldSpace> {
        let absolute_x = chunk.x * map::chunk::SIZE_X as i32 + self.x;
        let absolute_z = chunk.z * map::chunk::SIZE_Z as i32 + self.z;
        Coordinate::new(absolute_x, absolute_z)
    }
}

impl Add for Coordinate {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.z + rhs.z)
    }
}

impl Sub for Coordinate {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.z - rhs.z)
    }
}

impl Mul for Coordinate {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Self::new(self.x * rhs.x, self.z * rhs.z)
    }
}

impl Mul<i32> for Coordinate {
    type Output = Self;
    fn mul(self, rhs: i32) -> Self::Output {
        Self::new(self.x * rhs, self.z * rhs)
    }
}

impl Div for Coordinate {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Self::new(self.x / rhs.x, self.z / rhs.z)
    }
}

impl Div<i32> for Coordinate {
    type Output = Self;
    fn div(self, rhs: i32) -> Self::Output {
        Self::new(self.x / rhs, self.z / rhs)
    }
}

#[derive(
    Component, Reflect, Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq,
)]
pub enum Tile {
    /// Walkable: NO, Obstructs fov: YES
    Block,
    /// Walkable: YES, Obstructs fov: NO
    #[default]
    Ground,
    /// Walkable: NO, Obstructs fov: NO
    Empty,
}

pub fn spawn(
    commands: &mut Commands,
    map_handles: &Res<map::Handles>,
    tile: Tile,
    coordinate: Vec3,
) {
    match tile {
        Tile::Ground => {
            commands.spawn((
                Mesh3d(map_handles.ground_mesh.clone()),
                MeshMaterial3d(map_handles.ground_material.clone()),
                Transform {
                    translation: coordinate,
                    rotation: Quat::from_rotation_y(-std::f32::consts::FRAC_PI_4),
                    scale: Vec3::new(1.025, 1.025, 1.025),
                },
                Tile::Ground,
                map::MapComponent,
                NotShadowCaster,
            ));
        }
        Tile::Block => {
            commands.spawn((
                Mesh3d(map_handles.block_mesh.clone()),
                MeshMaterial3d(map_handles.block_material.clone()),
                Transform {
                    translation: coordinate + Vec3::new(0.0, 0.25, 0.0),
                    rotation: Quat::from_rotation_y(-std::f32::consts::FRAC_PI_4),
                    scale: Vec3::ONE,
                },
                Tile::Block,
                map::MapComponent,
            ));
        }
        Tile::Empty => {}
    }
}
