use crate::resources::{MapData, MapEvent};
use bevy::prelude::*;

/// 타일 위치의 이벤트를 찾는 함수
#[allow(dead_code)]
pub fn find_events_at_position(map_data: &MapData, tile_x: u32, tile_y: u32) -> Vec<&MapEvent> {
    map_data
        .events
        .iter()
        .filter(|event| event.pos.0 == tile_x && event.pos.1 == tile_y)
        .collect()
}

// NOTE: event_manager systems (process_on_event_system, etc.) were removed
// in favor of the direct trigger system in maps/mod.rs.
