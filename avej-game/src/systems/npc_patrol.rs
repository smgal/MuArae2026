//! 움직이는 NPC(순찰 안드로이드·보행 시민) 이동 시스템
//! - 예방: 플레이어의 실제 4코너 충돌 박스가 점유 중인 모든 타일을 피해서 이동한다.
//! - 복구: 어떤 이유로 플레이어와 겹치게 되더라도 즉시 비겹침 인접 타일로 비켜나 교착을 해제한다.

use crate::components::{Npc, NpcPatrol, NpcTilePosition, Player, TilePosition};
use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
use crate::core::tiles::is_moveable_tile;
use crate::resources::MapData;
use crate::systems::collision::{player_occupied_tiles, tile_to_world};
use bevy::prelude::*;
use std::collections::HashSet;

const CARDINAL_DIRS: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

/// 필드 순찰 NPC 이동 시스템 (`GameState::Exploring`에서만 동작)
#[allow(clippy::type_complexity)]
pub fn npc_patrol_system(
    time: Res<Time>,
    map_data: Res<MapData>,
    player_query: Query<(&Transform, &TilePosition), (With<Player>, Without<Npc>)>,
    mut npc_query: Query<
        (
            Entity,
            &mut Transform,
            &mut TilePosition,
            &mut NpcTilePosition,
            &mut NpcPatrol,
        ),
        (With<Npc>, Without<Player>),
    >,
    stationary_npcs: Query<&TilePosition, (With<Npc>, Without<NpcPatrol>, Without<Player>)>,
) {
    let dt = time.delta_secs();
    let player_info = player_query.iter().next().map(|(tr, tp)| {
        let center = tr.translation.truncate();
        let box_tiles = player_occupied_tiles(center, map_data.height);
        (center, (tp.x, tp.y), box_tiles)
    });

    // 다른 NPC(순찰 NPC + 정지 NPC 모두 포함!)가 차지 중인 타일 집합
    let mut npc_occupied: HashSet<(u32, u32)> = npc_query
        .iter()
        .map(|(_, _, tp, _, _)| (tp.x, tp.y))
        .collect();
    for tp in stationary_npcs.iter() {
        npc_occupied.insert((tp.x, tp.y));
    }

    // 플레이어 4코너 박스 전체가 차지 중인 타일 집합 (예방 핵심!)
    let player_blocked: HashSet<(u32, u32)> = player_info
        .as_ref()
        .map(|(_, pt, box_tiles)| {
            let mut s = box_tiles.clone();
            s.insert(*pt);
            s
        })
        .unwrap_or_default();

    for (_entity, mut transform, mut tile_pos, mut npc_tile, mut patrol) in npc_query.iter_mut() {
        let cur = (tile_pos.x, tile_pos.y);

        // === [복구 계층] 어떤 이유로든 플레이어 충돌 박스와 겹친 경우 즉시 비켜서기 ===
        if player_blocked.contains(&cur) {
            if let Some((player_center, _, _)) = player_info.as_ref() {
                let mut best: Option<((u32, u32), f32)> = None;
                for (dx, dy) in CARDINAL_DIRS {
                    let nx = cur.0 as i32 + dx;
                    let ny = cur.1 as i32 + dy;
                    if nx < 0 || ny < 0 {
                        continue;
                    }
                    let cand = (nx as u32, ny as u32);
                    if !map_data.get_tile(cand.0, cand.1).is_some_and(is_moveable_tile) {
                        continue;
                    }
                    if npc_occupied.contains(&cand) || player_blocked.contains(&cand) {
                        continue;
                    }
                    let d2 = tile_to_world(cand.0, cand.1, map_data.height)
                        .distance_squared(*player_center);
                    if best.is_none_or(|(_, best_d2)| d2 > best_d2) {
                        best = Some((cand, d2));
                    }
                }
                if let Some(((nx, ny), _)) = best {
                    npc_occupied.remove(&cur);
                    npc_occupied.insert((nx, ny));
                    tile_pos.x = nx;
                    tile_pos.y = ny;
                    npc_tile.x = nx;
                    npc_tile.y = ny;
                    transform.translation.x = nx as f32 * TILE_WIDTH + TILE_WIDTH / 2.0;
                    transform.translation.y =
                        (map_data.height - ny - 1) as f32 * TILE_HEIGHT + TILE_HEIGHT / 2.0;
                    patrol.elapsed = 0.0;
                    continue;
                }
            }
        }

        // 전자교란(EMP) 정지 상태 카운트다운
        if patrol.stunned_secs > 0.0 {
            patrol.stunned_secs = (patrol.stunned_secs - dt).max(0.0);
            continue;
        }

        if patrol.waypoints.len() < 2 {
            continue;
        }

        // 플레이어가 바로 인접해 있으면 잠시 멈춰 대화/관찰하기 편하게 배려
        // (단, 겹침 상태는 위에서 이미 즉시 해소되므로 절대 교착하지 않는다.)
        if let Some((_, (px, py), _)) = player_info.as_ref() {
            let dist = (*px as i32 - cur.0 as i32).abs() + (*py as i32 - cur.1 as i32).abs();
            if dist <= 1 {
                continue;
            }
        }

        patrol.elapsed += dt;
        if patrol.elapsed < patrol.step_interval {
            continue;
        }
        patrol.elapsed = 0.0;

        let target = patrol.waypoints[patrol.current_target % patrol.waypoints.len()];
        if cur == target {
            patrol.current_target = (patrol.current_target + 1) % patrol.waypoints.len();
            continue;
        }

        let dx = (target.0 as i32 - cur.0 as i32).signum();
        let dy = (target.1 as i32 - cur.1 as i32).signum();

        // X축 또는 Y축 우선 이동 후보 계산
        let mut candidates = Vec::with_capacity(2);
        if dx != 0 {
            candidates.push(((cur.0 as i32 + dx) as u32, cur.1));
        }
        if dy != 0 {
            candidates.push((cur.0, (cur.1 as i32 + dy) as u32));
        }

        let mut moved = false;
        for (nx, ny) in candidates {
            let valid = map_data.get_tile(nx, ny).is_some_and(is_moveable_tile);
            // 다른 NPC 타일뿐 아니라 플레이어의 4코너 충돌 박스 전체를 엄격히 회피!
            if valid && !npc_occupied.contains(&(nx, ny)) && !player_blocked.contains(&(nx, ny)) {
                npc_occupied.remove(&cur);
                npc_occupied.insert((nx, ny));

                tile_pos.x = nx;
                tile_pos.y = ny;
                npc_tile.x = nx;
                npc_tile.y = ny;
                transform.translation.x = nx as f32 * TILE_WIDTH + TILE_WIDTH / 2.0;
                transform.translation.y =
                    (map_data.height - ny - 1) as f32 * TILE_HEIGHT + TILE_HEIGHT / 2.0;
                moved = true;
                break;
            }
        }

        if !moved {
            // 막혔으면 다음 웨이포인트로 전환해 교착 방지
            patrol.current_target = (patrol.current_target + 1) % patrol.waypoints.len();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::systems::collision::check_moveable_rect_with_npc_escape;

    #[test]
    fn patrol_npc_never_steps_into_player_four_corner_footprint() {
        let map = MapData::new(100, 10, 10);
        let mut app = App::new();
        app.insert_resource(map);
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs(2));
        app.insert_resource(time);
        app.add_systems(Update, npc_patrol_system);

        // 플레이어 중심은 (5, 3)이지만 아래쪽 경계에 걸려 (5, 4)에도 하단 코너가 닿아 있는 상황!
        let mut p_world = tile_to_world(5, 3, 10);
        p_world.y -= 10.0; // 하단 코너가 타일 (5, 4)에 걸침
        let occupied = player_occupied_tiles(p_world, 10);
        assert!(occupied.contains(&(5, 3)) && occupied.contains(&(5, 4)));

        app.world_mut().spawn((
            Player {
                name: "서진".to_string(),
                movement_accumulator: Vec2::ZERO,
            },
            TilePosition { x: 5, y: 3 },
            Transform::from_xyz(p_world.x, p_world.y, 1.0),
        ));

        // NPC가 (5, 5)에서 북쪽 (5, 4)으로 진입하려 시도
        let npc_world = tile_to_world(5, 5, 10);
        let npc_ent = app
            .world_mut()
            .spawn((
                Npc {
                    name: "순찰기".to_string(),
                    char_type: 13,
                },
                TilePosition { x: 5, y: 5 },
                NpcTilePosition { x: 5, y: 5 },
                Transform::from_xyz(npc_world.x, npc_world.y, 0.5),
                NpcPatrol {
                    waypoints: vec![(5, 5), (5, 2)],
                    current_target: 1,
                    step_interval: 0.5,
                    elapsed: 0.5,
                    stunned_secs: 0.0,
                    is_android: true,
                },
            ))
            .id();

        app.update();

        let pos = app.world().get::<TilePosition>(npc_ent).unwrap();
        assert_ne!(
            (pos.x, pos.y),
            (5, 4),
            "순찰 NPC는 플레이어 4코너가 걸친 (5,4) 타일로 절대 진입하면 안 됨"
        );
    }

    #[test]
    fn overlapped_player_and_npc_both_recover_cleanly() {
        let map = MapData::new(100, 10, 10);

        // 1) 플레이어 측 자동 탈출 검증: 플레이어가 (5, 4) NPC와 겹쳐 있어도 멀어지는 방향(위쪽)으로 즉시 탈출 가능!
        let mut npc_set = HashSet::new();
        npc_set.insert((5, 4));
        let mut stuck_pos = tile_to_world(5, 3, 10);
        stuck_pos.y -= 10.0; // (5, 4)와 겹친 상태
        let escape_up = Vec2::new(stuck_pos.x, stuck_pos.y + 2.0);
        let push_deeper = Vec2::new(stuck_pos.x, stuck_pos.y - 2.0);

        assert!(
            check_moveable_rect_with_npc_escape(stuck_pos, escape_up, &map, &npc_set),
            "이미 겹친 상태에서는 멀어지는 방향 이동이 허용되어 탈출 가능해야 함"
        );
        assert!(
            !check_moveable_rect_with_npc_escape(stuck_pos, push_deeper, &map, &npc_set),
            "겹친 상태에서 NPC 중심 쪽으로 더 파고드는 이동은 여전히 차단"
        );

        // 2) NPC 측 자동 비켜서기 검증: 어떤 이유로든 겹쳐 있으면 NPC도 즉시 비겹침 타일로 이동!
        let mut app = App::new();
        app.insert_resource(map);
        app.insert_resource(Time::<()>::default());
        app.add_systems(Update, npc_patrol_system);

        app.world_mut().spawn((
            Player {
                name: "서진".to_string(),
                movement_accumulator: Vec2::ZERO,
            },
            TilePosition { x: 5, y: 3 },
            Transform::from_xyz(stuck_pos.x, stuck_pos.y, 1.0),
        ));

        let npc_world = tile_to_world(5, 4, 10);
        let npc_ent = app
            .world_mut()
            .spawn((
                Npc {
                    name: "순찰기".to_string(),
                    char_type: 13,
                },
                TilePosition { x: 5, y: 4 },
                NpcTilePosition { x: 5, y: 4 },
                Transform::from_xyz(npc_world.x, npc_world.y, 0.5),
                NpcPatrol {
                    waypoints: vec![(5, 4), (5, 7)],
                    current_target: 1,
                    step_interval: 0.85,
                    elapsed: 0.0,
                    stunned_secs: 0.0,
                    is_android: true,
                },
            ))
            .id();

        app.update();

        let pos = app.world().get::<TilePosition>(npc_ent).unwrap();
        let p_tiles = player_occupied_tiles(stuck_pos, 10);
        assert!(
            !p_tiles.contains(&(pos.x, pos.y)),
            "플레이어와 겹친 순찰 NPC는 즉시 비겹침 타일로 비켜서야 함 (현재: {:?})",
            (pos.x, pos.y)
        );
    }
}
