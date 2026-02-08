use super::MapScript;
use crate::resources::{EventType, MapData, TimeEvents};
use crate::ui::ConsoleLog;
use bevy::prelude::*;

// WideString Map Data (UTF-8) - Ported from map01.pas MAP_DATA_01W
const MAP_DATA: &[&str] = &[
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",
    "▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦▦▦▦▦▦▦▦▦▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦♀　◇◇▦◆◆◆▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦　　　　▦　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦Œ　　　▦▦８▦▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦　　　　　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦　　　　　　　〓▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦　　　　　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦〔‡〕　　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦▦▦▦▦▦▦Ｎ▦▦▤▦▦▦▦Ｎ▦▦▦▦▤▦▦▦▦Ｎ▦▦▦▦▤▦▦▦▦Ｎ▦▦▦▦▦　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　♧　　　　　　　♧　　　　　　　　　♧　　　　　　　　　♧　　　　　▦　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦▦▦▦▦▦▦▦▦▦▦▦◁▦▦＜▦▦≪▦▦◁▦",
    "　　　Ｎ　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　＊",
    "　　　▦♧　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",
    "　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦▦＊▦◁▦▦▦◁▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　◆▦　　　〔‡〕▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　　▦≠€　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　　＃　　　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　∂▦　　　　Œ♀▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　　□　　　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　〓▦　　　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",
    "　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　",
];

// Event Data - Ported from map01.pas MAP_EVENT_01
const MAP_EVENTS: &[(u32, u32, EventType, i32, i32)] = &[
    (62, 13, EventType::Open, 6, 10),
    (35, 10, EventType::Open, 1, 11),
    (25, 10, EventType::Open, 2, 12),
    (15, 10, EventType::Open, 3, 13),
    (7, 10, EventType::Open, 4, 14),
    (3, 13, EventType::Open, 5, 15),
    (44, 13, EventType::On, 1, 1),
    (35, 11, EventType::On, 2, 2),
    (25, 11, EventType::On, 3, 3),
    (15, 11, EventType::On, 4, 4),
    (7, 11, EventType::On, 5, 5),
    (4, 13, EventType::On, 6, 6),
    (5, 15, EventType::On, 7, 7),
    (5, 17, EventType::On, 8, 8),
    (1, 6, EventType::On, 9, 9),
    (2, 5, EventType::On, 9, 9),
    (2, 4, EventType::On, 9, 9),
    (35, 10, EventType::Read, 1, 21),
    (25, 10, EventType::Read, 2, 22),
    (15, 10, EventType::Read, 3, 23),
    (7, 10, EventType::Read, 4, 24),
    (3, 13, EventType::Read, 5, 25),
    (7, 17, EventType::Search, 1, 100),
];

// NPC Data - Ported from map01.pas MAP_NPC_01
// Format: (x, y, char_type, name)
const MAP_NPCS: &[(u32, u32, i32, &str)] = &[
    (60, 13, 0, ""),
    (4, 20, 2, "도움맨1"),
    (6, 20, 3, "도움맨2"),
];

pub struct Map01Script;

impl MapScript for Map01Script {
    fn on_load(&mut self, world: &mut World) {
        // 1. 공통 로더를 사용하여 맵 데이터(타일, 이벤트, NPC) 초기화
        crate::maps::load_map_data_common(world, MAP_DATA, MAP_EVENTS, MAP_NPCS);

        // 2. Console messages (original InitProc01 logic)
        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
            console.add_message("".to_string());
            console.add_message("(ESC to Exit)".to_string());
            console.add_message("Move with Arrow Keys to handle events".to_string());
            console.add_message("[Tutorial] Map Loaded".to_string());
            console.add_message("System: Map01 loaded from code (widestring)".to_string());
        }

