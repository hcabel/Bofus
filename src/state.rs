use bevy::prelude::*;

#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    // ServerSelection,
    // CharacterSelect,
    #[default]
    Loading,
    Exploration,
    // Combat,
}
