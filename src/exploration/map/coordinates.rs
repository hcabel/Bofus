use crate::exploration::map;
use crate::exploration::map::tile;
use bevy::math::Vec3;
use std::{
    fmt::Display,
    ops::{Add, Div, Mul, Sub},
};

pub const SIZE_X: usize = 14;
pub const SIZE_Z: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coordinate {
    pub x: i32,
    pub z: i32,
}

impl Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MapCoordinate({}, {})", self.x, self.z)
    }
}

impl Coordinate {
    pub fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }

    pub fn from_tile(tile: tile::Coordinate<tile::AbsoluteSpace>) -> Self {
        let x = (tile.x as f32 / SIZE_X as f32).floor() as i32;
        let z = (tile.z as f32 / SIZE_Z as f32).floor() as i32;
        Self::new(x, z)
    }

    pub fn from_world(world_coordinate: Vec3) -> Self {
        tile::Coordinate::from_world(world_coordinate).to_map()
    }

    pub fn world_sizes() -> Vec3 {
        Vec3::new(
            SIZE_X as f32 * map::tile::SPACING_X,
            0.0,
            SIZE_Z as f32 * map::tile::SPACING_Z,
        )
    }

    pub fn start(self) -> Vec3 {
        Vec3::new(self.x as f32, 0.0, self.z as f32) * Self::world_sizes()
    }

    pub fn end(self) -> Vec3 {
        self.start() + Self::world_sizes()
    }

    pub fn world_center(self) -> Vec3 {
        (self.start() + self.end()) / 2.0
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

