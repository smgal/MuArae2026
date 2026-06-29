use crate::resources::EventType;
use crate::ui::console::ActionLog;
use bevy::prelude::*;

/// Map Script Interface
/// A trait that defines the logic for a specific map.
/// Implementations handle events, initialization, and NPC dialogues.
pub trait MapScript: Send + Sync {
    /// Called when the map is loaded.
    /// Use this to play BGM, show initial messages, or register time events.
    fn on_load(&mut self, world: &mut World);

    /// Called when the map is unloaded.
    /// Use for cleanup if necessary.
    fn on_unload(&mut self, _world: &mut World) {}

    /// Called when a map event is triggered (e.g., Look, Search, Open, Touch).
    /// event_id: The ID of the event from map data.
    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32);

    /// Called when talking to an NPC.
    /// npc_id: The NpcId component value of the NPC.
    /// question: The keyword or phrase the player is saying (e.g., "hello", "name").
    /// Returns: Some(response_text) if handled, None if default behavior should occur.
    fn on_talk(&mut self, _world: &mut World, _npc_id: i32, _question: &str) -> Option<String> {
        None
    }
}

/// 마지막으로 On 트리거를 평가한 플레이어 타일 위치 (이동 감지용).
/// 이전의 `static mut` 전역 상태를 대체한다 — 리소스이므로 맵 전환/재시작 시 함께 리셋된다.
#[derive(Resource, Default)]
pub struct LastTriggerTile(pub Option<(u32, u32)>);

/// Resource to hold the currently active map script.
#[derive(Resource)]
pub struct CurrentMapScript(pub Box<dyn MapScript>);

impl Default for CurrentMapScript {
    fn default() -> Self {
        // Default empty script to avoid crashes if no map is loaded
        CurrentMapScript(Box::new(EmptyMapScript))
    }
}

/// A default empty map script that does nothing.
struct EmptyMapScript;

impl MapScript for EmptyMapScript {
    fn on_load(&mut self, _world: &mut World) {}
    fn on_event(&mut self, _world: &mut World, _event_type: EventType, _event_id: i32) {}
}

pub mod map01;
pub mod map02;
pub mod map03;

/// Exclusive startup system to load the initial map script (Map 01).
/// This runs after standard startup systems to apply map-specific logic.
pub fn setup_initial_map_exclusive(world: &mut World) {
    // Initialize empty MapData resource first
    world.insert_resource(crate::resources::MapData::default());

    // Create Map01 Script
    let mut script = Box::new(map01::Map01Script);

    // Trigger on_load (will populate MapData)
    script.on_load(world);

    // Store in Resource
    world.insert_resource(CurrentMapScript(script));

    // Log
    if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
        action_log.add_message("System: Initial Map Script (Map01) Loaded.".to_string());
    }
}

