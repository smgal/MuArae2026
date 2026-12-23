use crate::resources::EventType;
use crate::ui::console::ActionLog;
use bevy::prelude::*;

/// Map Script Interface
/// 각 맵의 초기화, 타일 이벤트, NPC 대화, 도구 사용, 증거 제시를 처리한다.
pub trait MapScript: Send + Sync {
    /// 맵이 로드될 때 호출
    fn on_load(&mut self, world: &mut World);

    /// 맵이 언로드될 때 호출
    fn on_unload(&mut self, _world: &mut World) {}

    /// 맵 이벤트 트리거 시 호출 (On, Open, Read, Search, Action, Time)
    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32);

    /// NPC와 대화 시 호출
    fn on_talk(&mut self, _world: &mut World, _npc_id: i32, _question: &str) -> Option<String> {
        None
    }

    /// 손에 든 도구/장비를 포커스 대상(또는 빈 공간)에 [A]로 사용했을 때 호출.
    /// 처리되었으면 `true`를 반환하고, 기본 동작(문 열기 등)으로 넘기려면 `false` 반환.
    fn on_use_item(
        &mut self,
        _world: &mut World,
        _item_id: u32,
        _target_pos: Option<(u32, u32)>,
        _npc_id: Option<u32>,
    ) -> bool {
        false
    }

    /// 대화 중 손에 든 물건을 증거로 `[제시]`하거나 기압계로 `[측정]`했을 때 호출.
    fn on_present_item(
        &mut self,
        _world: &mut World,
        _npc_id: i32,
        _item_id: u32,
    ) -> Option<String> {
        None
    }
}

/// 마지막으로 On 트리거를 평가한 플레이어 타일 위치 (이동 감지용)
#[derive(Resource, Default)]
pub struct LastTriggerTile(pub Option<(u32, u32)>);

/// 현재 활성 맵 스크립트 리소스
#[derive(Resource)]
pub struct CurrentMapScript(pub Box<dyn MapScript>);

impl Default for CurrentMapScript {
    fn default() -> Self {
        CurrentMapScript(Box::new(EmptyMapScript))
    }
}

struct EmptyMapScript;

impl MapScript for EmptyMapScript {
    fn on_load(&mut self, _world: &mut World) {}
    fn on_event(&mut self, _world: &mut World, _event_type: EventType, _event_id: i32) {}
}

pub mod city;
pub mod demo;
pub mod map01;
pub mod map02;
pub mod map03;

/// 현재 캠페인과 맵 ID에 맞는 스크립트 생성
pub fn create_script_for_campaign(
    campaign: crate::core::game_state::ActiveCampaign,
    map_id: u32,
) -> Box<dyn MapScript> {
    match campaign {
        crate::core::game_state::ActiveCampaign::MainCity => city::create_city_script(map_id),
        crate::core::game_state::ActiveCampaign::DemoResidualPressure => {
            demo::create_demo_script(map_id)
        }
    }
}

/// Startup 전용 시스템: 초기 월드(백야항 Map 100)를 준비한 채 타이틀 화면으로 진입
pub fn setup_initial_map_exclusive(world: &mut World) {
    let mut map_data = crate::resources::MapData::default();
    map_data.map_id = 100;
    world.insert_resource(map_data);

    let mut script = city::create_city_script(100);
    script.on_load(world);
    crate::resources::map_overrides::apply_overrides_to_world(world);
    world.insert_resource(CurrentMapScript(script));
}

/// 현재 플레이어가 손에 든 아이템의 ID를 반환하는 헬퍼
pub fn get_equipped_item_id(world: &mut World) -> Option<u32> {
    use crate::components::{Inventory, Player};
    use crate::resources::EquippedItem;

    let eq_idx = world.resource::<EquippedItem>().index?;
    world
        .query_filtered::<&Inventory, With<Player>>()
        .iter(world)
        .next()
        .and_then(|inv| inv.items.get(eq_idx).map(|i| i.item_id))
}

/// 지정한 책/문서 아이템을 `BookReaderState`로 로드하고 첫 페이지 키워드를 자동 수집
fn open_book_for_item(world: &mut World, item_id: u32, enter_book_state: bool) {
    use crate::core::game_state::GameState;
    use crate::resources::{
        BookReaderState, DialogueState, EventFlags, ItemRegistry, MysteryState,
    };
    use crate::ui::console::ConsoleLog;
    use crate::ui::context_dock::{ContextDockState, ContextTab};

    let mystery_snap = world.resource::<MysteryState>().clone();
    let city_snap = world.resource::<crate::resources::CityState>().clone();
    let flags_snap = world.resource::<EventFlags>().flags.clone();
    let flags_tmp = EventFlags { flags: flags_snap };
    {
        let mut br = world.resource_mut::<BookReaderState>();
        br.open_item_with_city(item_id, &mystery_snap, &city_snap, &flags_tmp);
    }
    let first_lines = world.resource::<BookReaderState>().current_lines().to_vec();
    {
        let mut dlg = world.resource_mut::<DialogueState>();
        for line in &first_lines {
            let (_, kws) = crate::ui::console::parse_keyword_sections(
                line,
                crate::ui::console::LogColorType::Normal,
                None,
            );
            for kw in kws {
                dlg.discover_keyword(&kw);
            }
        }
    }
    if enter_book_state {
        let item_name = world.resource::<ItemRegistry>().get_name(item_id);
        world
            .resource_mut::<NextState<GameState>>()
            .set(GameState::BookReader);
        world.resource_mut::<ContextDockState>().active_tab = ContextTab::Book;
        world.resource_mut::<ContextDockState>().dirty = true;
        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
            console.add_event_message(format!("> {{{}}}을(를) 펼쳤다.", item_name));
        }
    }
}

