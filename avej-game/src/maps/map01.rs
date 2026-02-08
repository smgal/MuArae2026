use super::MapScript;
use crate::resources::{EventType, MapData, TimeEvents};
use crate::ui::console::{ActionLog, ConsoleLog}; // ActionLog 추가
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

        // 2. Console messages
        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
            console.add_message("".to_string());
            console.add_message("(ESC to Exit)".to_string());
            console.add_message("Move with Arrow Keys to handle events".to_string());
        }

        // 3. Action Log messages (System info & Tutorials)
        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
            action_log.clear();
            action_log.add_monolog_message("[Tutorial] Map Loaded".to_string());
            action_log
                .add_monolog_message("System: Map01 loaded from code (widestring)".to_string());
        }

        // 6. Register Time Event (InitProc01 equivalent: 100 ticks later, event ID 1)
        if let Some(mut time_events) = world.get_resource_mut::<TimeEvents>() {
            time_events.register(100, 1);
        }
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        // Item Constants (u32 for Inventory API)
        const ITEM_UNKNOWN_KEY: u32 = 1;
        const ITEM_MY_ROOM_KEY: u32 = 2;

        match event_type {
            EventType::On => {
                match event_id {
                    1 => {
                        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
                            action_log.clear();
                            action_log.add_monolog_message(
                                "여기는 내가 사는 아파트다. 정확하게는 원룸에 가깝다.".to_string(),
                            );
                            action_log.add_monolog_message("4층에 살고 있지만 4층이 맨 꼭대기인 그런 아파트인지라 여기서 살아온 3년간은 엘리베이터는 꿈도 꾸지 못했다.".to_string());
                            action_log.add_monolog_message("".to_string());
                            action_log.add_monolog_message("'제기랄... 내가 낸 아파트 관리비만 모아도 엘리베이터 100개는 놨겠다.'".to_string());
                            action_log.add_monolog_message("".to_string());
                        }
                        if let Some(mut time_events) = world.get_resource_mut::<TimeEvents>() {
                            time_events.register(100, 3);
                        }
                    }
                    2 => {
                        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
                            action_log.clear();
                            action_log.add_monolog_message("여기는 내 집이 아니다. 3년간 살아오면서도 이곳의 주인을 만난 적이 없다.".to_string());
                        }
                    }
                    3 => {
                        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
                            action_log.clear();
                            action_log.add_monolog_message("402호인가? 여기에는 이상한 성격을 가진 여자가 살고 있다. 예전에 이 집 여자가 기르던 개가 하도 시끄럽게 짖어대서 이 여자와 대판 싸운 적이 있는데 그 이후로 아예 얼굴도 마주하지 않는다.".to_string());
                            action_log.add_monolog_message("".to_string());
                            action_log.add_monolog_message("사실은 내가 피하고 있다.".to_string());
                        }
                    }
                    4 => {
                        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
                            action_log.clear();
                            action_log.add_monolog_message("조금 음악을 크게 틀어 놓는 경향이 있지만 나와는 무난히 지내는 이웃이다.".to_string());
                        }
                    }
                    5 => {
                        let has_key = check_has_item(world, ITEM_MY_ROOM_KEY);
                        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
                            action_log.clear();
                            if has_key {
                                action_log.add_monolog_message("과음한 탓에 마치 내가 열쇠는 잃어 버렸다가 찾은 느낌이다. 빨리 집에 들어가서 쉬어야겠다.".to_string());
                                action_log.add_monolog_message("".to_string());
                            } else {
                                action_log.add_monolog_message(
                                    "드디어 내집에 왔다. 열쇠를 사용해서 문을 열어야겠다."
                                        .to_string(),
                                );
                                action_log.add_monolog_message("".to_string());
                                action_log.add_monolog_message("헉!!그런데 분명 내 주머니에 있어야 할 열쇠가 보이지 않는다. 어디서 흘렸지?".to_string());
                                action_log.add_monolog_message("".to_string());
                            }
                        }
                    }
                    6 => {
                        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
                            action_log.clear();
                            action_log.add_monolog_message("405호, 입구가 우리 집의 입구와 붙어 있다. 이사온지 6개월 정도 되었는데 자주 마주칠 것 같은 위치이지만 의외로 마주친 적은 거의 없다. 여자 두 명이서 자취를 하고 있다.".to_string());
                        }
                    }
                    7 => {
                        // [Tutorial] 'A' key action
                        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
                            action_log.clear();
                            action_log
                                .add_help_message("[Tutorial] -- 'A'키로 동작을 하자".to_string());
                            action_log.add_help_message("TIP: 일반 상황에서 'A'(action)키를 누르면, 자신이 향한 방향 앞에 있는 물체에 대한 행동을 취한다. 예를 들어 문 앞에서는 문을 열거나 닫을 수 있다.".to_string());
                        }
                    }
                    8 => {
                        // [Tutorial] 'W' key talk (Note: Game uses 'A' or 'Space' for talk too usually)
                        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
                            action_log.clear();
                            action_log.add_help_message(
                                "[Tutorial] -- 'W'키로 대화 상대를 찾자".to_string(),
                            );
                            action_log.add_help_message("TIP: 'W'(who)키를 누르면 자기 주변에 대화 가능한 상대를 찾는다. 그리고 대화 상대를 찾은 후 'A'키를 누르면 그 사람과 대화를 할 수 있다.".to_string());
                        }
                    }
                    9 => {
                        // Warp
                        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
                            action_log.clear();
                            action_log.add_monolog_message(
                                "안으로 들어갑니다... (Map 02로 이동)".to_string(),
                            );
                        }

                        // Items removal logic from Pascal
                        if let Some(mut inventory) = world
                            .query::<&mut crate::components::Inventory>()
                            .iter_mut(world)
                            .next()
                        {
                            inventory.remove_item_by_id(ITEM_MY_ROOM_KEY);
                            inventory.remove_item_by_id(ITEM_UNKNOWN_KEY);
                        }

                        // Trigger transition
                        if let Some(mut transition) =
                            world.get_resource_mut::<crate::resources::MapTransition>()
                        {
                            transition.schedule(2, Some((10, 10))); // Map 02, default pos
                        }
                    }
                    _ => {}
                }
            }
            EventType::Read | EventType::ReadQuery => {
                let message = match event_id {
                    1 => "문 앞에는 401호라고 적혀있다.",
                    2 => "문 앞에는 402호라고 적혀있다.",
                    3 => "광고 스티커가 덕지 덕지 붙어 있긴 하지만 문에는 403호라고 적혀있다.",
                    4 => "404호라고 적혀있는 여기는 내 방으로 들어가기 위한 입구다.",
                    5 => "문 앞에는 405호라고 적혀있다.",
                    _ => return,
                };

                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    console.add_event_message(message.to_string());
                    console.add_event_message("".to_string());
                }
            }
            EventType::Search | EventType::SearchQuery => match event_id {
                1 => {
                    if event_type == EventType::SearchQuery {
                        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                            console.add_event_message(
                                "캐비넷 안에 반짝이는 금속 조각이 보인다.".to_string(),
                            );
                            console.add_event_message("".to_string());
                        }
                    } else {
                        let has_unknown = check_has_item(world, ITEM_UNKNOWN_KEY);
                        let has_mykey = check_has_item(world, ITEM_MY_ROOM_KEY);

                        if !has_unknown && !has_mykey {
                            if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                                console.clear();
                                console.add_event_message("'이것은 열쇠인가?'".to_string());
                                console.add_event_message("".to_string());
                                console.add_event_message(
                                    "나는 캐비넷 위의 열쇠를 집어서 주머니에 넣었다".to_string(),
                                );
                                console.add_event_message("".to_string());
                                console.add_event_message("[의문의 열쇠 +1]".to_string());
                                console.add_event_message("".to_string());
                            }
                            if let Some(mut action_queue) = world.get_resource_mut::<crate::systems::inventory::InventoryActionQueue>() {
                                    action_queue.push(crate::systems::inventory::InventoryAction::AddItem(
                                        crate::components::Item::new(ITEM_UNKNOWN_KEY, 0, 0)
                                    ));
                                }
                        } else {
                            if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                                console.add_event_message("캐비넷 안은 비어 있다.".to_string());
                                console.add_event_message("".to_string());
                            }
                        }
                    }
                }
                _ => {}
            },
            EventType::Open => {
                match event_id {
                    1 | 2 | 3 | 5 => {
                        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                            console.clear();
                            console.add_event_message(
                                "열쇠도 없는데 내가 이 문을 열 수 있을 리가 없다.".to_string(),
                            );
                            console.add_event_message(
                                "만약 이 문을 연다고 해도 나는 불법 침입죄에 해당한다.".to_string(),
                            );
                        }
                    }
                    4 => {
                        // 404 Room Door
                        let mut door_open = false;
                        if let Some(map_data) = world.get_resource::<MapData>() {
                            // 43 is OBJ_DOOR_NAMED_OPEN
                            if let Some(tile) = map_data.get_tile(7, 10) {
                                if tile == 43 {
                                    door_open = true;
                                }
                            }
                        }

                        if door_open {
                            // Close it
                            // 42 is OBJ_DOOR_NAMED_CLOSE
                            crate::resources::MapData::set_tile_and_update_sprite(world, 7, 10, 42);
                            if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                                console.clear();
                            }
                        } else {
                            if check_has_item(world, ITEM_MY_ROOM_KEY) {
                                // Open it
                                crate::resources::MapData::set_tile_and_update_sprite(
                                    world, 7, 10, 43,
                                );
                                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                                    console.clear();
                                }
                            } else {
                                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                                    console.add_event_message(
                                        "문이 잠겨 있으니 열쇠를 사용해서 열어야 한다.".to_string(),
                                    );
                                    console.add_event_message(
                                        "[Tutorial] -- 'Z'키로 손에 들 물건을 선택하자".to_string(),
                                    );
                                    console.add_event_message("TIP: 'Z'키를 누르면 현재 지닌 물건 중에 손에 들 것을 선택한다. (구현 예정)".to_string());
                                }
                            }
                        }
                    }
                    6 => {
                        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                            console.clear();
                            console.add_event_message(
                                "여기는 내가 방금 올라왔던 계단입구다.".to_string(),
                            );
                            console.add_event_message(
                                "힘들게 여기까지 올라왔는데 다시 내려가고 싶지는 않다.".to_string(),
                            );
                        }
                    }
                    _ => {}
                }
            }
            EventType::Time => {
                match event_id {
                    1 => {
                        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                            console.clear();
                            console.add_message("오늘은 유난히 많이 마셨다.".to_string());
                            console.add_message("별 시답잖은 연말이랍시고 사람들을 모아 놓고 주거니 받거니 하는 그런 모임이 있었다. 연일 계속되는 야근에다가 오늘따라 유난히 몸의 상태도 안 좋고 해서 자리를 피하고 싶었지만 그것이 내 마음대로 될 리는 만무하다.".to_string());
                            console.add_message("".to_string());
                        }
                        if let Some(mut time_events) = world.get_resource_mut::<TimeEvents>() {
                            time_events.register(60, 2);
                        }
                    }
                    2 => {
                        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                            console.add_message("걷고 있는 와중에도 세상은 계속 나를 향해 울렁거리며 다가오는 것 같았고 차라리 시원하게 게워내면 그나마 좀 더 편해질 수 있을 텐데 그것이 뜻대로 되지는 않았다.".to_string());
                        }
                    }
                    3 => {
                        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                            console.add_message("집으로 들어가는 입구는 다들 비슷하다. 우리 집을 찾아야 한다. '404호'".to_string());
                            console.add_message("".to_string());
                            console.add_message("듣는 사람에 따라서는 기분 나쁠 번호일 수도 있지만 그것은 생각하기 나름이다. 적어도 나는 이 방 번호 덕분에 남들보다 싼 값으로 이 아파트에 들어 올 수 있었다.".to_string());
                            console.add_message("".to_string());
                            console.add_message(
                                "[Tutorial] -- 'Q'키로 문의 번호를 확인하자".to_string(),
                            );
                            console.add_message("TIP: 'Q'키를 누르면 주위에 관심있는 것에 대한 설명을 볼 수가 있다. (키보드 R/S 키 등을 활용하세요)".to_string());
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        // Constants & Flags
        const ITEM_UNKNOWN_KEY: u32 = 1;
        const ITEM_MY_ROOM_KEY: u32 = 2;
        const TALK_WITH_HELPMAN2_FLAG: i32 = 2002;

        let keyword = question.trim();
        let common_bye = keyword == "작별" || keyword == "bye" || keyword == "exit";
        let common_greeting = keyword == "안녕" || keyword == "hello" || keyword == "hi";

        if common_bye {
            return Some("대화를 종료합니다.".to_string());
        }

        match npc_id {
            1 => {
                // Helpman 1
                if common_greeting {
                    // Check if door is open (Pascal: g_tileMap[5,16] = OBJ_DOOR_OPEN)
                    // (5,16) -> Tile ID check. OBJ_DOOR_OPEN (39)
                    let door_is_open = if let Some(map_data) = world.get_resource::<MapData>() {
                        map_data.get_tile(5, 16) == Some(39)
                    } else {
                        false
                    };

                    if door_is_open {
                        return Some("어이 자네, 들어올 땐 제발 문 좀 닫고 들어 오게. 문 닫을 때도 'A'키를 사용한다는 것쯤은 알고 있지?".to_string());
                    } else {
                        return Some("어서오게. 여기 처음이지? 나의 이름이 알고싶다면 '이름' 이라고 입력해보게.".to_string());
                    }
                } else if keyword == "이름" || keyword == "name" {
                    // Name Flag logic
                    if let Some(mut flags) =
                        world.get_resource_mut::<crate::resources::EventFlags>()
                    {
                        flags.set_flag(1001, true); // Known name
                    }
                    return Some("자네는 방금 가장 간단한 대화 방식을 깨달은 거라네. 나는 '도움맨1'이지. 알게 모르게 이 세상에는 남에게 도움을 주는 사람들이 많아. 우리같은 '도움맨'처럼.".to_string());
                } else if keyword == "도움맨" {
                    return Some("도움맨은 특별한 것은 아니고 이렇게 남에게 도움을 주고는 약간의 수수료를 받는 직업이야.".to_string());
                } else if keyword == "도움맨1" {
                    let known = world
                        .get_resource::<crate::resources::EventFlags>()
                        .map(|f| f.get_flag(1001))
                        .unwrap_or(false);
                    if known {
                        return Some("뭐, 내 이름에 불만이라도 있는겐가?".to_string());
                    } else {
                        return Some(
                            "넌 도대체 누구길래 가르쳐 주지도 않은 내 이름을 알고 있는거지?"
                                .to_string(),
                        );
                    }
                } else if keyword == "수수료" {
                    return Some(
                        "그다지 많은 수수료는 아니지만 그나마 먹고 살만은 하지.".to_string(),
                    );
                } else {
                    return Some("그건 무슨 의미이지? 뜻을 잘 모르겠는데...".to_string());
                }
            }
            2 => {
                // Helpman 2
                if common_greeting {
                    let has_mykey = check_has_item(world, ITEM_MY_ROOM_KEY);
                    let has_unknown = check_has_item(world, ITEM_UNKNOWN_KEY);
                    let talked_before = world
                        .get_resource::<crate::resources::EventFlags>()
                        .map(|f| f.get_flag(TALK_WITH_HELPMAN2_FLAG))
                        .unwrap_or(false);

                    let mut response = String::new();

                    if has_mykey {
                        response.push_str("당신 방의 열쇠를 사용하는 법을 잊으신 것은 아니시죠?\n\n먼저 'Z'키를 눌러서 당신 방의 열쇠를 손에 듭니다. 그리고 'A'키를 이용해서 당신이 원하는 행동을 하면 되는 것이죠.");
                    } else if has_unknown {
                        if talked_before {
                            response.push_str("잘 찾아 오셨군요. 이 열쇠는 다름 아닌 당신 집의 열쇠랍니다.\n그럼 다음 기회에 또 만납시다.");
                        } else {
                            response.push_str("음.... 우연히 찾은 것이지요? 미리 이것을 가져 오셨으니 제가 더 이상 가르쳐 드릴 것이 없습니다.");
                        }
                        // Swap key
                        if let Some(mut inventory) = world
                            .query::<&mut crate::components::Inventory>()
                            .iter_mut(world)
                            .next()
                        {
                            inventory.remove_item_by_id(ITEM_UNKNOWN_KEY);
                            inventory.add_item(crate::components::Item::new(
                                ITEM_MY_ROOM_KEY,
                                0,
                                0,
                            ));
                        }
                    } else {
                        if talked_before {
                            response.push_str("아직 못 찾았나요? 제 위쪽의 캐비넷을 검색('S'키)하신 후 그것을 가진 후 저에게 오시면 됩니다.");
                        } else {
                            response.push_str("안녕하세요. 저의 이름은 도움맨2이고 제가 도움을 드릴 것은 물건을 찾는 방법입니다.\n\n");
                            response.push_str("'S'(search)키를 눌러서 주위의 물건을 검색할 후 무엇인가가 발견되었을 때 'A'(aquire)키를 눌러서 가지는 것입니다.\n");
                            response.push_str("그럼 한 번 시험해 볼까요? 지금 저의 위쪽에 캐비넷을 검색해서 찾은 어떤 물건을 나에게 가져와 보세요.");

                            // Set known flag
                            if let Some(mut flags) =
                                world.get_resource_mut::<crate::resources::EventFlags>()
                            {
                                flags.set_flag(1002, true); // Name known
                            }
                        }
                    }

                    // Set talked flag
                    if let Some(mut flags) =
                        world.get_resource_mut::<crate::resources::EventFlags>()
                    {
                        flags.set_flag(TALK_WITH_HELPMAN2_FLAG, true);
                    }

                    return Some(response);
                } else {
                    return Some("저에게 그런걸 물어 보셔도....".to_string());
                }
            }
            _ => {}
        }

        None
    }
}

// Helper to check item
fn check_has_item(world: &mut World, item_id: u32) -> bool {
    if let Some(inventory) = world
        .query::<&crate::components::Inventory>()
        .iter(world)
        .next()
    {
        return inventory.has_item(item_id);
    }
    false
}
