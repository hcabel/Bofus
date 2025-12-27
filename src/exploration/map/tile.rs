use crate::{
    exploration::map::{self, grid},
    shaders::GridMaterial,
};
use bevy::{
    math::Vec3,
    pbr::NotShadowCaster,
    prelude::{Commands, Component, Resource, *},
};
use serde::{Deserialize, Serialize};
use std::{
    fmt::Display,
    ops::{Add, Div, Mul, Sub},
};

/// # Space between tiles (in the x axis)
/// Different from the tile diameter because the tiles are rotated 45 degrees
pub const SPACING_X: f32 = 2.0;
/// # Space between tiles (in the z axis)
/// Different from the tile diameter because the tiles are rotated 45 degrees
pub const SPACING_Z: f32 = SPACING_X / 2.0;
/// # Tile mesh diameter
pub const SIZE: f32 = SPACING_X / std::f32::consts::SQRT_2;

/// Relative to the map
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalSpace;
/// Relative to the world
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbsoluteSpace;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coordinate<State = AbsoluteSpace> {
    pub x: i32,
    pub z: i32,
    state: std::marker::PhantomData<State>,
}

impl Display for Coordinate<LocalSpace> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TileCoordinate<Local>({}, {})", self.x, self.z)
    }
}

impl Display for Coordinate<AbsoluteSpace> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TileCoordinate<Absolute>({}, {})", self.x, self.z)
    }
}

impl<State> Coordinate<State> {
    pub fn new(x: i32, z: i32) -> Self {
        Self {
            x,
            z,
            state: std::marker::PhantomData,
        }
    }
}

impl Coordinate<AbsoluteSpace> {
    pub fn from_world(world_position: Vec3) -> Self {
        let z = (world_position.z / SPACING_X * 2.0).round() as i32;
        let x = ((world_position.x - (z % 2) as f32 * SPACING_X / 2.0) / SPACING_X).round() as i32;
        Self::new(x, z)
    }

    pub fn to_world(self) -> Vec3 {
        let x = self.x as f32 * SPACING_X + (self.z % 2) as f32 * (SPACING_X / 2.0);
        let z = self.z as f32 * SPACING_Z;
        Vec3::new(x, 0.0, z)
    }

    pub fn to_map(self) -> map::Coordinate {
        map::Coordinate::from_tile(self)
    }

    pub fn to_local(self) -> Coordinate<LocalSpace> {
        let local_x = self.x.abs() % grid::SIZE_X as i32;
        let local_z = self.z.abs() % grid::SIZE_Z as i32;
        debug_assert!(
            local_x >= 0
                && local_x < grid::SIZE_X as i32
                && local_z >= 0
                && local_z < grid::SIZE_Z as i32,
            "Out of bounds tile coordinate: from ({}, {}) to ({}, {})",
            self.x,
            self.z,
            local_x,
            local_z
        );
        Coordinate::new(local_x, local_z)
    }

    pub fn on_odd_row(self) -> bool {
        self.z % 2 == 1
    }
}

impl Coordinate<LocalSpace> {
    pub fn to_absolute(self, map: map::Coordinate) -> Coordinate<AbsoluteSpace> {
        let absolute_x = map.x * grid::SIZE_X as i32 + self.x;
        let absolute_z = map.z * grid::SIZE_Z as i32 + self.z;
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

#[derive(Resource)]
pub struct Handles {
    pub ground_material: Handle<GridMaterial>,
    pub ground_mesh: Handle<Mesh>,
    pub block_material: Handle<StandardMaterial>,
    pub block_mesh: Handle<Mesh>,
}

#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Tile {
    /// Walkable: X, Seen through: X
    Block,
    /// Walkable: V, Seen through: V
    Ground,
    /// Walkable: X, Seen through: V
    Empty,
}

pub fn spawn(commands: &mut Commands, handles: &Res<Handles>, tile: Tile, coordinate: Vec3) {
    match tile {
        Tile::Ground => {
            commands.spawn((
                Mesh3d(handles.ground_mesh.clone()),
                MeshMaterial3d(handles.ground_material.clone()),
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
                Mesh3d(handles.block_mesh.clone()),
                MeshMaterial3d(handles.block_material.clone()),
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