/// 공통 로그 초기화 헬퍼
fn clear_all_logs(world: &mut World) {
    use crate::ui::console::{ActionLog, ConsoleLog, UnifiedLog};
    world.resource_mut::<ConsoleLog>().clear();
    world.resource_mut::<ActionLog>().clear();
    let mut u = world.resource_mut::<UnifiedLog>();
    u.data.clear();
    u.last_action_total = 0;
    u.last_console_total = 0;
}

/// 본편 도시 캠페인 『백야항』 새 게임 시작
fn start_new_city_exclusive(world: &mut World) {
    use crate::components::{Inventory, Item, Player};
    use crate::core::game_state::{ActiveCampaign, GameState};
    use crate::resources::item_registry::city_items;
    use crate::resources::{
        CityState, DialogueState, EquippedItem, EventFlags, MapTransition, TimeEvents,
    };
    use crate::ui::context_dock::{ContextDockState, ContextTab};

    *world.resource_mut::<ActiveCampaign>() = ActiveCampaign::MainCity;
    world.resource_mut::<CityState>().reset();
    world.resource_mut::<EventFlags>().flags.clear();
    world.resource_mut::<DialogueState>().reset_for_city();
    world.resource_mut::<EquippedItem>().index = Some(1); // 위상 접선기 기본 장착
    world.resource_mut::<TimeEvents>().events.clear();
    clear_all_logs(world);

    let mut pq = world.query::<(&mut Player, &mut Inventory)>();
    if let Some((mut player, mut inv)) = pq.iter_mut(world).next() {
        player.name = "서진".to_string();
        inv.items.clear();
        inv.add_item(Item::new(city_items::CITY_NOTEBOOK, 0, 0));
        inv.add_item(Item::new(city_items::PHASE_TERMINAL, 0, 0));
    }

    world
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Exploring);
    {
        let mut dock = world.resource_mut::<ContextDockState>();
        dock.active_tab = ContextTab::HeldItems;
        dock.dirty = true;
    }

    world
        .resource_mut::<MapTransition>()
        .schedule(100, Some(city::overworld::coords::START_SPAWN));
    execute_pending_map_transition(world);

    if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
        action_log.add_monolog_message(
            "=== 『백야항 — 단색의 주사선』 (21:40 · 심리스 시가지) ===".to_string(),
        );
        action_log.add_monolog_message(
            "타 버린 신경을 안고 하층 부두를 떠돌던 내게 낯선 제안이 날아들었다. 바로 앞 술집 '녹슨 닻'의 문을 [A]로 열고 들어가 안쪽 부스의 {유리}를 만나 보자."
                .to_string(),
        );
        action_log.add_monolog_message(
            "[방향키] 이동 · [A] 문 열기/실행 · [Q/S/W] 탐색 · [Z] 도구 · 대로 슬라이드워크(≫/∧) 고속 이동 · [F5] 저장"
                .to_string(),
        );
    }
}

