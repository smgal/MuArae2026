// ECS 컴포넌트 모듈

use bevy::prelude::*;

pub mod focus;
pub mod npc;
pub mod player;

#[derive(Component)]
pub struct MainCamera;

pub use focus::{FocusCache, FocusHighlight, FocusTarget, FocusType};
pub use npc::{
    add_pattern_from_anime_table, face_index_from_char_type, Npc, NpcId, NpcLineOfSight, NpcPatrol,
    NpcSpriteAnimation, NpcTilePosition,
};
pub use player::{Direction, InputDirection, Player, PlayerAbility, PlayerParameter, TilePosition};

pub mod items;
pub use items::{Inventory, Item, MapEntity};
