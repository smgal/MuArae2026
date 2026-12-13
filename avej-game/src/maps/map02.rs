use super::MapScript;
use crate::resources::{EventType, MapData, MapEvent};
use crate::ui::console::{ActionLog, ConsoleLog};
use bevy::prelude::*;

// WideString Map Data (UTF-8) - Converted from map02.pas MAP_DATA_02
const MAP_DATA: &[&str] = &[
    "▦▦▦▦▦▦▦▦▦▦",
    "▦♀　◇◇▦◆◆◆▦",
    "▦　　　　▦　　　▦",
    "▦Œ　　　▦▦８▦▦",
    "▦　　　　　　　　▦",
    "▦　　　　　　　〓▦",
    "▦　　　　　　　　▦",
    "▦〔‡〕　　　　　▦",
    "▦▦▦▦▦▦▦＊▦▦",
    "　　　　　　　　　　",
];

// Event Data - Ported from map02.pas MAP_EVENT_02
const MAP_EVENTS: &[(u32, u32, EventType, i32, i32)] = &[
    (7, 2, EventType::On, 1, 1),
    (7, 8, EventType::Open, 1, 40),
    (1, 3, EventType::Search, 1, 100),
    (8, 1, EventType::Search, 2, 101),
    (8, 5, EventType::Search, 3, 102),
    (1, 1, EventType::Action, 1, 200),
    (7, 1, EventType::Action, 2, 201),
];

// NPC Data - Ported from map02.pas MAP_NPC_02
const MAP_NPCS: &[(u32, u32, i32, &str)] = &[(1, 2, 0, "")];

// Common character to tile ID mapping
fn char_to_tile_id(c: char) -> u32 {
    match c {
        '　' => 0,
        '▣' => 1,
        '⊙' => 2,
        '▒' => 3,
        '∴' => 4,
        'Θ' => 5,
        '※' => 7,
        'Γ' => 8,
        '▦' => 18,
        '▩' => 19,
        '▤' => 20,
        '▥' => 27,
        '◁' => 21,
        '＜' => 23,
        '≪' => 25,
        'Ｎ' => 42,
        '＃' => 36,
        '３' => 37,
        '＊' => 38,
        '８' => 39,
        '！' => 40,
        '１' => 41,
        '□' => 44,
        '♧' => 54,
        'Ⅱ' => 55,
        '∂' => 56,
        '￡' => 59,
        '￥' => 68,
        'п' => 66,
        '◆' => 57,
        '〔' => 58,
        '‡' => 59,
        '〕' => 60,
        '∏' => 61,
        'Œ' => 62,
        '♀' => 63,
        '〓' => 64,
        '◇' => 65,
        'Ⅹ' => 69,
        'ⅹ' => 70,
        '♣' => 71,
        '♠' => 72,
        '㉺' => 75,
        '㈚' => 76,
        '▲' => 75,
        '≠' => 144,
        '€' => 145,
        '↖' => 14,
        '↗' => 15,
        '↙' => 16,
        '↘' => 17,
        _ => 0,
    }
}

pub struct Map02Script;

impl MapScript for Map02Script {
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

        // Register initial time event for monologue
        if let Some(mut time_events) =
            world.get_resource_mut::<crate::resources::time_events::TimeEvents>()
        {
            time_events.register(100, 1);
        }

        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
            console.add_message("System: Map02 (My Room) Loaded.".to_string());
        }
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        match event_type {
            EventType::On => {
                if event_id == 1 {
                    if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
                        action_log.clear();
                        action_log.add_monolog_message(
                            "내 방이다. ... 창문을 통해 모래 바람 소리가 들린다.".to_string(),
                        );
                    }
                }
            }
            EventType::Search => {
                let message = match event_id {
                    1 => {
                        // Remote control
                        if let Some(mut action_queue) = world.get_resource_mut::<crate::systems::inventory::InventoryActionQueue>() {
                            action_queue.push(crate::systems::inventory::InventoryAction::AddItem(
                                crate::components::Item::new(2, 0, 0)
                            ));
                        }
                        "수납장 위에는 TV 리모콘이 놓여있다. (리모콘을 챙겼다)"
                    }
                    2 => "... 세기말 느낌의 애니메이션 포스터다.",
                    3 => "... 모니터에는 메모가 붙어있다. '데저트 워프 테스트 중...'",
                    _ => return,
                };
                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    console.add_event_message(message.to_string());
                }
            }
            EventType::Action => {
                if event_id == 1 {
                    // TV Logic
                    let mut has_remote = false;
                    if let Some(inventory) = world
                        .query::<&crate::components::Inventory>()
                        .iter(world)
                        .next()
                    {
                        if inventory.has_item(2) {
                            has_remote = true;
                        }
                    }

                    if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                        if has_remote {
                            console.add_event_message("TV 리모콘으로 전원을 켰습니다.".to_string());
                            console.add_event_message("... 치익 ... 지지직 ...".to_string());
                        } else {
                            console.add_event_message(
                                "TV 전원을 켤 수 없다. 리모콘이 어딘가 있을텐데...".to_string(),
                            );
                        }
                    }
                }
            }
            EventType::Open => {
                if event_id == 1 {
                    if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
                        action_log.clear();
                        action_log
                            .add_monolog_message("내 방의 주방(?)으로 통하는 문이다.".to_string());
                    }
                    let current_tile = world
                        .get_resource::<MapData>()
                        .and_then(|map_data| map_data.get_tile(7, 8));
                    if let Some(current_tile) = current_tile {
                        MapData::set_tile_and_update_sprite(world, 7, 8, current_tile ^ 1);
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