/// 저장된 기록 불러오기 ('이어 하기')
fn continue_saved_game_exclusive(world: &mut World) {
    use crate::components::{Direction, Inventory, Item, Player};
    use crate::core::game_state::{ActiveCampaign, GameState};
    use crate::resources::save_data::SessionSaveCache;
    use crate::resources::{
        CityState, DialogueState, EquippedItem, EventFlags, MapTransition, TimeEvents,
    };
    use crate::systems::save_load_system::load_persisted_save;
    use crate::ui::context_dock::{ContextDockState, ContextTab};

    let Some(save) = load_persisted_save(world.get_resource::<SessionSaveCache>()) else {
        if let Some(mut console) = world.get_resource_mut::<crate::ui::console::ConsoleLog>() {
            console.add_event_message("> 불러올 저장 기록이 없습니다.".to_string());
        }
        return;
    };

    *world.resource_mut::<ActiveCampaign>() = save.campaign;
    *world.resource_mut::<CityState>() = save.city_state.clone();
    world.resource_mut::<EventFlags>().flags = save.event_flags.flags.clone();
    world.resource_mut::<EquippedItem>().index = save.equipped_index;
    world.resource_mut::<TimeEvents>().events.clear();
    clear_all_logs(world);

    {
        let mut dlg = world.resource_mut::<DialogueState>();
        match save.campaign {
            ActiveCampaign::MainCity => dlg.reset_for_city(),
            ActiveCampaign::DemoResidualPressure => dlg.reset_for_demo(),
        }
        if !save.discovered_keywords.is_empty() {
            dlg.discovered_keywords = save.discovered_keywords.clone();
        }
    }

    let mut pq = world.query::<(&mut Player, &mut Inventory, &mut Direction)>();
    if let Some((mut player, mut inv, mut dir)) = pq.iter_mut(world).next() {
        if !save.player.name.is_empty() {
            player.name = save.player.name.clone();
        }
        inv.items = save
            .inventory
            .items
            .iter()
            .cloned()
            .map(Item::from)
            .collect();
        *dir = save.player.direction_to_enum();
    }

    world
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Exploring);
    {
        let mut dock = world.resource_mut::<ContextDockState>();
        dock.active_tab = ContextTab::HeldItems;
        dock.dirty = true;
    }

    world
        .resource_mut::<MapTransition>()
        .schedule(save.map_id, Some((save.player.tile_x, save.player.tile_y)));
    execute_pending_map_transition(world);

    if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
        action_log.add_monolog_message(format!(
            "=== [이어 하기] {} 에서 여정을 재개한다 ===",
            save.location_name
        ));
    }
}

/// 현재 진행 저장 (`[F5]` 또는 도움말 모달 저장 버튼)
fn quick_save_exclusive(world: &mut World) {
    use crate::systems::save_load_system::{capture_save_from_world, persist_save_data};
    if let Some(data) = capture_save_from_world(world) {
        match persist_save_data(world, data) {
            Ok(loc) => {
                if let Some(mut console) =
                    world.get_resource_mut::<crate::ui::console::ConsoleLog>()
                {
                    console.add_event_message(format!(
                        "> [저장 완료] {} — 타이틀의 '이어 하기'에서 재개할 수 있습니다.",
                        loc
                    ));
                }
            }
            Err(err) => {
                if let Some(mut console) =
                    world.get_resource_mut::<crate::ui::console::ConsoleLog>()
                {
                    console.add_event_message(format!("> [저장 실패] {}", err));
                }
            }
        }
    }
}

/// 타이틀 화면으로 복귀
fn return_to_title_exclusive(world: &mut World) {
    use crate::core::game_state::GameState;
    world.resource_mut::<crate::resources::DialogueState>().close();
    world
        .resource_mut::<NextState<GameState>>()
        .set(GameState::TitleScreen);
    if let Some(mut ts) = world.get_resource_mut::<crate::ui::title::TitleScreenState>() {
        ts.dirty = true;
        ts.notice = None;
    }
}

/// 데모 「잔압 04: 숨의 감속」 시작 / 재시작
fn restart_demo_exclusive(world: &mut World) {
    use crate::components::{Inventory, Item, Player};
    use crate::core::game_state::{ActiveCampaign, GameState};
    use crate::resources::item_registry::demo_items;
    use crate::resources::{
        DialogueState, EquippedItem, EventFlags, MapTransition, MysteryState, TimeEvents,
    };
    use crate::ui::context_dock::{ContextDockState, ContextTab};

    *world.resource_mut::<ActiveCampaign>() = ActiveCampaign::DemoResidualPressure;
    world.resource_mut::<MysteryState>().reset();
    world.resource_mut::<EventFlags>().flags.clear();
    world.resource_mut::<DialogueState>().reset_for_demo();
    world.resource_mut::<EquippedItem>().index = None;
    world.resource_mut::<TimeEvents>().events.clear();
    clear_all_logs(world);

    // 인벤토리 및 주인공 이름('카일') 복원
    let mut pq = world.query::<(&mut Player, &mut Inventory)>();
    if let Some((mut player, mut inv)) = pq.iter_mut(world).next() {
        player.name = "카일".to_string();
        inv.items.clear();
        inv.add_item(Item::new(demo_items::CASE_DOSSIER, 0, 0));
        inv.add_item(Item::new(demo_items::BAROMETER, 0, 0));
        inv.add_item(Item::new(demo_items::PRISM_MIRROR, 0, 0));
    }

    world
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Exploring);
    {
        let mut dock = world.resource_mut::<ContextDockState>();
        dock.active_tab = ContextTab::HeldItems;
        dock.dirty = true;
    }

    world.resource_mut::<MapTransition>().schedule(1, None);
    execute_pending_map_transition(world);

    if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
        action_log.add_monolog_message(
            "=== 『잔압 04: 숨의 감속』 — 제4 기압구역 야간 순찰 (03:25) ===".to_string(),
        );
        action_log.add_monolog_message(
            "03:40 정기 실험을 앞둔 수석 공학자 {베른}의 부탁으로 구역 {순찰}에 나섰다. 먼저 북서쪽 해부실의 {베른} 박사와 남서쪽 휴게실의 {엘렌}을 만나 보자."
                .to_string(),
        );
        action_log.add_monolog_message(
            "[방향키] 이동 · [Q/S/W] 탐색 · [A] 실행 · [Z] 도구 전환 (수첩/기압계/거울) · [F1] 도움말/타이틀"
                .to_string(),
        );
    }
}

