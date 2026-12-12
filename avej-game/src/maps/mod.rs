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
    let mut map_data = crate::resources::MapData::default();
    map_data.map_id = 1;
    world.insert_resource(map_data);

    // Create Map01 Script
    let mut script = Box::new(map01::Map01Script);

    // Trigger on_load (will populate MapData)
    script.on_load(world);

    // Store in Resource
    world.insert_resource(CurrentMapScript(script));

    // Log
    if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
        action_log.add_monolog_message(
            "어두운 청색 계통의 {단색의 세계}가 펼쳐져 있다. [F1] 도움말 · [F2] 색조 전환"
                .to_string(),
        );
    }
}

/// 통합 입력·상태·맵 트리거 디스패치 시스템 (PreUpdate, Exclusive)
/// 키보드와 UI 버튼 클릭을 단일 경로로 소비하고 `GameState`에 따라 입력을 제어한다.
pub fn handle_map_triggers_exclusive(world: &mut World) {
    use crate::components::{FocusCache, FocusType, Inventory, Player, TilePosition};
    use crate::core::game_state::GameState;
    use crate::resources::{
        BookReaderState, DialogueState, EquippedItem, EventType, ItemRegistry, ScreenColorMask,
    };
    use crate::ui::console::ConsoleLog;
    use crate::ui::context_dock::{ContextDockState, ContextTab};
    use crate::ui::input::{ButtonAction, UiActionQueue};
    use crate::ui::inventory::InventoryModalState;

    let current_state = *world.resource::<State<GameState>>().get();

    // 1. UI 버튼 클릭 큐 소비
    let ui_actions: Vec<ButtonAction> = world
        .resource_mut::<UiActionQueue>()
        .actions
        .drain(..)
        .collect();

    // 2. 전역 유틸리티 키 읽기 ([F2] 색조 전환은 모든 상태에서 허용)
    let (
        key_f2,
        key_f1,
        key_i,
        key_esc,
        key_q,
        key_s,
        key_w,
        key_a,
        key_enter,
        key_space,
        key_z,
        key_shift,
        key_pgup,
        key_pgdn,
        key_left,
        key_right,
    ) = {
        let kb = world.resource::<ButtonInput<KeyCode>>();
        (
            kb.just_pressed(KeyCode::F2),
            kb.just_pressed(KeyCode::F1),
            kb.just_pressed(KeyCode::KeyI),
            kb.just_pressed(KeyCode::Escape),
            kb.just_pressed(KeyCode::KeyQ) || kb.just_pressed(KeyCode::KeyR),
            kb.just_pressed(KeyCode::KeyS),
            kb.just_pressed(KeyCode::KeyW),
            kb.just_pressed(KeyCode::KeyA),
            kb.just_pressed(KeyCode::Enter),
            kb.just_pressed(KeyCode::Space),
            kb.just_pressed(KeyCode::KeyZ),
            kb.pressed(KeyCode::ShiftLeft) || kb.pressed(KeyCode::ShiftRight),
            kb.just_pressed(KeyCode::PageUp),
            kb.just_pressed(KeyCode::PageDown),
            kb.just_pressed(KeyCode::ArrowLeft),
            kb.just_pressed(KeyCode::ArrowRight),
        )
    };

    // UI 액션 분류
    let mut act_theme = key_f2;
    let mut act_toggle_inv = false;
    let mut act_toggle_help = false;
    let mut act_close_modal = false;
    let mut act_look = false;
    let mut act_search = false;
    let mut act_talk = false;
    let mut act_primary = false;
    let mut act_cycle_focus: isize = 0;
    let mut act_cycle_equip: isize = 0;
    let mut act_dialogue_submit = false;
    let mut act_dialogue_close = false;
    let mut act_book_prev = false;
    let mut act_book_next = false;
    let mut act_book_close = false;

    for action in ui_actions {
        match action {
            ButtonAction::CycleTheme => act_theme = true,
            ButtonAction::ToggleInventory => act_toggle_inv = true,
            ButtonAction::ToggleHelp => act_toggle_help = true,
            ButtonAction::CloseModal => act_close_modal = true,
            ButtonAction::Look => act_look = true,
            ButtonAction::Search => act_search = true,
            ButtonAction::Talk => act_talk = true,
            ButtonAction::Action => act_primary = true,
            ButtonAction::CycleFocusPrev => act_cycle_focus = -1,
            ButtonAction::CycleFocusNext => act_cycle_focus = 1,
            ButtonAction::CycleEquippedNext => act_cycle_equip = 1,
            ButtonAction::SelectEquipped(opt_idx) => {
                world.resource_mut::<EquippedItem>().index = opt_idx;
                world.resource_mut::<ContextDockState>().dirty = true;
            }
            ButtonAction::SwitchContextTab(tab) => {
                let mut dock = world.resource_mut::<ContextDockState>();
                dock.active_tab = tab;
                dock.dirty = true;
            }
            ButtonAction::DialogueKeyword(kw) => {
                if current_state == GameState::Dialogue {
                    world.resource_mut::<DialogueState>().pending_submit = Some(kw);
                } else if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    console.add_event_message(format!(
                        "키워드 {{{}}} — NPC와 대화([W] -> [A]) 중에 질문할 수 있다.",
                        kw
                    ));
                }
            }
            ButtonAction::DialogueSubmit => act_dialogue_submit = true,
            ButtonAction::DialogueClose => act_dialogue_close = true,
            ButtonAction::BookPrevPage => act_book_prev = true,
            ButtonAction::BookNextPage => act_book_next = true,
            ButtonAction::BookClose => act_book_close = true,
            ButtonAction::InventorySelect(idx) => {
                let mut ms = world.resource_mut::<InventoryModalState>();
                ms.selected_index = idx;
                ms.dirty = true;
            }
            ButtonAction::InventoryEquipSelected => {
                let sel = world.resource::<InventoryModalState>().selected_index;
                let has_item = world
                    .query_filtered::<&Inventory, With<Player>>()
                    .iter(world)
                    .next()
                    .is_some_and(|inv| sel < inv.items.len());
                if has_item {
                    world.resource_mut::<EquippedItem>().index = Some(sel);
                    world.resource_mut::<ContextDockState>().dirty = true;
                }
                world
                    .resource_mut::<NextState<GameState>>()
                    .set(GameState::Exploring);
            }
        }
    }

    // [F2] 표준 4종 단색 CRT 색감 순환 (전역 허용)
    if act_theme {
        let next_label = {
            let mut sc = world.resource_mut::<ScreenColorMask>();
            let next_theme = sc.theme.next();
            sc.set_theme(next_theme);
            next_theme.label()
        };
        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
            console.add_event_message(format!("> 모니터 색조 전환: {}", next_label));
        }
    }

    // 모달 닫기 버튼
    if act_close_modal
        && matches!(
            current_state,
            GameState::InventoryModal | GameState::HelpModal
        )
    {
        world
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Exploring);
        return;
    }

    // 모달 토글 ([I] 가방 / [F1] 도움말) — Exploring에서 열기, 해당 모달에서 닫기
    if act_toggle_inv || (current_state == GameState::Exploring && key_i) {
        if current_state == GameState::InventoryModal {
            world
                .resource_mut::<NextState<GameState>>()
                .set(GameState::Exploring);
            return;
        } else if current_state == GameState::Exploring {
            world.resource_mut::<InventoryModalState>().dirty = true;
            world
                .resource_mut::<NextState<GameState>>()
                .set(GameState::InventoryModal);
            return;
        }
    }
    if act_toggle_help || (current_state == GameState::Exploring && key_f1) {
        if current_state == GameState::HelpModal {
            world
                .resource_mut::<NextState<GameState>>()
                .set(GameState::Exploring);
            return;
        } else if current_state == GameState::Exploring {
            world
                .resource_mut::<NextState<GameState>>()
                .set(GameState::HelpModal);
            return;
        }
    }

    // 모달이 열려 있으면 월드/대화/책 로직 중단
    if matches!(
        current_state,
        GameState::InventoryModal | GameState::HelpModal
    ) {
        return;
    }

    // ==================== DIALOGUE 상태 처리 ====================
    if current_state == GameState::Dialogue {
        if key_esc || act_dialogue_close {
            world.resource_mut::<DialogueState>().close();
            world
                .resource_mut::<NextState<GameState>>()
                .set(GameState::Exploring);
            if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                console.add_event_message("> 대화를 마쳤다.".to_string());
            }
            return;
        }

        if act_dialogue_submit || act_primary {
            let mut dlg = world.resource_mut::<DialogueState>();
            let text = dlg.input_text.trim().to_string();
            if !text.is_empty() {
                dlg.pending_submit = Some(text);
                dlg.input_text.clear();
            }
        }

        let submitted = world.resource_mut::<DialogueState>().pending_submit.take();
        if let Some(question) = submitted {
            if question == "작별" || question.eq_ignore_ascii_case("bye") {
                world.resource_mut::<DialogueState>().close();
                world
                    .resource_mut::<NextState<GameState>>()
                    .set(GameState::Exploring);
                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    console.add_event_message("> 대화를 마쳤다.".to_string());
                }
                return;
            }

            let (npc_id, npc_name) = {
                let dlg = world.resource::<DialogueState>();
                (dlg.npc_id, dlg.npc_name.clone())
            };
            if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                console.add_event_message(format!("> 질문: {}", question));
            }
            if let Some(nid) = npc_id {
                let response =
                    world.resource_scope(|world, mut script_res: Mut<CurrentMapScript>| {
                        script_res.0.on_talk(world, nid as i32, &question)
                    });
                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    match response {
                        Some(reply) => console.add_message(format!("{}: \"{}\"", npc_name, reply)),
                        None => console.add_message(format!(
                            "{}: \"'{}'에 대해서는 잘 모르겠군.\"",
                            npc_name, question
                        )),
                    }
                }
            }
        }
        return;
    }

    // ==================== BOOK READER 상태 처리 ====================
    if current_state == GameState::BookReader {
        if key_esc || act_book_close {
            world
                .resource_mut::<NextState<GameState>>()
                .set(GameState::Exploring);
            if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                console.add_event_message("> 책을 다시 덮었다.".to_string());
            }
            return;
        }
        if key_pgup || key_left || act_book_prev {
            world.resource_mut::<BookReaderState>().prev_page();
            world.resource_mut::<ContextDockState>().dirty = true;
            return;
        }
        if key_pgdn || key_right || key_space || key_enter || act_book_next || act_primary {
            let advanced = world.resource_mut::<BookReaderState>().next_page();
            if advanced {
                world.resource_mut::<ContextDockState>().dirty = true;
            } else {
                world
                    .resource_mut::<NextState<GameState>>()
                    .set(GameState::Exploring);
                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    console.add_event_message("> 마지막 페이지를 읽고 책을 덮었다.".to_string());
                }
            }
            return;
        }
        return;
    }

    // ==================== EXPLORING 상태 처리 ====================
    // Esc: 수동 포커스 해제
    if key_esc {
        world.resource_mut::<FocusCache>().clear_manual();
    }

    // [Z] / [Shift+Z]: 손에 든 물건 순환
    if key_z {
        act_cycle_equip = if key_shift { -1 } else { 1 };
    }
    if act_cycle_equip != 0 {
        let inv_len = world
            .query_filtered::<&Inventory, With<Player>>()
            .iter(world)
            .next()
            .map(|inv| inv.items.len())
            .unwrap_or(0);
        let mut eq = world.resource_mut::<EquippedItem>();
        if act_cycle_equip > 0 {
            eq.cycle_next(inv_len);
        } else {
            eq.cycle_prev(inv_len);
        }
        world.resource_mut::<FocusCache>().clear_manual();
        world.resource_mut::<ContextDockState>().dirty = true;
    }

    // [Q] 보기 / [S] 찾기 / [W] 대화 수동 포커스 탐색 및 순환
    if key_q || act_look {
        world
            .resource_mut::<FocusCache>()
            .request_mode(FocusType::Look);
    } else if key_s || act_search {
        world
            .resource_mut::<FocusCache>()
            .request_mode(FocusType::Search);
    } else if key_w || act_talk {
        world
            .resource_mut::<FocusCache>()
            .request_mode(FocusType::Talk);
    } else if act_cycle_focus != 0 {
        world
            .resource_mut::<FocusCache>()
            .cycle_delta(act_cycle_focus);
    }

    // --- On Trigger (타일 진입) ---
    let mut triggers = Vec::new();
    let player_pos = world
        .query_filtered::<&TilePosition, With<Player>>()
        .iter(world)
        .next()
        .map(|p| (p.x, p.y));

    if let Some((px, py)) = player_pos {
        let last_pos = world
            .get_resource_or_insert_with(LastTriggerTile::default)
            .0;
        if last_pos != Some((px, py)) {
            if let Some(map_data) = world.get_resource::<crate::resources::MapData>() {
                for event in &map_data.events {
                    if event.pos == (px, py) && event.event_type == EventType::On {
                        triggers.push((EventType::On, event.id));
                    }
                }
            }
            world.resource_mut::<LastTriggerTile>().0 = Some((px, py));
        }
    }

    // --- 주 실행 액션 ([A] / Enter / Space / UI 주 버튼) ---
    let universal_action = key_a || key_enter || key_space || act_primary;
    let mut talk_start: Option<(u32, String)> = None;
    let mut auto_toggle_door = false;
    let mut focus_pos = None;

    if universal_action {
        let (ftype, eid, npc_id, tname, ltarget) = {
            let fc = world.resource::<FocusCache>();
            (
                fc.focus_type,
                fc.event_id,
                fc.npc_id,
                fc.target_name.clone(),
                fc.last_target,
            )
        };
        focus_pos = ltarget;

        match ftype {
            FocusType::Action => {
                if let Some(id) = eid {
                    triggers.push((EventType::Action, id));
                }
            }
            FocusType::Search => {
                if let Some(id) = eid {
                    triggers.push((EventType::Search, id));
                } else if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    console.add_event_message(format!(
                        "> {}을(를) 찾아보았지만 특별히 눈에 띄는 것이 없다.",
                        tname
                    ));
                }
            }
            FocusType::Look => {
                if let Some(id) = eid {
                    triggers.push((EventType::Read, id));
                } else if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    console.add_event_message(format!(
                        "> {}을(를) 좀 더 자세히 살펴보았다. 평범해 보인다.",
                        tname
                    ));
                }
            }
            FocusType::Open => {
                if let Some(id) = eid {
                    triggers.push((EventType::Open, id));
                } else {
                    auto_toggle_door = true;
                }
            }
            FocusType::Talk => {
                if let Some(nid) = npc_id {
                    talk_start = Some((nid, tname));
                }
            }
            FocusType::None => {
                // 포커스 없을 때: 손에 든 물건 사용 (책이면 BookReader 진입!)
                let equipped_item_id = {
                    let eq_idx = world.resource::<EquippedItem>().index;
                    eq_idx.and_then(|idx| {
                        world
                            .query_filtered::<&Inventory, With<Player>>()
                            .iter(world)
                            .next()
                            .and_then(|inv| inv.items.get(idx).map(|i| i.item_id))
                    })
                };
                if let Some(item_id) = equipped_item_id {
                    let is_book = world.resource::<ItemRegistry>().is_book(item_id);
                    let item_name = world.resource::<ItemRegistry>().get_name(item_id);
                    if is_book {
                        world.resource_mut::<BookReaderState>().current_page = 0;
                        world
                            .resource_mut::<NextState<GameState>>()
                            .set(GameState::BookReader);
                        world.resource_mut::<ContextDockState>().active_tab = ContextTab::Book;
                        world.resource_mut::<ContextDockState>().dirty = true;
                        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                            console.add_event_message(format!("> {{{}}}을(를) 펼쳤다.", item_name));
                        }
                    } else if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                        console.add_event_message(format!(
                            "> 손에 든 {}을(를) 사용할 대상이 주변에 없다.",
                            item_name
                        ));
                    }
                }
            }
        }
    }

    // 자동 문 토글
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
            for eid in time_events.check() {
                triggers.push((EventType::Time, eid));
            }
        }
    }

    // --- 대화 시작 처리 (GameState::Dialogue 진입 + 인사말 전송) ---
    if let Some((npc_id, npc_name)) = talk_start {
        world
            .resource_mut::<DialogueState>()
            .open(npc_id, npc_name.clone());
        world
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Dialogue);
        world.resource_mut::<ContextDockState>().active_tab = ContextTab::Dialogue;
        world.resource_mut::<ContextDockState>().dirty = true;

        let greeting = world.resource_scope(|world, mut script_res: Mut<CurrentMapScript>| {
            script_res.0.on_talk(world, npc_id as i32, "hello")
        });
        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
            match greeting {
                Some(reply) => console.add_message(format!("{}: \"{}\"", npc_name, reply)),
                None => console.add_message(format!("{}: \"무슨 일인가?\"", npc_name)),
            }
        }
    }

    // --- 맵 이벤트 스크립트 실행 ---
    if !triggers.is_empty() {
        world.resource_scope(|world, mut script_res: Mut<CurrentMapScript>| {
            for (etype, eid) in triggers {
                script_res.0.on_event(world, etype, eid);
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
