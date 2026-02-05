use bevy::prelude::*;

#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
#[allow(dead_code)]
pub enum GameState {
    #[default]
    MainMenu,
    InGame,
    Dialogue,
    Inventory,
    Paused,
}