/// 예약된 `MapTransition`을 실제로 실행 (기존 엔티티 제거 -> 새 MapScript 로드 -> 타일/NPC 재스폰 -> 플레이어·카메라 스냅)
pub fn execute_pending_map_transition(world: &mut World) {
    use crate::components::{
        FocusCache, FocusHighlight, FocusTarget, MainCamera, MapEntity, Player, TilePosition,
    };
    use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
    use crate::resources::tile_sheet::TileSheet;
    use crate::resources::{MapData, MapTransition, ScreenColorMask, TimeEvents};
    use crate::systems::map_renderer::{render_map_tiles_around, spawn_npcs};

    let (target_map_id, target_pos) = {
        let mut tr = world.resource_mut::<MapTransition>();
        let Some(id) = tr.target_map_id.take() else {
            return;
        };
        (id, tr.target_position.take())
    };

    // 1. 기존 스크립트 언로드
    world.resource_scope(|world, mut script_res: Mut<CurrentMapScript>| {
        script_res.0.on_unload(world);
    });

    // 2. 기존 맵 타일·그림자·NPC·포커스 엔티티 정리
    let to_despawn: Vec<Entity> = world
        .query_filtered::<
            Entity,
            Or<(
                With<MapEntity>,
                With<FocusTarget>,
                With<FocusHighlight>,
                With<crate::systems::shadow::Shadow>,
            )>,
        >()
        .iter(world)
        .collect();
    for entity in to_despawn {
        world.despawn(entity);
    }

    // 3. 포커스·트리거·시간 이벤트 리셋
    world.resource_mut::<FocusCache>().clear_manual();
    world.resource_mut::<FocusCache>().last_player_tile = None;
    world
        .get_resource_or_insert_with(LastTriggerTile::default)
        .0 = None;
    world.resource_mut::<TimeEvents>().events.clear();

    // 4. 새 MapData 및 새 MapScript 로드
    {
        let mut md = world.resource_mut::<MapData>();
        *md = MapData::default();
        md.map_id = target_map_id;
    }

    let campaign = *world.resource::<crate::core::game_state::ActiveCampaign>();
    let mut new_script = create_script_for_campaign(campaign, target_map_id);
    new_script.on_load(world);
    let override_count = crate::resources::map_overrides::apply_overrides_to_world(world);
    if override_count > 0 {
        eprintln!(
            "[MapOverrides] 맵 {} 사용자 편집 타일 {}개 적용 완료",
            target_map_id, override_count
        );
    }
    world.insert_resource(CurrentMapScript(new_script));

    // 5. 새 맵 타일 & NPC 스폰 (대규모 맵은 목표 좌표 기준 31×25 윈도우 스폰)
    let map_snapshot = world.resource::<MapData>().clone();
    let color_mask = world.resource::<ScreenColorMask>().color;
    let tile_sheet_clone = world.get_resource::<TileSheet>().cloned();

    let safe_target = target_pos.filter(|&(x, y)| {
        map_snapshot
            .get_tile(x, y)
            .is_some_and(crate::core::tiles::is_moveable_tile)
    });
    let (tx, ty) = safe_target
        .or(map_snapshot.spawn_pos)
        .unwrap_or((map_snapshot.width / 2, map_snapshot.height / 2));

    // Images를 불변 참조하면서 spawn하기 위해 CommandQueue 사용
    let mut queue = bevy::ecs::world::CommandQueue::default();
    {
        let images = world.resource::<Assets<Image>>();
        let mut commands = Commands::new(&mut queue, world);
        render_map_tiles_around(
            &mut commands,
            &map_snapshot,
            tile_sheet_clone.as_ref(),
            images,
            color_mask,
            Some((tx, ty)),
        );
        spawn_npcs(&mut commands, &map_snapshot);
    }
    queue.apply(world);

    // 6. 플레이어 위치 이동 + 카메라 즉시 스냅
    let world_x = tx as f32 * TILE_WIDTH + TILE_WIDTH / 2.0;
    let world_y = (map_snapshot.height - ty - 1) as f32 * TILE_HEIGHT + TILE_HEIGHT / 2.0;

    let mut player_q = world.query_filtered::<(&mut Transform, &mut TilePosition), With<Player>>();
    if let Some((mut trans, mut tile_pos)) = player_q.iter_mut(world).next() {
        trans.translation.x = world_x;
        trans.translation.y = world_y;
        tile_pos.x = tx;
        tile_pos.y = ty;
    }

    let mut cam_q = world.query_filtered::<&mut Transform, (With<MainCamera>, Without<Player>)>();
    if let Some(mut cam_trans) = cam_q.iter_mut(world).next() {
        cam_trans.translation.x = world_x;
        cam_trans.translation.y = world_y;
    }

    // 마지막 트리거 타일 기록 (진입 즉시 출발 포탈이 재발동되는 루프 방지)
    world
        .get_resource_or_insert_with(LastTriggerTile::default)
        .0 = Some((tx, ty));

    // 본편 도시 모드에서는 맵 전환 시 자동 체크포인트 저장 (타이틀 '이어 하기' 신뢰성 확보)
    let is_city = *world.resource::<crate::core::game_state::ActiveCampaign>()
        == crate::core::game_state::ActiveCampaign::MainCity;
    if is_city {
        if let Some(snap) = crate::systems::save_load_system::capture_save_from_world(world) {
            let _ = crate::systems::save_load_system::persist_save_data(world, snap);
        }
    }
}