/// System to handle map triggers (On, Action, Search, etc) by delegating to the current map script.
/// This must be an exclusive system to allow &mut World access for the script.
pub fn handle_map_triggers_exclusive(world: &mut World) {
    use crate::components::TilePosition;
    use crate::resources::map_data::EventType;

    // 1. Collect triggers
    let mut triggers = Vec::new();

    // --- On Trigger ---
    let mut player_pos = None;
    if let Some(query) = world
        .query_filtered::<&TilePosition, With<crate::components::Player>>()
        .iter(world)
        .next()
    {
        player_pos = Some((query.x, query.y));
    }

    if let Some((px, py)) = player_pos {
        // 직전 평가 위치를 리소스에서 읽는다 (없으면 기본값 삽입). Option은 Copy라 값만 꺼내고 빌림은 즉시 해제.
        let last_pos = world
            .get_resource_or_insert_with(LastTriggerTile::default)
            .0;
        let pos_changed = last_pos != Some((px, py));

        if pos_changed {
            if let Some(map_data) = world.get_resource::<crate::resources::MapData>() {
                for event in &map_data.events {
                    if event.pos.0 == px && event.pos.1 == py && event.event_type == EventType::On {
                        triggers.push((EventType::On, event.id));
                    }
                }
            }
            world.resource_mut::<LastTriggerTile>().0 = Some((px, py));
        }
    }

    // --- Input Triggers (Action, Search, Read, Open) ---
    let (ui_look, ui_talk, ui_search, ui_action, ui_inventory, ui_system) = {
        let mut queue = world.resource_mut::<crate::ui::input::UiActionQueue>();
        let mut l = false;
        let mut t = false;
        let mut s = false;
        let mut a = false;
        let mut inv = false;
        let mut sys = false;
        for action in queue.actions.drain(..) {
            // Debug: println!("[UI] Action Queue: {:?}", action);
            match action {
                crate::ui::input::ButtonAction::Look => l = true,
                crate::ui::input::ButtonAction::Talk => t = true,
                crate::ui::input::ButtonAction::Search => s = true,
                crate::ui::input::ButtonAction::Action => a = true,
                crate::ui::input::ButtonAction::Inventory => inv = true,
                crate::ui::input::ButtonAction::System => sys = true,
            }
        }
        (l, t, s, a, inv, sys)
    };

    if ui_inventory {
        if let Some(mut console) = world.get_resource_mut::<crate::ui::ConsoleLog>() {
            console.add_event_message("System: Inventory toggled (UI)".to_string());
        }
    }
    if ui_system {
        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
            action_log.add_help_message("System: Settings menu (UI)".to_string());
        }
    }

    let mut talk_trigger = None;
    let (trigger_type, auto_toggle_door, focus_pos) = {
        let keyboard = world.resource::<ButtonInput<KeyCode>>();
        let focus_cache = world.resource::<crate::components::FocusCache>();
        let mut tt = None;
        let mut auto_door = false;

        // Universal Action Trigger (A Key, UI Action Button, Enter, Space)
        let universal_action = keyboard.just_pressed(KeyCode::KeyA)
            || keyboard.just_pressed(KeyCode::Enter)
            || keyboard.just_pressed(KeyCode::Space)
            || ui_action;

        if focus_cache.focus_type != crate::components::FocusType::None {
            if universal_action {
                // 'A' key / Action button triggers WHATEVER is in focus
                match focus_cache.focus_type {
                    crate::components::FocusType::Action => tt = Some(EventType::Action),
                    crate::components::FocusType::Search => tt = Some(EventType::Search),
                    crate::components::FocusType::Look => tt = Some(EventType::Read),
                    crate::components::FocusType::Open => {
                        if focus_cache.event_id.is_some() {
                            tt = Some(EventType::Open);
                        } else {
                            auto_door = true;
                        }
                    }
                    crate::components::FocusType::Talk => {
                        if let Some(npc_id) = focus_cache.npc_id {
                            talk_trigger = Some((npc_id as i32, "hello".to_string()));
                        }
                    }
                    _ => {}
                }
            } else {
                // Specialized Buttons
                if ui_talk || keyboard.just_pressed(KeyCode::KeyW) {
                    if focus_cache.focus_type == crate::components::FocusType::Talk {
                        if let Some(npc_id) = focus_cache.npc_id {
                            talk_trigger = Some((npc_id as i32, "hello".to_string()));
                        }
                    }
                } else if ui_search || keyboard.just_pressed(KeyCode::KeyS) {
                    if focus_cache.focus_type == crate::components::FocusType::Search {
                        tt = Some(EventType::Search);
                    }
                } else if ui_look || keyboard.just_pressed(KeyCode::KeyR) {
                    if focus_cache.focus_type == crate::components::FocusType::Look {
                        tt = Some(EventType::Read);
                    }
                }
            }
        }
        (tt, auto_door, focus_cache.last_target)
    };

    if let Some(tt) = trigger_type {
        if let Some(eid) = world.resource::<crate::components::FocusCache>().event_id {
            triggers.push((tt, eid));
        }
    }

    // Handle automatic door toggle
    if auto_toggle_door {
        if let Some((door_x, door_y)) = focus_pos {
            let current_tile = world
                .get_resource::<crate::resources::MapData>()
                .and_then(|md| md.get_tile(door_x, door_y));

            if let Some(tile_id) = current_tile {
                crate::resources::MapData::set_tile_and_update_sprite(
                    world,
                    door_x,
                    door_y,
                    tile_id ^ 1,
                );
            }
        }
    }

    // --- Time Triggers ---
    if let Some(time) = world.get_resource::<Time>() {
        let delta_secs = time.delta_secs();

        if let Some(mut time_events) =
            world.get_resource_mut::<crate::resources::time_events::TimeEvents>()
        {
            time_events.update(delta_secs);

            let processed = time_events.check();
            for eid in processed {
                triggers.push((EventType::Time, eid));
            }
        }
    }

    // 2. Execute triggers
    if !triggers.is_empty() || talk_trigger.is_some() {
        world.resource_scope(|world, mut script_res: Mut<CurrentMapScript>| {
            let script = &mut script_res.0;

            for (etype, eid) in triggers {
                script.on_event(world, etype, eid);
            }

            if let Some((npc_id, text)) = talk_trigger {
                if let Some(response) = script.on_talk(world, npc_id as i32, &text) {
                    if let Some(mut console) = world.get_resource_mut::<crate::ui::ConsoleLog>() {
                        console.add_message(format!("NPC: {}", response));
                    }
                }
            }
        });
    }
}

