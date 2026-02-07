// ECS 컴포넌트 모듈

use bevy::prelude::*;

pub mod player;
pub mod npc;
pub mod focus;

#[derive(Component)]
pub struct MainCamera;

pub use player::{Player, TilePosition, Direction, InputDirection, PlayerAbility, PlayerParameter};
pub use npc::{Npc, NpcId, NpcTilePosition, NpcSpriteAnimation, face_index_from_char_type, add_pattern_from_anime_table};
pub use focus::{FocusTarget, FocusType, FocusHighlight, FocusCache};

pub mod items;
pub use items::{Item, Inventory, MapEntity};
