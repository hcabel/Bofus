use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub const PLAYER_SIZES: Vec3 = Vec3::new(0.5, 1.0, 0.5);

#[derive(Component)]
pub struct MainPlayer;

#[derive(Component, TypePath, Default, Deserialize, Serialize, Clone, Debug)]
pub struct Info {
    pub name: String,
    pub max_health: u32,
    pub action_points: u8,
    pub movement_points: u8,
    pub stats: PlayerStats,
}

#[derive(Default, Deserialize, Serialize, Clone, Debug)]
pub struct PlayerStats {
    pub vitality: u16,
    pub agility: u16,
    pub chance: u16,
    pub strength: u16,
    pub intelligence: u16,
    pub unspent_points: u16,
}
