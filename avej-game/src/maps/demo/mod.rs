//! 『잔압 04: 숨의 감속』 SF 추리 데모 모듈 (2막 하이브리드 확장판 — 4개 연동 맵)
//! 테드 창 「숨 (Exhalation)」 + 「소프트웨어 객체의 생애 주기」 모티브

pub mod common;
pub mod map1_corridor;
pub mod map2_filling;
pub mod map3_core;
pub mod map4_quarters;

use crate::maps::MapScript;

/// 맵 ID에 해당하는 데모 스크립트 생성 (1: 중앙회랑/해부실, 2: 충전소/초소, 3: 지하코어, 4: 거주숙소동)
pub fn create_demo_script(map_id: u32) -> Box<dyn MapScript> {
    match map_id {
        1 => Box::new(map1_corridor::DemoMap1Corridor),
        2 => Box::new(map2_filling::DemoMap2Filling),
        3 => Box::new(map3_core::DemoMap3Core),
        4 => Box::new(map4_quarters::DemoMap4Quarters),
        _ => Box::new(map1_corridor::DemoMap1Corridor),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{Inventory, Item, Player, TilePosition};
    use crate::core::tiles::{is_door_tile, is_moveable_tile};
    use crate::resources::item_registry::demo_items;
    use crate::resources::{
        BookReaderState, DemoEnding, DialogueState, EventFlags, EventType, ItemRegistry, MapData,
        MapTransition, MysteryState, ScreenColorMask, StoryPhase,
    };
    use crate::ui::console::{ActionLog, ConsoleLog};
    use crate::ui::context_dock::ContextDockState;
    use bevy::prelude::*;
    use std::collections::{HashSet, VecDeque};

    fn setup_demo_test_world() -> World {
        let mut world = World::new();
        world.insert_resource(MapData::default());
        world.insert_resource(EventFlags::default());
        world.insert_resource(MysteryState::default());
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
        inv.add_item(Item::new(demo_items::CASE_DOSSIER, 0, 0));
        inv.add_item(Item::new(demo_items::BAROMETER, 0, 0));
        inv.add_item(Item::new(demo_items::PRISM_MIRROR, 0, 0));
        world.spawn((
            Player {
                name: "카일".to_string(),
                movement_accumulator: Vec2::ZERO,
            },
            TilePosition { x: 11, y: 7 },
            inv,
        ));

        world
    }

    #[test]
    fn all_four_demo_maps_have_uniform_rows_valid_events_and_bfs_reachability() {
        let raw_maps: [(u32, &[&str]); 4] = [
            (1, map1_corridor::MAP_DATA),
            (2, map2_filling::MAP_DATA),
            (3, map3_core::MAP_DATA),
            (4, map4_quarters::MAP_DATA),
        ];

        for (map_id, rows) in raw_maps {
            let expected_w = rows[0].chars().count();
            for (y, row) in rows.iter().enumerate() {
                assert_eq!(
                    row.chars().count(),
                    expected_w,
                    "map {map_id} row {y} has mismatched width"
                );
            }

            // 프롤로그 & 본편 수사 양쪽 위상 모두 검증
            for phase in [StoryPhase::Prologue, StoryPhase::Investigation] {
                let mut world = setup_demo_test_world();
                if phase == StoryPhase::Investigation {
                    world
                        .resource_mut::<MysteryState>()
                        .transition_to_investigation();
                }
                let mut script = create_demo_script(map_id);
                script.on_load(&mut world);
                let md = world.resource::<MapData>();

                assert!(!md.location_name.is_empty());

                let (sx, sy) = md.spawn_pos.expect("demo map must specify spawn_pos");
                let spawn_tile = md.get_tile(sx, sy).expect("spawn_pos out of bounds");
                assert!(
                    is_moveable_tile(spawn_tile),
                    "map {map_id} ({phase:?}) spawn ({sx}, {sy}) on unwalkable tile {spawn_tile}"
                );

                // BFS 도달 가능성 검사 (문/잠금문은 개방 가능하므로 통과 가능으로 간주, 서쪽 봉쇄 에어락 제외)
                let mut visited: HashSet<(u32, u32)> = HashSet::new();
                let mut queue: VecDeque<(u32, u32)> = VecDeque::new();
                visited.insert((sx, sy));
                queue.push_back((sx, sy));

                while let Some((x, y)) = queue.pop_front() {
                    for (dx, dy) in [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)] {
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx < 0 || ny < 0 || nx >= md.width as i32 || ny >= md.height as i32 {
                            continue;
                        }
                        let (ux, uy) = (nx as u32, ny as u32);
                        if visited.contains(&(ux, uy)) {
                            continue;
                        }
                        let tid = md.get_tile(ux, uy).unwrap_or(18);
                        let passable = is_moveable_tile(tid)
                            || (is_door_tile(tid) && !(map_id == 1 && ux == 0 && uy == 7));
                        if passable {
                            visited.insert((ux, uy));
                            queue.push_back((ux, uy));
                        }
                    }
                }

                let is_reachable = |tx: u32, ty: u32| -> bool {
                    if visited.contains(&(tx, ty)) {
                        return true;
                    }
                    [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)]
                        .into_iter()
                        .any(|(dx, dy)| {
                            let nx = tx as i32 + dx;
                            let ny = ty as i32 + dy;
                            nx >= 0 && ny >= 0 && visited.contains(&(nx as u32, ny as u32))
                        })
                };

                for npc in &md.npcs {
                    let t = md
                        .get_tile(npc.pos.0, npc.pos.1)
                        .expect("NPC out of map bounds");
                    assert!(
                        is_moveable_tile(t),
                        "map {map_id} ({phase:?}) NPC '{}' at {:?} on unwalkable tile {t}",
                        npc.name,
                        npc.pos
                    );
                    assert!(
                        is_reachable(npc.pos.0, npc.pos.1),
                        "map {map_id} ({phase:?}) NPC '{}' at {:?} unreachable",
                        npc.name,
                        npc.pos
                    );
                }

                for ev in &md.events {
                    let t = md
                        .get_tile(ev.pos.0, ev.pos.1)
                        .expect("event out of bounds");
                    assert!(
                        t != 0 && t != 18,
                        "map {map_id} ({phase:?}) event {:?} on blank/wall tile {t}",
                        ev
                    );
                    assert!(
                        is_reachable(ev.pos.0, ev.pos.1),
                        "map {map_id} ({phase:?}) event {:?} unreachable",
                        ev
                    );
                }
            }
        }
    }

    #[test]
    fn full_prologue_quarters_and_three_endings_playthrough() {
        let mut world = setup_demo_test_world();

        // === ACT 0: 프롤로그 (03:25 — 살아 있는 베른과 엘렌 면담) ===
        assert_eq!(world.resource::<MysteryState>().phase, StoryPhase::Prologue);
        let mut m1 = create_demo_script(1);
        m1.on_load(&mut world);
        assert_eq!(world.resource::<MapData>().npcs.len(), 2); // 엘렌 + 살아 있는 베른!

        // 베른 대화 & 기압계 측정(ΔP 68 bar) + 엘렌 대화
        assert!(m1.on_talk(&mut world, 1, "hello").is_some());
        assert!(m1.on_use_item(&mut world, demo_items::BAROMETER, None, Some(1)));
        assert!(m1.on_talk(&mut world, 0, "hello").is_some());
        assert!(common::is_prologue_ready_for_incident(&world));

        // 중앙 회랑 복귀 -> 03:40 밀실 사건 자동 발생!
        m1.on_event(&mut world, EventType::On, 25);
        assert_eq!(
            world.resource::<MysteryState>().phase,
            StoryPhase::Investigation
        );
        assert_eq!(world.resource::<MysteryState>().formatted_clock(), "03:40");
        world.resource_mut::<MapTransition>().target_map_id = None;

        // === ACT 1: Map 1 본편 수사 (살아 있는 베른 사라짐 -> 정지 동체 †) ===
        m1.on_load(&mut world);
        assert_eq!(world.resource::<MapData>().npcs.len(), 1); // 엘렌만 생존

        assert!(m1.on_use_item(&mut world, demo_items::BAROMETER, Some((3, 1)), None));
        assert!(world.resource::<MysteryState>().truths.reverse_pressure);

        // 해부 일지 + 프리즘 거울로 반사경 조사 -> 베른의 숙소 열쇠 획득!
        m1.on_event(&mut world, EventType::Search, 11);
        assert!(common::has_item(&mut world, demo_items::VERRN_JOURNAL));
        assert!(m1.on_use_item(&mut world, demo_items::PRISM_MIRROR, Some((5, 1)), None));
        assert!(common::has_item(&mut world, demo_items::VERRN_ROOM_KEY));

        // === ACT 1.5: Map 4 거주 숙소동 (개인실 4곳 조사!) ===
        let mut m4 = create_demo_script(4);
        m4.on_load(&mut world);

        // 4A 베른 개인실 열쇠 해제 -> 봉인 편지 + 기억 버퍼 거울
        assert!(m4.on_use_item(&mut world, demo_items::VERRN_ROOM_KEY, Some((5, 5)), None));
        m4.on_event(&mut world, EventType::Search, 11);
        assert!(common::has_item(
            &mut world,
            demo_items::VERRN_SEALED_LETTER
        ));
        assert!(m4.on_use_item(&mut world, demo_items::PRISM_MIRROR, Some((3, 1)), None));
        assert!(common::get_flag(
            &world,
            common::demo_flags::VERRN_BUFFER_MIRROR_SEEN
        ));

        // 4B 엘렌 개인실 -> 엘렌의 메모 수첩
        m4.on_event(&mut world, EventType::Search, 20);
        assert!(common::has_item(&mut world, demo_items::ELLEN_DIARY));

        // 4C 마라 개인실 -> 황동 플랜지 조각
        m4.on_event(&mut world, EventType::Search, 30);
        assert!(common::has_item(&mut world, demo_items::BRASS_FLANGE_SCRAP));

        // 4D 도란의 텅 빈 대기실 단말 확인
        m4.on_event(&mut world, EventType::Action, 40);
        assert!(common::get_flag(
            &world,
            common::demo_flags::DORAN_ROOM_CHECKED
        ));

        // Map 1 복귀: 엘렌 2단계 심문 (엘렌 메모 수첩 제시 -> 키카드 + 심층 자백!)
        m1.on_load(&mut world);
        let ellen_deep = m1
            .on_present_item(&mut world, 0, demo_items::ELLEN_DIARY)
            .expect("Ellen deep confession");
        assert!(ellen_deep.contains("기억 버퍼"));
        assert!(common::has_item(&mut world, demo_items::ARCHIVE_KEYCARD));
        m1.on_event(&mut world, EventType::Search, 30);
        assert!(common::has_item(&mut world, demo_items::AUTH_MEMO_04K));

        // === ACT 2: Map 2 충전소 · 정비실 · 감시 초소 ===
        let mut m2 = create_demo_script(2);
        m2.on_load(&mut world);
        m2.on_event(&mut world, EventType::Search, 12);
        m2.on_event(&mut world, EventType::Search, 34);
        assert!(common::has_item(&mut world, demo_items::FILLING_LEDGER));
        assert!(common::has_item(&mut world, demo_items::TUNING_ROD));

        // 마라에게 황동 플랜지 조각 제시 -> Truth #2 + 밸브 렌치, 이어 봉인 편지 제시 -> 심층 자백!
        assert!(m2
            .on_present_item(&mut world, 0, demo_items::BRASS_FLANGE_SCRAP)
            .is_some());
        assert!(world.resource::<MysteryState>().truths.ledger_contradiction);
        assert!(common::has_item(&mut world, demo_items::VALVE_WRENCH));
        assert!(m2
            .on_present_item(&mut world, 0, demo_items::VERRN_SEALED_LETTER)
            .is_some());

        // 도란 기압계 측정 -> Truth #3 (ΔP = 0.0 bar!)
        assert!(m2.on_use_item(&mut world, demo_items::BAROMETER, None, Some(1)));
        assert!(world.resource::<MysteryState>().truths.doran_zero_dp);

        // 밸브 B 감압 + 지하 해치 개방
        m2.on_event(&mut world, EventType::Action, 31);
        m2.on_event(&mut world, EventType::Action, 40);
        assert!(common::get_flag(&world, common::demo_flags::HATCH_UNLOCKED));

        // === ACT 3: Map 3 지하 코어 · 반전 · 3종 엔딩 ===
        let mut m3 = create_demo_script(3);
        m3.on_load(&mut world);
        m3.on_event(&mut world, EventType::Action, 21);
        assert!(world.resource::<MysteryState>().truths.simulation_proof);
        assert!(m3.on_use_item(&mut world, demo_items::PRISM_MIRROR, Some((2, 12)), None));
        assert_eq!(world.resource::<MysteryState>().truths.count(), 5);

        assert!(m3.on_talk(&mut world, 0, "hello").is_some());
        assert!(common::has_item(&mut world, demo_items::SNAPSHOT_CORE));

        m3.on_event(&mut world, EventType::Action, 30);
        assert_eq!(
            world.resource::<MysteryState>().ending,
            Some(DemoEnding::Migration)
        );
        m3.on_event(&mut world, EventType::Action, 31);
        assert_eq!(
            world.resource::<MysteryState>().ending,
            Some(DemoEnding::Equilibrium)
        );
        m3.on_event(&mut world, EventType::Action, 32);
        assert_eq!(
            world.resource::<MysteryState>().ending,
            Some(DemoEnding::Loop)
        );
    }
}