/// 통합 입력·상태·맵 트리거 디스패치 시스템 (PreUpdate, Exclusive)
/// 키보드와 UI 버튼 클릭을 단일 경로로 소비하고 `GameState`에 따라 입력을 제어한다.
pub fn handle_map_triggers_exclusive(world: &mut World) {
    use crate::components::{FocusCache, FocusType, Inventory, Player, TilePosition};
    use crate::core::game_state::GameState;
    use crate::resources::{
        BookReaderState, DialogueState, EquippedItem, EventType, ItemRegistry, MysteryState,
        ScreenColorMask,
    };
    use crate::ui::console::ConsoleLog;
    use crate::ui::context_dock::{ContextDockState, ContextTab};
    use crate::ui::input::{ButtonAction, UiActionQueue};
    use crate::ui::inventory::InventoryModalState;

    // 0. 타이틀 메뉴 / 빠른 저장 / 캠페인 전환 요청 선처리
    let pending_req = world
        .resource_mut::<crate::core::game_state::PendingLaunch>()
        .request
        .take();
    if let Some(req) = pending_req {
        use crate::core::game_state::LaunchRequest;
        match req {
            LaunchRequest::StartNewCity => {
                start_new_city_exclusive(world);
                return;
            }
            LaunchRequest::ContinueSaved => {
                continue_saved_game_exclusive(world);
                return;
            }
            LaunchRequest::StartDemo => {
                restart_demo_exclusive(world);
                return;
            }
            LaunchRequest::ReturnToTitle => {
                return_to_title_exclusive(world);
                return;
            }
            LaunchRequest::QuickSave => {
                quick_save_exclusive(world);
                return;
            }
        }
    }

    let current_state = *world.resource::<State<GameState>>().get();
    if current_state == GameState::TitleScreen {
        world.resource_mut::<UiActionQueue>().actions.clear();
        return;
    }

    // 0-b. 보류 중인 데모 재시작 / 맵 전환 선처리
    if world.resource::<MysteryState>().pending_restart {
        world.resource_mut::<MysteryState>().pending_restart = false;
        restart_demo_exclusive(world);
        return;
    }
    if world
        .resource::<crate::resources::MapTransition>()
        .target_map_id
        .is_some()
    {
        execute_pending_map_transition(world);
        return;
    }

    // 1. UI 버튼 클릭 큐 소비
    let ui_actions: Vec<ButtonAction> = world
        .resource_mut::<UiActionQueue>()
        .actions
        .drain(..)
        .collect();

    // 2. 전역 및 상태별 키 입력 읽기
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
        key_tab,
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
            kb.just_pressed(KeyCode::Tab),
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
    let mut act_dialogue_present = false;
    let mut act_dialogue_close = false;
    let mut act_book_prev = false;
    let mut act_book_next = false;
    let mut act_book_close = false;
    let mut act_restart = false;
    let mut act_quick_save = false;
    let mut act_return_title = false;
    let mut act_clear_focus = false;
    let mut act_quick_load = false;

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
            ButtonAction::ClearFocus => act_clear_focus = true,
            ButtonAction::CycleEquippedNext => act_cycle_equip = 1,
            ButtonAction::SelectEquipped(opt_idx) => {
                let already_selected = world.resource::<EquippedItem>().index == opt_idx;
                world.resource_mut::<EquippedItem>().index = opt_idx;
                world.resource_mut::<ContextDockState>().dirty = true;
                // 이미 손에 든 책을 한 번 더 클릭하면 즉시 열람(BookReader) 진입!
                if already_selected && current_state == GameState::Exploring {
                    if let Some(item_id) = get_equipped_item_id(world) {
                        if world.resource::<ItemRegistry>().is_book(item_id) {
                            open_book_for_item(world, item_id, true);
                        }
                    }
                }
            }
            ButtonAction::SwitchContextTab(tab) => {
                if tab == ContextTab::Book {
                    let default_book = match *world.resource::<crate::core::game_state::ActiveCampaign>() {
                        crate::core::game_state::ActiveCampaign::MainCity => {
                            crate::resources::item_registry::city_items::CITY_NOTEBOOK
                        }
                        crate::core::game_state::ActiveCampaign::DemoResidualPressure => {
                            crate::resources::item_registry::demo_items::CASE_DOSSIER
                        }
                    };
                    let target_book = get_equipped_item_id(world)
                        .filter(|&id| world.resource::<ItemRegistry>().is_book(id))
                        .unwrap_or(default_book);
                    open_book_for_item(world, target_book, false);
                }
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
            ButtonAction::DialoguePresentEquipped => act_dialogue_present = true,
            ButtonAction::DialogueClose => act_dialogue_close = true,
            ButtonAction::BookPrevPage => act_book_prev = true,
            ButtonAction::BookNextPage => act_book_next = true,
            ButtonAction::BookClose => act_book_close = true,
            ButtonAction::RestartDemo => act_restart = true,
            ButtonAction::QuickSave => act_quick_save = true,
            ButtonAction::QuickLoad => act_quick_load = true,
            ButtonAction::ToggleMap | ButtonAction::MapToggleMode | ButtonAction::MapClose => {
                use crate::ui::map_overlay::MapOverlayState;
                let mut overlay = world.resource_mut::<MapOverlayState>();
                match action {
                    ButtonAction::ToggleMap if current_state == GameState::Exploring => overlay.open = !overlay.open,
                    ButtonAction::MapToggleMode if overlay.open => overlay.mode = overlay.mode.toggle(),
                    ButtonAction::MapClose => overlay.open = false,
                    _ => {}
                }
                overlay.ui_dirty = true;
                overlay.last_render_key = None;
            }
            ButtonAction::ReturnToTitle => act_return_title = true,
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

    if act_restart {
        restart_demo_exclusive(world);
        return;
    }
    if act_quick_save {
        quick_save_exclusive(world);
        if current_state == GameState::HelpModal && world.resource::<crate::ui::mobile::MobileLayout>().active {
            world.resource_mut::<NextState<GameState>>().set(GameState::Exploring);
        }
        return;
    }
    if act_quick_load {
        continue_saved_game_exclusive(world);
        if current_state == GameState::HelpModal {
            world.resource_mut::<NextState<GameState>>().set(GameState::Exploring);
        }
        return;
    }
    if act_return_title {
        return_to_title_exclusive(world);
        return;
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

    // 모달 토글 ([I] 가방 / [F1] 도움말)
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

    if matches!(
        current_state,
        GameState::InventoryModal | GameState::HelpModal
    ) {
        return;
    }

    // ==================== DIALOGUE 상태 처리 ====================
    if current_state == GameState::Dialogue {
        if key_esc || act_dialogue_close || act_primary {
            world.resource_mut::<DialogueState>().close();
            world
                .resource_mut::<NextState<GameState>>()
                .set(GameState::Exploring);
            if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                console.add_event_message("> 대화를 마쳤다.".to_string());
            }
            return;
        }

        // 대화 중에도 [Tab] 또는 [Z] 버튼으로 제시할 증거품 순환 가능
        if key_tab || act_cycle_equip != 0 {
            let inv_len = world
                .query_filtered::<&Inventory, With<Player>>()
                .iter(world)
                .next()
                .map(|inv| inv.items.len())
                .unwrap_or(0);
            let mut eq = world.resource_mut::<EquippedItem>();
            if key_shift {
                eq.cycle_prev(inv_len);
            } else {
                eq.cycle_next(inv_len);
            }
            world.resource_mut::<ContextDockState>().dirty = true;
        }

        // [제시: <손에 든 물건>] 또는 [측정: 청동 기압계] 처리
        if act_dialogue_present {
            let (npc_id, npc_name) = {
                let dlg = world.resource::<DialogueState>();
                (dlg.npc_id, dlg.npc_name.clone())
            };
            if let (Some(nid), Some(item_id)) = (npc_id, get_equipped_item_id(world)) {
                let item_name = world.resource::<ItemRegistry>().get_name(item_id);
                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    let verb = if item_id == crate::resources::item_registry::demo_items::BAROMETER
                    {
                        "측정"
                    } else {
                        "제시"
                    };
                    console.add_event_message(format!("> [{}] {}", verb, item_name));
                }
                let response =
                    world.resource_scope(|world, mut script_res: Mut<CurrentMapScript>| {
                        script_res.0.on_present_item(world, nid as i32, item_id)
                    });
                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    match response {
                        Some(reply) => console.add_message(format!("{}: \"{}\"", npc_name, reply)),
                        None => console.add_message(format!(
                            "{}: \"그 '{}'이(가) 나랑 무슨 상관이지?\"",
                            npc_name, item_name
                        )),
                    }
                }
                world.resource_mut::<ContextDockState>().dirty = true;
            }
            return;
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
                            "{}: \"'{}'에 대해서는 따로 할 말이 없어.\"",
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
                console.add_event_message("> 기록을 덮었다.".to_string());
            }
            return;
        }
        if key_pgup || key_left || act_book_prev {
            if world.resource_mut::<BookReaderState>().prev_page() {
                let book_snap = world.resource::<BookReaderState>().current_lines().to_vec();
                let mut dlg = world.resource_mut::<DialogueState>();
                for line in &book_snap {
                    let (_, kws) = crate::ui::console::parse_keyword_sections(
                        line,
                        crate::ui::console::LogColorType::Normal,
                        None,
                    );
                    for kw in kws {
                        dlg.discover_keyword(&kw);
                    }
                }
            }
            world.resource_mut::<ContextDockState>().dirty = true;
            return;
        }
        if key_pgdn || key_right || key_space || key_enter || act_book_next || act_primary {
            let advanced = world.resource_mut::<BookReaderState>().next_page();
            if advanced {
                let book_snap = world.resource::<BookReaderState>().current_lines().to_vec();
                let mut dlg = world.resource_mut::<DialogueState>();
                for line in &book_snap {
                    let (_, kws) = crate::ui::console::parse_keyword_sections(
                        line,
                        crate::ui::console::LogColorType::Normal,
                        None,
                    );
                    for kw in kws {
                        dlg.discover_keyword(&kw);
                    }
                }
                world.resource_mut::<ContextDockState>().dirty = true;
            } else {
                world
                    .resource_mut::<NextState<GameState>>()
                    .set(GameState::Exploring);
                if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                    console.add_event_message("> 마지막 페이지를 읽고 기록을 덮었다.".to_string());
                }
            }
            return;
        }
        return;
    }

    // ==================== EXPLORING 상태 처리 ====================
    if key_esc || act_clear_focus {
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

    // --- On Trigger (타일 진입) + 이동 시 폐압 ΔP 미세 소모 ---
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
            if last_pos.is_some() {
                match *world.resource::<crate::core::game_state::ActiveCampaign>() {
                    crate::core::game_state::ActiveCampaign::DemoResidualPressure => {
                        if let Some(warn_msg) = world.resource_mut::<MysteryState>().on_player_step()
                        {
                            if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                                console.add_event_message(format!("> [주의] {}", warn_msg));
                            }
                        }
                    }
                    crate::core::game_state::ActiveCampaign::MainCity => {
                        world
                            .resource_mut::<crate::resources::CityState>()
                            .on_player_step();
                    }
                }
            }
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
        let (ftype, eid, npc_id, tname, ltarget, manual_mode) = {
            let fc = world.resource::<FocusCache>();
            (
                fc.focus_type,
                fc.event_id,
                fc.npc_id,
                fc.target_name.clone(),
                fc.last_target,
                fc.manual_mode,
            )
        };
        focus_pos = ltarget;

        // 1) 손에 든 도구(is_tool)가 있고 수동 대화([W]) 모드가 아닐 때 도구 우선 시도
        let equipped_id = get_equipped_item_id(world);
        let is_tool = equipped_id
            .map(|id| world.resource::<ItemRegistry>().is_tool(id))
            .unwrap_or(false);

        let mut handled_by_tool = false;
        if let Some(item_id) = equipped_id {
            if is_tool && manual_mode != Some(FocusType::Talk) {
                // NPC를 향한 경우: 데모 청동 기압계 / 본편 전자교란기만 직접 사용, 그 외 도구는 대화로 넘김
                let try_tool = if ftype == FocusType::Talk {
                    item_id == crate::resources::item_registry::demo_items::BAROMETER
                        || item_id == crate::resources::item_registry::city_items::EMP_DISRUPTOR
                } else {
                    true
                };
                if try_tool {
                    handled_by_tool =
                        world.resource_scope(|world, mut script_res: Mut<CurrentMapScript>| {
                            script_res.0.on_use_item(world, item_id, focus_pos, npc_id)
                        });
                    if handled_by_tool {
                        // 월드 공간 1비트 텔레메트리 펄스 자동 발사
                        use crate::resources::item_registry::demo_items;
                        use crate::systems::telemetry_fx::{PulseKind, TelemetryPulseQueue};
                        let pulse_kind = match item_id {
                            demo_items::BAROMETER => Some(PulseKind::Barometer),
                            demo_items::TUNING_ROD => Some(PulseKind::Acoustic),
                            demo_items::PRISM_MIRROR => Some(PulseKind::Prism),
                            _ => None,
                        };
                        if let Some(kind) = pulse_kind {
                            if let Some((tx, ty)) = focus_pos.or(player_pos) {
                                if let Some(mut q) = world.get_resource_mut::<TelemetryPulseQueue>()
                                {
                                    q.push(tx, ty, kind);
                                }
                            }
                        }
                    }
                }
            }
        }

        if !handled_by_tool {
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
                    // 포커스 없을 때: 손에 든 책 열람 또는 도구 빈공간 사용
                    if let Some(item_id) = equipped_id {
                        let is_book = world.resource::<ItemRegistry>().is_book(item_id);
                        let item_name = world.resource::<ItemRegistry>().get_name(item_id);
                        if is_book {
                            open_book_for_item(world, item_id, true);
                        } else if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                            console.add_event_message(format!(
                                "> 손에 든 {}을(를) 사용할 대상이 주변에 없다.",
                                item_name
                            ));
                        }
                    } else if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                        console.add_event_message(
                            "> 주변을 둘러보았다. [Q] 보기 / [S] 찾기 / [W] 대화 / [Z] 도구 선택."
                                .to_string(),
                        );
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

    // --- 대화 시작 처리 ---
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

    // --- 최초 시간 가속(55 bar -> 2x) 도달 시 서스펜스 자각 로그 (데모 전용) ---
    let is_demo = *world.resource::<crate::core::game_state::ActiveCampaign>()
        == crate::core::game_state::ActiveCampaign::DemoResidualPressure;
    let trigger_dilation_notice = if is_demo {
        let mut ms = world.resource_mut::<MysteryState>();
        if ms.ambient_pressure >= 55.0 && !ms.noticed_time_dilation {
            ms.noticed_time_dilation = true;
            true
        } else {
            false
        }
    } else {
        false
    };
    if trigger_dilation_notice {
        if let Some(mut action_log) = world.get_resource_mut::<ActionLog>() {
            action_log.add_monolog_message(
                "공기가 눈에 띄게 묵직해졌다(55 bar). 가슴 속 아르곤의 흐름이 느려지고—외부 시계가 체감보다 2배 빠르게 돌아가기 시작했다."
                    .to_string(),
            );
        }
    }

    // --- 스크립트 실행 중 예약된 맵 전환 즉시 반영 ---
    if world
        .resource::<crate::resources::MapTransition>()
        .target_map_id
        .is_some()
    {
        execute_pending_map_transition(world);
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

    let mut tiles: Vec<Vec<u32>> = Vec::new();
    let height = map_ascii.len();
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
        while row_tiles.len() < width {
            row_tiles.push(0);
        }
        tiles.push(row_tiles);
    }

    let events: Vec<MapEvent> = raw_events
        .iter()
        .map(|(x, y, event_type, id, flag)| MapEvent {
            pos: (*x, *y),
            event_type: *event_type,
            id: *id,
            flag: *flag,
        })
        .collect();

    let npcs: Vec<NPCSpawn> = raw_npcs
        .iter()
        .map(|(x, y, char_type, name)| NPCSpawn {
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
        map_data.tile_labels.clear();
        map_data.zones.clear();
    }
}

