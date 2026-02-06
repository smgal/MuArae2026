// ECS 리소스 모듈

pub mod map_data;
pub mod event_state;
pub mod time_events;
pub mod dialogue_state;
pub mod tile_sheet;
pub mod screen_color;
pub mod talk_data;
pub mod item_registry;

// 향후 사용 예정
#[allow(unused_imports)]
pub use map_data::{MapData, MapEvent, NPCSpawn, EventType, TileId};
pub use event_state::{EventFlags, ActiveEvents};
pub use time_events::{TimeEvents, TimeEvent};
pub use dialogue_state::DialogueState;
pub use screen_color::{ScreenColorMask, ScreenColor};
pub use talk_data::{get_talk_response, KEYWORD_BYE, KEYWORD_GREETING};
pub use item_registry::{ItemRegistry, ItemInfo};

pub mod map_transition;
pub mod save_data;

pub use map_transition::MapTransition;
pub use save_data::SaveData;
