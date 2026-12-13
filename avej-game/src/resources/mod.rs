// ECS 리소스 모듈

pub mod city_state;
pub mod dialogue_state;
pub mod event_state;
pub mod item_registry;
pub mod map_data;
pub mod map_overrides;
pub mod map_transition;
pub mod mystery_state;
pub mod save_data;
pub mod screen_color;
pub mod talk_data;
pub mod tile_sheet;
pub mod time_events;

#[allow(unused_imports)]
pub use city_state::{CityEnding, CityState};
pub use dialogue_state::{BookReaderState, DialogueState, EquippedItem};
pub use event_state::{ActiveEvents, EventFlags};
pub use item_registry::ItemRegistry;
#[allow(unused_imports)]
pub use map_data::{EventType, MapData, MapEvent, NPCSpawn, TileId};
pub use map_overrides::MapOverrideCache;
pub use map_transition::MapTransition;
#[allow(unused_imports)]
pub use mystery_state::{DemoEnding, MysteryState, StoryPhase};
pub use screen_color::ScreenColorMask;
pub use time_events::TimeEvents;