/// Convert Unicode character to tile ID (원작 타일 + SF 데모 Row 10 타일)
pub fn char_to_tile_id(c: char) -> u32 {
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

        // Doors & Windows
        'Ｎ' => 42,
        '＃' => 36,
        '３' => 37,
        '＊' => 38,
        '８' => 39,
        '！' => 40,
        '１' => 41,
        '□' => 44,

        // Legacy Objects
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

        // SF Demo Objects & Conduits (Row 10: 180..196)
        '＠' => 180, // 아르곤 폐 통 보관대
        '＆' => 181, // 아르곤 충전 콘솔
        '†' => 182,  // 베른의 정지된 동체
        '◎' => 183,  // 해부용 반사경
        '○' => 184,  // 세슘 벽시계
        '≡' => 185,  // 배출 환기구
        '⊕' => 186,  // 기압 배관 밸브
        '☆' => 187,  // 금박 기억 공명기
        '●' => 188,  // 아르곤 대형 저장조
        '■' => 189,  // 보안 CRT 단말
        '門' => 190, // 봉인 격벽 에어락 (닫힘)
        '開' => 191, // 열린 격벽 에어락
        '▽' => 192,  // 지하 해치 (닫힘)
        '▼' => 193,  // 지하 해치 (열림)
        '─' => 194,  // 가로 기압 바닥 배관
        '★' => 195,  // 금박 작업대
        '│' => 196,  // 세로 기압 바닥 배관

        // 2400 A.D. City Urban Tiles (Row 13: 234..251)
        '＝' => 234, // 아스팔트 도로
        '・' => 235, // 도시 보도 블록
        '≫' => 236, // 가로 슬라이드워크
        '∧' => 237, // 세로 슬라이드워크
        '田' => 238, // 고층 빌딩 유리 외벽
        '電' => 239, // 상업 구역 네온 간판 벽
        '井' => 240, // 보안 철망 펜스
        '昇' => 241, // 승강기 문
        '回' => 242, // 승강기 / 로비 바닥
        '☎' => 243, // 거리 정보 키오스크
        '┳' => 244, // 술집/상점 카운터
        '醫' => 245, // 신경 시술대
        '機' => 246, // 대형 광선 서버 랙
        '轨' => 247, // 지하철 선로 바닥
        '網' => 248, // 하수 배수 격자 / 지하 맨홀
        '燈' => 249, // 가로등 / 구역 표지등
        '通' => 250, // 보안 검문 게이트 열림
        '檢' => 251, // 보안 검문 게이트 닫힘

        _ => 0,
    }
}