/// 공통: 맵 데이터(ASCII, 이벤트, NPC)를 받아서 MapData 리소스를 초기화하는 함수
pub fn load_map_data_common(
    world: &mut World,
    map_ascii: &[&str],
    raw_events: &[(u32, u32, EventType, i32, i32)],
    raw_npcs: &[(u32, u32, i32, &str)],
) {
    use crate::resources::{MapData, MapEvent, NPCSpawn};

    // 1. Parse ASCII Parsing
    let mut tiles: Vec<Vec<u32>> = Vec::new();
    let height = map_ascii.len();

    // 최대 너비 계산
    let width = map_ascii
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0);

    for row in map_ascii {
        let mut row_tiles = Vec::new();
        for ch in row.chars() {
            row_tiles.push(char_to_tile_id(ch));
        }
        // 너비 맞추기 (Padding)
        while row_tiles.len() < width {
            row_tiles.push(0);
        }
        tiles.push(row_tiles);
    }

    // 2. Events 생성
    let events: Vec<MapEvent> = raw_events
        .iter()
        .map(|(x, y, event_type, id, flag)| MapEvent {
            pos: (*x, *y),
            event_type: *event_type,
            id: *id,
            flag: *flag,
        })
        .collect();

    // 3. NPC 생성
    let npcs: Vec<NPCSpawn> = raw_npcs
        .iter()
        .map(|(x, y, char_type, name)| NPCSpawn {
            pos: (*x, *y),
            char_type: *char_type,
            name: name.to_string(),
        })
        .collect();

    // 4. MapData 리소스 업데이트
    if let Some(mut map_data) = world.get_resource_mut::<MapData>() {
        map_data.tiles = tiles;
        map_data.events = events;
        map_data.npcs = npcs;
        map_data.width = width as u32;
        map_data.height = height as u32;
    }
}

/// Convert Unicode character to tile ID
/// Mapping: ASCII → WideString → Tile ID
pub fn char_to_tile_id(c: char) -> u32 {
    // 간단한 매핑만 유지하고 복잡한 건 상수를 참조
    match c {
        // Floors
        '　' => 0,
        '▣' => 1,
        '⊙' => 2,
        '▒' => 3,
        '∴' => 4,
        'Θ' => 5,
        '※' => 7,
        'Γ' => 8,

        // Walls
        '▦' => 18,
        '▩' => 19,
        '▤' => 20,
        '▥' => 27,
        '◁' => 21,
        '＜' => 23,
        '≪' => 25,

        // Doors
        'Ｎ' => 42,
        '＃' => 36,
        '３' => 37,
        '＊' => 38,
        '８' => 39,
        '！' => 40,
        '１' => 41,
        '□' => 44,

        // Objects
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

        // Moveable
        '≠' => 144,
        '€' => 145,

        // Stairs
        '↖' => 14,
        '↗' => 15,
        '↙' => 16,
        '↘' => 17,

        _ => 0,
    }
}
