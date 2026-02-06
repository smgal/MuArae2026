// ECS 컴포넌트 모듈

pub mod player;
pub mod npc;

pub use player::{Player, TilePosition, Direction, PlayerAbility, PlayerParameter};
pub use npc::{Npc, NpcId, NpcTilePosition, NpcSpriteAnimation, face_index_from_char_type, add_pattern_from_anime_table};

pub mod items;
pub use items::{Item, Inventory, MapEntity};
