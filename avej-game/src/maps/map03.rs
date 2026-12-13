use super::MapScript;
use crate::resources::{EventType, MapData, MapEvent};
use crate::ui::console::{ActionLog, ConsoleLog};
use bevy::prelude::*;

// WideString Map Data (UTF-8) - Converted from map03.pas MAP_DATA_03
const MAP_DATA: &[&str] = &[
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",
    "▦　　　　◇　　　　▦　　　　◇　　　　▦　　　　◇　　　　▦",
    "▦　　　　　　　　　▤　　　　　　　　　▤　　　　　　　　　▤",
    "▦　　　　　　　　　▤　　　　　　　　　▤　　　　　　　　　▤",
    "▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦　　　　　　　　　▦　　　　　　　　　▦　　　　　　　　　▦",
    "▦　　　　　　　　　▦　　　　　　　　　▦　　　　　　　　　▦",
    "▦　　　　◇　　　　▦　　　　◇　　　　▦　　　　◇　　　　▦",
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",
];

// Event Data - Ported from map03.pas MAP_EVENT_03
const MAP_EVENTS: &[(u32, u32, EventType, i32, i32)] = &[
    (15, 1, EventType::Action, 1, 1),
    (15, 7, EventType::Action, 2, 2),
    (9, 4, EventType::On, 1, 10),
    (21, 4, EventType::On, 2, 11),
];

// NPC Data - Ported from map03.pas MAP_NPC_03
const MAP_NPCS: &[(u32, u32, i32, &str)] = &[(15, 2, 0, "")];

// Common character to tile ID mapping
fn char_to_tile_id(c: char) -> u32 {
    match c {
        '　' => 4, // Custom for Map03: Floor space is tile 4 (FLOOR_GREEN)
        '▦' => 20, // Custom for Map03: Wall '+' is tile 20 (WALL_BASE+2)
        '◇' => 65, // 'B' → OBJ_BOOKCASE (54 + 11)
        _ => 0,
    }
}

pub struct Map03Script;

impl MapScript for Map03Script {
    fn on_load(&mut self, world: &mut World) {
        let mut tiles: Vec<Vec<u32>> = Vec::new();
        let height = MAP_DATA.len();
        let mut max_width = 0;
        for row in MAP_DATA.iter() {
            let row_width = row.chars().count();
            if row_width > max_width {
                max_width = row_width;
            }
        }
        let width = max_width;
        for row in MAP_DATA {
            let mut row_tiles = Vec::new();
            for ch in row.chars() {
                row_tiles.push(char_to_tile_id(ch));
            }
            while row_tiles.len() < width {
                row_tiles.push(0);
            }
            tiles.push(row_tiles);
        }
        let events: Vec<MapEvent> = MAP_EVENTS
            .iter()
            .map(|(x, y, event_type, id, flag)| MapEvent {
                pos: (*x, *y),
                event_type: *event_type,
                id: *id,
                flag: *flag,
            })
            .collect();
        let npcs: Vec<crate::resources::NPCSpawn> = MAP_NPCS
            .iter()
            .map(|(x, y, char_type, name)| crate::resources::NPCSpawn {
                pos: (*x, *y),
                char_type: *char_type,
                name: name.to_string(),
                patrol_waypoints: Vec::new(),
                patrol_interval: 0.0,
                is_android: false,
            })
            .collect();
        if let Some(mut map_data) = world.get_resource_mut::<MapData>() {
            map_data.tiles = tiles;
            map_data.events = events;
            map_data.npcs = npcs;
            map_data.width = width as u32;
            map_data.height = height as u32;
        }

        // Register initial time event for intro
        if let Some(mut time_events) =
            world.get_resource_mut::<crate::resources::time_events::TimeEvents>()
        {
            time_events.register(60, 1);
        }

        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
            action_log.clear();
            action_log.add_monolog_message("System: Map03 (Desert) Loaded.".to_string());
            action_log.add_monolog_message(
                "나지막한 구릉이 이어지는 사막이다. ... 어디선가 구슬픈 모랫바람 소리가 들려온다."
                    .to_string(),
            );
        }
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        match event_type {
            EventType::On => {
                // Initial description is in on_load or can be here
            }
            EventType::Action => {
                if event_id == 1 {
                    // Changing channels / Warp back
                    if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                        console.add_event_message(
                            "리모콘의 채널을 돌렸다. ... 지지지직 ...!!!".to_string(),
                        );
                        console.add_event_message(
                            "System: 원래 세계로 돌아갑니다... (Map 02로 이동 예정)".to_string(),
                        );
                    }
                    // TODO: Implement map transition back to Map 02
                }
            }
            EventType::Time => {
                if event_id == 1 {
                    if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                        console.add_message("플레이어: \"... 여기는...?\"".to_string());
                    }
                }
            }
            _ => {}
        }
    }

    fn on_talk(&mut self, _world: &mut World, _npc_id: i32, _question: &str) -> Option<String> {
        None
    }
}
