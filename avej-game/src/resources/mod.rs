// ECS 리소스 모듈

pub mod dialogue_state;
pub mod event_state;
pub mod item_registry;
pub mod map_data;
pub mod screen_color;
pub mod talk_data;
pub mod tile_sheet;
pub mod time_events;

// 향후 사용 예정
pub use event_state::{ActiveEvents, EventFlags};
#[allow(unused_imports)]
pub use map_data::{EventType, MapData, MapEvent, NPCSpawn, TileId};
pub use time_events::TimeEvents;
// pub use dialogue_state::DialogueState; // Unused
pub use screen_color::ScreenColorMask;
// pub use talk_data::{get_talk_response, KEYWORD_BYE, KEYWORD_GREETING}; // Unused
pub use item_registry::ItemRegistry;

pub mod map_transition;
pub mod save_data;

pub use map_transition::MapTransition;
// pub use save_data::SaveData; // Unused