        // 6. Register Time Event (InitProc01 equivalent: 100 ticks later, event ID 1)
        if let Some(mut time_events) = world.get_resource_mut::<TimeEvents>() {
            time_events.register(100, 1);
        }
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        match event_type {
            EventType::On => {
                let message = match event_id {
                    1 => "401호인가? ...",
                    2 => "402호인가? ...",
                    3 => "403호인가? ...",
                    4 => "404호인가? ...",
                    5 => "... 빨리 집에 들어가서 쉬어야겠다.",
                    6 => "405호, ...",
                    7 => "[도움말] 'A' 키를 누르면 검색이나 대화를 할 수 있습니다.",
                    8 => "[도움말] 'S', 'R' 키로도 행동이 가능합니다.",
                    9 => {
                        // Warp to Room 404 (Map 02)
                        // TODO: Implement map transition
                        "안으로 들어갑니다... (Map 02로 이동 예정)"
                    }
                    _ => return,
                };

                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    console.add_message(message.to_string());
                }
            }
            EventType::Read | EventType::ReadQuery => {
                let message = match event_id {
                    1 => "문 앞에는 401호라고 적혀있다.",
                    2 => "문 앞에는 402호라고 적혀있다.",
                    3 => "403호",
                    4 => "404호",
                    5 => "405호",
                    _ => return,
                };

                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    console.add_message(message.to_string());
                }
            }
            EventType::Search | EventType::SearchQuery => {
                if event_id == 1 {
                    // Search cabinet for key
                    let mut has_key = false;
                    if let Some(inventory) = world
                        .query::<&crate::components::Inventory>()
                        .iter(world)
                        .next()
                    {
                        if inventory.has_item(1) {
                            has_key = true;
                        }
                    }

                    if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                        if !has_key {
                            console
                                .add_message("수납장 안에서 낡은 열쇠를 발견했습니다!".to_string());
                            // Add item to inventory
                            if let Some(mut action_queue) = world.get_resource_mut::<crate::systems::inventory::InventoryActionQueue>() {
                                action_queue.push(crate::systems::inventory::InventoryAction::AddItem(
                                    crate::components::Item::new(1, 0, 0)
                                ));
                            }
                        } else {
                            console.add_message("수납장 안에는 아무것도 없습니다.".to_string());
                        }
                    }
                }
            }
            EventType::Open => {
                let mut should_toggle = false;
                let mut toggle_pos = None;

                let message = match event_id {
                    1 | 2 | 3 | 5 => "문이 굳게 잠겨있다.",
                    4 => {
                        // My room door (404). Check for key.
                        let mut has_key = false;
                        if let Some(inventory) = world
                            .query::<&crate::components::Inventory>()
                            .iter(world)
                            .next()
                        {
                            if inventory.has_item(1) {
                                has_key = true;
                            }
                        }

                        if has_key {
                            should_toggle = true;
                            toggle_pos = Some((7, 10));
                            "열쇠를 사용하여 문을 열었습니다."
                        } else {
                            "문이 잠겨있다. 열쇠가 필요할 것 같다."
                        }
                    }
                    6 => "계단이다. 위로 올라갈 수 있을 것 같다.",
                    _ => return,
                };

                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    console.add_message(message.to_string());
                }

                if should_toggle {
                    if let Some((tx, ty)) = toggle_pos {
                        if let Some(mut map_data) = world.get_resource_mut::<MapData>() {
                            if let Some(current_tile) = map_data.get_tile(tx, ty) {
                                // Simple toggle logic: OBJ_DOOR_NAMED_CLOSE (42) <-> OBJ_DOOR_NAMED_OPEN (43)
                                // or general door toggle tile_id ^ 1
                                map_data.set_tile(tx, ty, current_tile ^ 1);
                            }
                        }
                    }
                }
            }
            EventType::Time => {
                // Time event triggered after InitProc01 registration
                if event_id == 1 {
                    if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                        console.add_message("(Time Event 1 triggered)".to_string());
                    }
                }
            }
            _ => {}
        }
    }

    fn on_talk(&mut self, _world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let keyword = question.trim();

        // Common keywords
        if keyword == "안녕" || keyword == "hello" || keyword == "hi" {
            return Some("반가워! 무엇을 도와줄까?".to_string());
        }

        if keyword == "이름" || keyword == "name" {
            if npc_id == 1 {
                return Some("나는 도움맨1이야.".to_string());
            } else if npc_id == 2 {
                return Some("나는 도움맨2라고 해.".to_string());
            }
        }

        if keyword == "열쇠" || keyword == "key" {
            return Some("열쇠는 복도 끝 수납장에 있을 거야.".to_string());
        }

        None
    }
}
