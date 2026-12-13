//! 본편 도시 캠페인 『백야항』 모듈 (2400 A.D. 풍 4개 구역 + 10층 선우 백탑 + 지하 폐쇄선)

pub mod builder;
pub mod commercial;
pub mod common;
pub mod government;
pub mod handcrafted;
pub mod overworld;
pub mod residential;
pub mod slums;
pub mod spire;

use crate::maps::MapScript;

/// 도시 캠페인 맵 ID(100..=120)에 해당하는 스크립트 생성
pub fn create_city_script(map_id: u32) -> Box<dyn MapScript> {
    match map_id {
        100 => Box::new(overworld::CityOverworldMap),
        101 => Box::new(slums::CitySlumBarMap),
        102 => Box::new(slums::CitySlumClinicMap),
        103 => Box::new(residential::CityResidentialMap),
        104 => Box::new(commercial::CityCommercialHubMap),
        105 => Box::new(commercial::CityArchiveBuildingMap),
        106 => Box::new(government::CityGovernmentAuditMap),
        109 => Box::new(government::CityUndergroundMap),
        111..=120 => Box::new(spire::SunwooSpireMap::new(map_id - 110)),
        _ => Box::new(overworld::CityOverworldMap),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{Inventory, Item, Player, TilePosition};
    use crate::core::tiles::{is_door_tile, is_moveable_tile};
    use crate::resources::item_registry::city_items;
    use crate::resources::{
        BookReaderState, CityEnding, CityState, DialogueState, EventFlags, EventType, ItemRegistry,
        MapData, MapTransition, ScreenColorMask,
    };
    use crate::ui::console::{ActionLog, ConsoleLog};
    use crate::ui::context_dock::ContextDockState;
    use bevy::prelude::*;

    fn setup_city_test_world() -> World {
        let mut world = World::new();
        world.insert_resource(MapData::default());
        world.insert_resource(EventFlags::default());
        world.insert_resource(CityState::default());
        world.insert_resource(DialogueState::default());
        world.insert_resource(BookReaderState::default());
        world.insert_resource(MapTransition::default());
        world.insert_resource(ConsoleLog::new());
        world.insert_resource(ActionLog::default());
        world.insert_resource(ContextDockState::default());
        world.insert_resource(ScreenColorMask::default());
        world.insert_resource(Assets::<Image>::default());

        let mut registry = ItemRegistry::default();
        crate::resources::item_registry::populate_default_items(&mut registry);
        world.insert_resource(registry);

        let mut inv = Inventory::default();
        inv.add_item(Item::new(city_items::CITY_NOTEBOOK, 0, 0));
        inv.add_item(Item::new(city_items::PHASE_TERMINAL, 0, 0));
        world.spawn((
            Player {
                name: "서진".to_string(),
                movement_accumulator: Vec2::ZERO,
            },
            TilePosition { x: 5, y: 22 },
            inv,
        ));
        world
    }

    #[test]
    fn all_city_maps_have_valid_dimensions_walkable_spawns_npcs_and_events() {
        // 1. 256×256 심리스 대도시 Map 100 검증 + 17개 상층/지하 맵 ASCII 행 폭 통일성 검증
        let raw_grids: [(u32, &[&str]); 17] = [
            (101, slums::MAP_101_DATA),
            (102, slums::MAP_102_EXACT),
            (103, residential::MAP_103_DATA),
            (104, commercial::MAP_104_GRID),
            (105, commercial::MAP_105_GRID),
            (106, government::MAP_106_GRID),
            (109, government::MAP_109_CLEAN),
            (111, spire::spire_floor_grid(1)),
            (112, spire::spire_floor_grid(2)),
            (113, spire::spire_floor_grid(3)),
            (114, spire::spire_floor_grid(4)),
            (115, spire::spire_floor_grid(5)),
            (116, spire::spire_floor_grid(6)),
            (117, spire::spire_floor_grid(7)),
            (118, spire::spire_floor_grid(8)),
            (119, spire::spire_floor_grid(9)),
            (120, spire::spire_floor_grid(10)),
        ];

        let mut issues = Vec::new();

        for (map_id, rows) in raw_grids {
            let expected_w = rows[0].chars().count();
            for (y, row) in rows.iter().enumerate() {
                let got = row.chars().count();
                if got != expected_w {
                    issues.push(format!(
                        "map {map_id} row {y:02}: width {got} != {expected_w}"
                    ));
                }
            }
        }

        let all_ids: [u32; 18] = [
            100, 101, 102, 103, 104, 105, 106, 109, 111, 112, 113, 114, 115, 116, 117, 118, 119,
            120,
        ];

        for map_id in all_ids {
            let mut world = setup_city_test_world();
            let mut script = create_city_script(map_id);
            script.on_load(&mut world);
            let md = world.resource::<MapData>();

            if map_id == 100 {
                assert_eq!(md.width, 128, "Map 100 must be 128 tiles wide");
                assert_eq!(md.height, 128, "Map 100 must be 128 tiles high");
                assert!(
                    md.zones.len() >= 30,
                    "Map 100 should define 30+ unique handcrafted zones, got {}",
                    md.zones.len()
                );
                assert!(
                    md.events.len() >= 90,
                    "Map 100 should have rich interactive events across all districts, got {}",
                    md.events.len()
                );
                assert!(
                    md.npcs.len() >= 35,
                    "Map 100 should have bustling citizens & patrol droids, got {}",
                    md.npcs.len()
                );
                // 대표 고유 건축물·공원·부두 Zone 검증
                assert!(md.location_name_at(50, 74).contains("녹슨 닻"));
                assert!(md.location_name_at(80, 50).contains("유리장터"));
                assert!(md.location_name_at(44, 42).contains("선우 백탑 1F"));
                assert!(md.location_name_at(20, 100).contains("공장"));
                assert!(md.location_name_at(87, 100).contains("대공원"));
                assert!(md.location_name_at(29, 120).contains("부두"));
            }

            if md.location_name.is_empty() {
                issues.push(format!("map {map_id} missing location_name"));
            }

            if let Some((sx, sy)) = md.spawn_pos {
                let spawn_tile = md.get_tile(sx, sy).unwrap_or(0);
                if !is_moveable_tile(spawn_tile) {
                    issues.push(format!(
                        "map {map_id} spawn ({sx},{sy}) unwalkable tile={spawn_tile}"
                    ));
                }
            } else {
                issues.push(format!("map {map_id} missing spawn_pos"));
            }

            for npc in &md.npcs {
                let t = md.get_tile(npc.pos.0, npc.pos.1).unwrap_or(0);
                if !is_moveable_tile(t) {
                    issues.push(format!(
                        "map {map_id} NPC '{}' at {:?} unwalkable tile={t}",
                        npc.name, npc.pos
                    ));
                }
                for &(wx, wy) in &npc.patrol_waypoints {
                    let wt = md.get_tile(wx, wy).unwrap_or(0);
                    if !is_moveable_tile(wt) {
                        issues.push(format!(
                            "map {map_id} NPC '{}' waypoint ({wx},{wy}) unwalkable tile={wt}",
                            npc.name
                        ));
                    }
                }
            }

            for ev in &md.events {
                let t = md.get_tile(ev.pos.0, ev.pos.1).unwrap_or(0);
                if t == 0 {
                    issues.push(format!("map {map_id} event {:?} on void tile 0", ev));
                }
                if ev.event_type == EventType::Open && !is_door_tile(t) {
                    issues.push(format!(
                        "map {map_id} Open-event {:?} not on door tile (tile={t})",
                        ev
                    ));
                }
                if ev.event_type == EventType::On && !(is_moveable_tile(t) || is_door_tile(t)) {
                    issues.push(format!(
                        "map {map_id} On-event {:?} unwalkable (tile={t})",
                        ev
                    ));
                }
            }
        }

        assert!(
            issues.is_empty(),
            "City map validation issues:\n{}",
            issues.join("\n")
        );
    }

    #[test]
    fn sliding_window_renderer_bounds_entities_on_256x256_city() {
        use crate::components::MapEntity;
        use crate::systems::map_renderer::{render_map_tiles_around, sync_tile_window_system};
        use crate::systems::visibility::process_map_visibility_system;

        let mut app = App::new();
        app.insert_resource(MapData::default())
            .insert_resource(EventFlags::default())
            .insert_resource(CityState::default())
            .insert_resource(ScreenColorMask::default())
            .insert_resource(Assets::<Image>::default())
            .add_systems(
                Update,
                (sync_tile_window_system, process_map_visibility_system).chain(),
            );

        let mut script = create_city_script(100);
        script.on_load(app.world_mut());

        let spawn = app.world().resource::<MapData>().spawn_pos.unwrap();
        let map_snap = app.world().resource::<MapData>().clone();
        let color = app.world().resource::<ScreenColorMask>().color;

        let mut queue = bevy::ecs::world::CommandQueue::default();
        {
            let images = app.world().resource::<Assets<Image>>();
            let mut cmds = Commands::new(&mut queue, app.world());
            render_map_tiles_around(&mut cmds, &map_snap, None, images, color, Some(spawn));
        }
        queue.apply(app.world_mut());

        let player = app
            .world_mut()
            .spawn((
                Player {
                    name: "서진".to_string(),
                    movement_accumulator: Vec2::ZERO,
                },
                TilePosition {
                    x: spawn.0,
                    y: spawn.1,
                },
            ))
            .id();

        app.update();
        let count_initial = app
            .world_mut()
            .query_filtered::<Entity, With<MapEntity>>()
            .iter(app.world())
            .count();
        assert!(
            count_initial <= 775 && count_initial >= 500,
            "256x256 map must render only a 31x25 sliding window, got {count_initial}"
        );

        // 플레이어를 5타일 동쪽으로 이동시킨 뒤 윈도우가 정상 갱신·가시화되는지 확인
        {
            let mut tp = app.world_mut().get_mut::<TilePosition>(player).unwrap();
            tp.x += 5;
        }
        app.update();
        let count_moved = app
            .world_mut()
            .query_filtered::<Entity, With<MapEntity>>()
            .iter(app.world())
            .count();
        assert!(
            count_moved <= 775 && count_moved >= 500,
            "sliding window must despawn old tiles and spawn new ones, got {count_moved}"
        );

        // 새로 진입한 플레이어 발밑 타일이 즉시 Visibility::Inherited인지 검증
        let px = spawn.0 + 5;
        let py = spawn.1;
        let mut q = app
            .world_mut()
            .query_filtered::<(&TilePosition, &Visibility), With<MapEntity>>();
        let player_tile_vis = q
            .iter(app.world())
            .find(|(tp, _)| tp.x == px && tp.y == py)
            .map(|(_, v)| *v);
        assert_eq!(
            player_tile_vis,
            Some(Visibility::Inherited),
            "player tile inside 256x256 sliding window must be visible"
        );
    }

    #[test]
    fn full_city_campaign_story_and_three_endings_playthrough() {
        let mut world = setup_city_test_world();

        // 1. 256×256 심리스 Map 100 워크인 건물들:
        //    술집 '녹슨 닻' (유리 의뢰) -> 하층 여관 104호 (연화 단서) -> 유리장터 (최 영감 EMP)
        let mut city_map = create_city_script(100);
        city_map.on_load(&mut world);
        assert!(city_map.on_talk(&mut world, 1, "의뢰").is_some());
        assert!(common::has_item(&mut world, city_items::HOSTEL_PASS));

        city_map.on_event(&mut world, EventType::Search, 12);
        city_map.on_event(&mut world, EventType::Search, 13);
        assert!(common::has_item(&mut world, city_items::YEONHWA_MEMO));
        assert!(common::has_item(&mut world, city_items::CIPHER_SHARD));

        assert!(city_map.on_talk(&mut world, 9, "전자교란기").is_some());
        assert!(common::has_item(&mut world, city_items::EMP_DISRUPTOR));

        // 2. 상업 구역 그랜드 호스텔 5F -> 차 실장 면담 -> 행정구역 통행증
        let mut hub = create_city_script(104);
        hub.on_load(&mut world);
        assert!(hub.on_talk(&mut world, 2, "의뢰").is_some());
        assert!(common::has_item(&mut world, city_items::GOV_PASS));

        // 3. 중앙 정보보관소 4F -> 강 선생 잔향 기록체 획득
        let mut archive = create_city_script(105);
        archive.on_load(&mut world);
        archive.on_event(&mut world, EventType::Search, 30);
        assert!(common::has_item(&mut world, city_items::KANG_IMPRINT));

        // 4. 지하 구역 B2 숨겨진 금고 -> 몽상의 거울 조각 획득
        let mut ug = create_city_script(109);
        ug.on_load(&mut world);
        ug.on_event(&mut world, EventType::Open, 10);
        ug.on_event(&mut world, EventType::Action, 20);
        assert!(common::has_item(&mut world, city_items::DREAM_MIRROR));

        // 5. 정부 구역 감찰청 3F -> 한 계장 감찰국 봉인 코드 획득
        let mut gov = create_city_script(106);
        gov.on_load(&mut world);
        assert!(gov.on_talk(&mut world, 1, "봉인").is_some());
        assert!(common::has_item(&mut world, city_items::AUDIT_SEAL_CODE));

        // 6. 선우 백탑 7F 방벽 돌파 -> 10F 개방!
        let mut spire7 = create_city_script(117);
        spire7.on_load(&mut world);
        spire7.on_event(&mut world, EventType::Action, 70);
        assert_eq!(world.resource::<CityState>().max_spire_floor, 10);

        // 7. 선우 백탑 10F 최상층 -> 선우 세화 제3인장 + 3종 엔딩 검증!
        let mut spire10 = create_city_script(120);
        spire10.on_load(&mut world);
        assert!(spire10.on_talk(&mut world, 0, "거울").is_some());
        assert!(common::has_item(&mut world, city_items::THIRD_SEAL));

        spire10.on_event(&mut world, EventType::Action, 200);
        assert_eq!(
            world.resource::<CityState>().ending,
            Some(CityEnding::Awakening)
        );

        spire10.on_event(&mut world, EventType::Action, 201);
        assert_eq!(
            world.resource::<CityState>().ending,
            Some(CityEnding::AuditSeal)
        );

        spire10.on_event(&mut world, EventType::Action, 202);
        assert_eq!(
            world.resource::<CityState>().ending,
            Some(CityEnding::Severed)
        );
    }

    #[test]
    fn city_content_contains_zero_neuromancer_derived_terms() {
        let forbidden = [
            "뉴로맨서",
            "뉴로맨스",
            "윈터뮤트",
            "매트릭스",
            "사이버스페이스",
            "콘솔 카우보이",
            "카우보이",
            "케이스",
            "몰리",
            "아미티지",
            "코르토",
            "리비에라",
            "딕시",
            "플랫라인",
            "테시에",
            "애쉬풀",
            "스트레이라이트",
            "프리스핀들",
            "나이트 시티",
            "치바",
            "스프롤",
            "심스팀",
            "블랙 아이스",
            "튜링",
            "자이언",
            "메일쿰",
            "린다 리",
            "neuromancer",
            "wintermute",
            "cyberspace",
            "straylight",
            "freeside",
            "simstim",
        ];

        // 책/기록물 텍스트 + 아이템 레지스트리 전체 검사
        let mut reg = ItemRegistry::default();
        crate::resources::item_registry::populate_default_items(&mut reg);
        let mut texts: Vec<String> = Vec::new();
        for (id, info) in &reg.items {
            if *id >= 50 {
                texts.push(info.name.clone());
                texts.push(info.description.clone());
            }
        }
        let city = CityState::default();
        let flags = EventFlags::default();
        for book_id in [
            city_items::CITY_NOTEBOOK,
            city_items::YEONHWA_MEMO,
            city_items::KANG_IMPRINT,
            city_items::SUNWOO_CHRONICLE,
        ] {
            let book = BookReaderState::build_book(
                book_id,
                &crate::resources::MysteryState::default(),
                &city,
                &flags,
            );
            texts.push(book.title);
            for page in book.pages {
                texts.extend(page);
            }
        }

        for txt in &texts {
            let low = txt.to_lowercase();
            for bad in forbidden {
                assert!(
                    !low.contains(bad),
                    "Forbidden term '{bad}' found in city text: {txt}"
                );
            }
        }
    }

    #[test]
    fn save_data_roundtrip_preserves_city_campaign_and_preview() {
        use crate::core::game_state::ActiveCampaign;
        use crate::resources::save_data::SaveData;

        let mut save = SaveData::default();
        save.campaign = ActiveCampaign::MainCity;
        save.map_id = 117;
        save.location_name = "선우 백탑 7F — 자동 경비 통제층".to_string();
        save.city_state.credits = 350;
        save.city_state.max_spire_floor = 10;
        save.discovered_keywords = vec!["백야".to_string(), "몽상".to_string()];

        let json = serde_json::to_string(&save).expect("serialize save");
        let loaded: SaveData = serde_json::from_str(&json).expect("deserialize save");
        assert_eq!(loaded.campaign, ActiveCampaign::MainCity);
        assert_eq!(loaded.map_id, 117);
        assert_eq!(loaded.city_state.credits, 350);
        assert_eq!(loaded.city_state.max_spire_floor, 10);
        let preview = loaded.to_preview();
        assert_eq!(preview.location_name, "선우 백탑 7F — 자동 경비 통제층");
        assert_eq!(preview.credits, 350);
    }

    #[test]
    fn title_launch_requests_transition_cleanly_without_missing_resources() {
        use crate::components::{Direction, FocusCache, PlayerParameter};
        use crate::core::game_state::{ActiveCampaign, GameState, LaunchRequest, PendingLaunch};
        use crate::maps::{handle_map_triggers_exclusive, CurrentMapScript, LastTriggerTile};
        use crate::resources::save_data::SessionSaveCache;
        use crate::resources::{EquippedItem, MysteryState, TimeEvents};
        use crate::ui::console::UnifiedLog;
        use crate::ui::input::UiActionQueue;

        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<GameState>()
            .insert_resource(ActiveCampaign::default())
            .insert_resource(PendingLaunch::default())
            .insert_resource(CityState::default())
            .insert_resource(MysteryState::default())
            .insert_resource(SessionSaveCache::default())
            .insert_resource(ScreenColorMask::default())
            .insert_resource(EventFlags::default())
            .insert_resource(TimeEvents::default())
            .insert_resource(DialogueState::default())
            .insert_resource(BookReaderState::default())
            .insert_resource(EquippedItem::default())
            .insert_resource(MapData::default())
            .insert_resource(MapTransition::default())
            .insert_resource(FocusCache::default())
            .insert_resource(LastTriggerTile::default())
            .insert_resource(CurrentMapScript::default())
            .insert_resource(UiActionQueue::default())
            .insert_resource(ConsoleLog::new())
            .insert_resource(ActionLog::default())
            .insert_resource(UnifiedLog::default())
            .insert_resource(ContextDockState::default())
            .insert_resource(Assets::<Image>::default())
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(crate::ui::title::TitleScreenState::default())
            .add_systems(PreUpdate, handle_map_triggers_exclusive);

        let mut reg = ItemRegistry::default();
        crate::resources::item_registry::populate_default_items(&mut reg);
        app.insert_resource(reg);

        app.world_mut().spawn((
            Player {
                name: "서진".to_string(),
                movement_accumulator: Vec2::ZERO,
            },
            TilePosition { x: 5, y: 22 },
            Direction::Down,
            Inventory::default(),
            PlayerParameter {
                hp: 100,
                mp: 40,
                gold: 180,
            },
            Transform::default(),
        ));

        // 1. 타이틀 -> 게임 시작 (StartNewCity)
        app.world_mut().resource_mut::<PendingLaunch>().request =
            Some(LaunchRequest::StartNewCity);
        app.update();
        assert_eq!(*app.world().resource::<ActiveCampaign>(), ActiveCampaign::MainCity);
        assert_eq!(app.world().resource::<MapData>().map_id, 100);

        // 2. 빠른 저장 (QuickSave)
        app.world_mut().resource_mut::<PendingLaunch>().request = Some(LaunchRequest::QuickSave);
        app.update();
        assert!(app.world().resource::<SessionSaveCache>().latest.is_some());

        // 3. 데모 실행 (StartDemo)
        app.world_mut().resource_mut::<PendingLaunch>().request = Some(LaunchRequest::StartDemo);
        app.update();
        assert_eq!(
            *app.world().resource::<ActiveCampaign>(),
            ActiveCampaign::DemoResidualPressure
        );
        assert_eq!(app.world().resource::<MapData>().map_id, 1);

        // 4. 이어 하기 (ContinueSaved -> MainCity Map 100 복원)
        app.world_mut().resource_mut::<PendingLaunch>().request =
            Some(LaunchRequest::ContinueSaved);
        app.update();
        assert_eq!(*app.world().resource::<ActiveCampaign>(), ActiveCampaign::MainCity);
        assert_eq!(app.world().resource::<MapData>().map_id, 100);
    }

    #[test]
    fn every_city_portal_event_lands_on_a_walkable_tile() {
        let map_ids: [u32; 18] = [
            100, 101, 102, 103, 104, 105, 106, 109, 111, 112, 113, 114, 115, 116, 117, 118, 119,
            120,
        ];

        // 모든 맵의 MapData를 미리 캐시
        let mut maps_by_id = std::collections::HashMap::new();
        for map_id in map_ids {
            let mut w = setup_city_test_world();
            let mut s = create_city_script(map_id);
            s.on_load(&mut w);
            maps_by_id.insert(map_id, w.resource::<MapData>().clone());
        }

        let mut portal_errors = Vec::new();
        let mut checked_portals = 0usize;

        for map_id in map_ids {
            let mut world = setup_city_test_world();
            // 모든 열쇠·통행증·백탑 10F 권한을 부여해 모든 포탈이 실제로 발동하도록 구성
            world.resource_mut::<CityState>().unlock_spire_floor(10);
            for key_item in [
                city_items::HOSTEL_PASS,
                city_items::GOV_PASS,
                city_items::BOILER_KEY,
                city_items::KANG_IMPRINT,
                city_items::CIPHER_SHARD,
            ] {
                common::give_item(&mut world, key_item);
            }

            let mut script = create_city_script(map_id);
            script.on_load(&mut world);
            let events = world.resource::<MapData>().events.clone();

            for ev in events {
                world.resource_mut::<MapTransition>().target_map_id = None;
                world.resource_mut::<MapTransition>().target_position = None;
                script.on_event(&mut world, ev.event_type, ev.id);

                let (dest_id, dest_pos) = {
                    let tr = world.resource::<MapTransition>();
                    (tr.target_map_id, tr.target_position)
                };
                if let (Some(did), Some((dx, dy))) = (dest_id, dest_pos) {
                    checked_portals += 1;
                    let Some(dest_map) = maps_by_id.get(&did) else {
                        portal_errors.push(format!(
                            "map {map_id} ev ({:?},{}) -> unknown target map {did}",
                            ev.event_type, ev.id
                        ));
                        continue;
                    };
                    let tile = dest_map.get_tile(dx, dy);
                    if !tile.is_some_and(is_moveable_tile) {
                        portal_errors.push(format!(
                            "map {map_id} ev ({:?},{}) -> map {did} ({dx},{dy}) lands on unwalkable tile {:?}",
                            ev.event_type, ev.id, tile
                        ));
                    }
                }
            }
        }

        assert!(checked_portals >= 28, "expected to verify all city portals");
        assert!(
            portal_errors.is_empty(),
            "Portal destination errors:\n{}",
            portal_errors.join("\n")
        );
    }

    #[test]
    fn bfs_verifies_walk_in_reachability_across_256x256_seamless_city() {
        use std::collections::VecDeque;

        let mut world = setup_city_test_world();
        let mut script = create_city_script(100);
        script.on_load(&mut world);
        let md = world.resource::<MapData>();
        let start = md.spawn_pos.expect("Map 100 spawn");

        let mut visited = vec![vec![false; md.width as usize]; md.height as usize];
        let mut q = VecDeque::new();
        visited[start.1 as usize][start.0 as usize] = true;
        q.push_back(start);

        while let Some((x, y)) = q.pop_front() {
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx < 0 || ny < 0 || nx >= md.width as i32 || ny >= md.height as i32 {
                    continue;
                }
                let (ux, uy) = (nx as u32, ny as u32);
                if visited[uy as usize][ux as usize] {
                    continue;
                }
                let t = md.get_tile(ux, uy).unwrap_or(0);
                // 바닥 + 심리스 문(36..=43) + 개방 가능한 검문 게이트(251) 통과 가능
                if is_moveable_tile(t)
                    || is_door_tile(t)
                    || t == crate::core::tiles::CITY_GATE_CLOSE
                {
                    visited[uy as usize][ux as usize] = true;
                    q.push_back((ux, uy));
                }
            }
        }

        // 모든 4개 구역의 고유 랜드마크·공원·부두·건물 실내에 문을 열고 직접 걸어 들어갈 수 있는지 검증!
        let landmarks: &[(&str, (u32, u32))] = &[
            ("술집 '녹슨 닻' 유리 부스 실내", (54, 72)),
            ("하층 여관 104호 (연화의 방) 실내", (37, 71)),
            ("하 박사 불법 시술소 시술실 실내", (49, 85)),
            ("구 부두 중공업 공장 터빈 홀 실내", (17, 98)),
            ("구 부두 공장장 사무실 실내", (24, 95)),
            ("폐기 하수 펌프장 격자 앞", overworld::coords::SLUM_SEWER_RETURN),
            ("제1 하역 부두 끝단", (15, 122)),
            ("제2 중앙 화물 부두 끝단", (29, 123)),
            ("제3 세관 선착장 끝단", (46, 121)),
            ("제3 주거동 1F 로비 & 2F 계단 앞", overworld::coords::RES_STAIR_RETURN),
            ("제3 주거동 보일러실 해치 앞", overworld::coords::RES_BOILER_RETURN),
            ("백야 중앙 대공원 분수 광장", (86, 100)),
            ("백야 대공원 온실 카페 실내", (100, 91)),
            ("유리장터 아케이드 최 영감 상점 실내", (76, 46)),
            ("유리장터 환영 소극장 실내", (84, 46)),
            ("유리장터 네온 카페 실내", (76, 54)),
            ("그랜드 호스텔 1F 5F 승강기 앞", overworld::coords::HOSTEL_ELEVATOR_RETURN),
            ("중앙 정보보관소 1F 서버 홀 실내", overworld::coords::ARCHIVE_RETURN),
            ("네온 상가 연립 부티크 실내", (105, 34)),
            ("도시 감찰청 1F 민원 홀 & 계단 앞", overworld::coords::AUDIT_STAIR_RETURN),
            ("선우 백탑 1F 대강당 로비 승강기 앞", overworld::coords::SPIRE_ELEVATOR_RETURN),
            ("선우 백탑 1F 비상 계단 앞", overworld::coords::SPIRE_STAIR_RETURN),
            ("백야 의전 기념 광장", (44, 23)),
            ("행정 중앙 발전·제어소 실내", (16, 13)),
        ];

        let mut unreachable = Vec::new();
        for &(name, (lx, ly)) in landmarks {
            if !visited[ly as usize][lx as usize] {
                unreachable.push(format!("{name} at ({lx},{ly})"));
            }
        }
        assert!(
            unreachable.is_empty(),
            "Unreachable walk-in building interiors on 128x128 Map 100:\n{}",
            unreachable.join("\n")
        );

        // 전체 128×128 맵의 모든 문(36..=43)과 모든 이동 가능 바닥이 100% 개방·도달 가능한지 전수 검사!
        let mut map_defects = Vec::new();
        for y in 1..(md.height - 1) {
            for x in 1..(md.width - 1) {
                let t = md.get_tile(x, y).unwrap_or(0);
                if is_door_tile(t) {
                    let n = md.get_tile(x, y - 1).is_some_and(|nt| is_moveable_tile(nt) || is_door_tile(nt));
                    let s = md.get_tile(x, y + 1).is_some_and(|nt| is_moveable_tile(nt) || is_door_tile(nt));
                    let w = md.get_tile(x - 1, y).is_some_and(|nt| is_moveable_tile(nt) || is_door_tile(nt));
                    let e = md.get_tile(x + 1, y).is_some_and(|nt| is_moveable_tile(nt) || is_door_tile(nt));
                    if !((n && s) || (w && e)) {
                        map_defects.push(format!("blocked door on Map 100 at ({x},{y})"));
                    }
                    if !visited[y as usize][x as usize] {
                        map_defects.push(format!("unreachable door on Map 100 at ({x},{y})"));
                    }
                }
                if t != 0 && is_moveable_tile(t) && !visited[y as usize][x as usize] {
                    map_defects.push(format!("unreachable walkable tile on Map 100 at ({x},{y}) tile={t}"));
                }
            }
        }
        assert!(
            !visited[120][22] && !visited[120][38],
            "Harbor bay water must be safely fenced off from walkable piers"
        );
        assert!(
            map_defects.is_empty(),
            "Map-wide structural defects on 128x128 Map 100 ({}):\n{}",
            map_defects.len(),
            map_defects.join("\n")
        );

        // 모든 350+ 이벤트 타일이 BFS 도달 가능한 인접 바닥을 1개 이상 가지는지 검증 (화분/가구에 막힌 단말 0건!)
        let mut blocked_events = Vec::new();
        for ev in &md.events {
            let (ex, ey) = ev.pos;
            let directly_visited = visited[ey as usize][ex as usize];
            let adj_reachable = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                let nx = ex as i32 + dx;
                let ny = ey as i32 + dy;
                if nx < 0 || ny < 0 || nx >= md.width as i32 || ny >= md.height as i32 {
                    return false;
                }
                let (ux, uy) = (nx as u32, ny as u32);
                visited[uy as usize][ux as usize]
                    && md.get_tile(ux, uy).is_some_and(is_moveable_tile)
            });
            if !directly_visited && !adj_reachable {
                blocked_events.push(format!("{:?} at ({ex},{ey})", ev));
            }
        }
        assert!(
            blocked_events.is_empty(),
            "Blocked/unreachable interactive events on Map 100:\n{}",
            blocked_events.join("\n")
        );

        // 계단(14..=17) 바로 앞에 문(36..=43)이 맞붙어 있지 않은지 검증
        let mut stair_door_conflicts = Vec::new();
        for y in 0..md.height {
            for x in 0..md.width {
                let t = md.get_tile(x, y).unwrap_or(0);
                if (14..=17).contains(&t) {
                    for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx >= 0 && ny >= 0 && nx < md.width as i32 && ny < md.height as i32 {
                            let nt = md.get_tile(nx as u32, ny as u32).unwrap_or(0);
                            if is_door_tile(nt) {
                                stair_door_conflicts.push(format!(
                                    "stair({x},{y}) adjacent to door({nx},{ny})"
                                ));
                            }
                        }
                    }
                }
            }
        }
        assert!(
            stair_door_conflicts.is_empty(),
            "Stairs directly adjacent to doors:\n{}",
            stair_door_conflicts.join("\n")
        );
    }

    #[test]
    fn exhaustive_audit_of_all_city_maps_patrols_npcs_dialogue_and_props() {
        let all_ids: [u32; 18] = [
            100, 101, 102, 103, 104, 105, 106, 109, 111, 112, 113, 114, 115, 116, 117, 118, 119,
            120,
        ];

        let mut issues = Vec::new();

        for map_id in all_ids {
            let mut world = setup_city_test_world();
            let mut script = create_city_script(map_id);
            script.on_load(&mut world);
            let md = world.resource::<MapData>().clone();

            // 1. 중복 NPC 좌표, 문/계단 위 NPC, hello 대화 누락 검사
            let mut seen_npc_pos = std::collections::HashSet::new();
            let mut stationary_pos = std::collections::HashSet::new();
            for (idx, npc) in md.npcs.iter().enumerate() {
                if !seen_npc_pos.insert(npc.pos) {
                    issues.push(format!(
                        "map {map_id}: overlapping NPC '{}' at {:?}",
                        npc.name, npc.pos
                    ));
                }
                let t = md.get_tile(npc.pos.0, npc.pos.1).unwrap_or(0);
                if is_door_tile(t) || (14..=17).contains(&t) {
                    issues.push(format!(
                        "map {map_id}: NPC '{}' spawned on door/stair {:?} (tile={t})",
                        npc.name, npc.pos
                    ));
                }
                if npc.patrol_waypoints.is_empty() {
                    stationary_pos.insert(npc.pos);
                }
                // 모든 NPC가 "hello" 대화에 정상 응답하는지 확인
                let reply = script.on_talk(&mut world, idx as i32, "hello");
                if reply.as_deref().unwrap_or("").trim().is_empty() {
                    issues.push(format!(
                        "map {map_id}: NPC #{idx} '{}' has no 'hello' dialogue",
                        npc.name
                    ));
                }
            }

            // 2. 순찰 NPC 웨이포인트 직선 구간 전수 검사 (장애물·정지 NPC 충돌 금지!)
            for npc in &md.npcs {
                if npc.patrol_waypoints.len() < 2 {
                    continue;
                }
                let wps = &npc.patrol_waypoints;
                for i in 0..wps.len() {
                    let (mut x, mut y) = (wps[i].0 as i32, wps[i].1 as i32);
                    let (tx, ty) = (
                        wps[(i + 1) % wps.len()].0 as i32,
                        wps[(i + 1) % wps.len()].1 as i32,
                    );
                    let mut guard = 0;
                    while (x, y) != (tx, ty) && guard < 200 {
                        guard += 1;
                        if x != tx {
                            x += (tx - x).signum();
                        } else if y != ty {
                            y += (ty - y).signum();
                        }
                        let (ux, uy) = (x as u32, y as u32);
                        let t = md.get_tile(ux, uy).unwrap_or(0);
                        if !is_moveable_tile(t) {
                            issues.push(format!(
                                "map {map_id}: patrol NPC '{}' hits unwalkable tile {t} at ({ux},{uy}) between {:?}->{:?}",
                                npc.name,
                                wps[i],
                                wps[(i + 1) % wps.len()]
                            ));
                            break;
                        }
                        if stationary_pos.contains(&(ux, uy)) {
                            issues.push(format!(
                                "map {map_id}: patrol NPC '{}' collides with stationary NPC at ({ux},{uy})",
                                npc.name
                            ));
                            break;
                        }
                    }
                }
            }

            // 3. 거리 소품(가로등 249 / 키오스크 243)이 문(36..=43) 바로 앞을 막고 있지 않은지 검사
            for y in 0..md.height {
                for x in 0..md.width {
                    let t = md.get_tile(x, y).unwrap_or(0);
                    if matches!(t, 249 | 243) {
                        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                            let nx = x as i32 + dx;
                            let ny = y as i32 + dy;
                            if nx >= 0 && ny >= 0 && nx < md.width as i32 && ny < md.height as i32 {
                                let nt = md.get_tile(nx as u32, ny as u32).unwrap_or(0);
                                if is_door_tile(nt) {
                                    issues.push(format!(
                                        "map {map_id}: prop tile {t} at ({x},{y}) directly adjacent to door ({nx},{ny})"
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }

        assert!(
            issues.is_empty(),
            "Exhaustive city map audit defects ({}):\n{}",
            issues.len(),
            issues.join("\n")
        );
    }
}
