use crate::components::focus::tile_display_name;
use crate::components::{
    Direction, FocusCache, FocusTarget, FocusType, InputDirection, Npc, NpcId, NpcLineOfSight,
    Player, TilePosition,
};
use crate::core::tiles::{is_door_tile, is_lookable_tile, is_sf_object_tile};
use crate::resources::{EventType, MapData};
use crate::systems::visibility::is_tile_visible_from;
use bevy::prelude::*;

struct FocusCandidate {
    x: u32,
    y: u32,
    focus_type: FocusType,
    event_id: Option<i32>,
    npc_id: Option<u32>,
    name: String,
    dist_sq: i32,
}

fn resolved_tile_name(map_data: &MapData, x: u32, y: u32, tile_id: u32) -> String {
    map_data
        .label_for_tile(x, y)
        .map(|s| s.to_string())
        .unwrap_or_else(|| tile_display_name(tile_id).to_string())
}

/// 포커스 감지 시스템
/// 1) 수동 모드([Q] 보기 / [S] 찾기 / [W] 대화)가 활성화된 경우 시야 내 주변 후보를 탐색·순환
/// 2) 플레이어가 새 타일로 이동하면 수동 모드를 해제하고 방향 기반 자동 포커스로 복귀
pub fn focus_detection_system(
    player_query: Query<(&TilePosition, &InputDirection, &Direction), With<Player>>,
    npc_query: Query<(&TilePosition, &NpcId, &Npc, &NpcLineOfSight), With<Npc>>,
    map_data: Res<MapData>,
    mut commands: Commands,
    focus_query: Query<Entity, With<FocusTarget>>,
    mut cache: ResMut<FocusCache>,
) {
    // 기존 포커스 타겟 엔티티 정리 (매 프레임 최신 상태로 스폰)
    for entity in focus_query.iter() {
        commands.entity(entity).despawn();
    }

    let Ok((player_tile, input_dir, movement_dir)) = player_query.single() else {
        return;
    };

    // 플레이어가 다른 타일로 이동하면 수동 모드 해제
    if cache.last_player_tile != Some((player_tile.x, player_tile.y)) {
        if cache.last_player_tile.is_some() && cache.manual_mode.is_some() {
            cache.manual_mode = None;
            cache.cycle_offset = 0;
            cache.candidate_count = 0;
        }
        cache.last_player_tile = Some((player_tile.x, player_tile.y));
    }

    // 1. 수동 포커스 모드 ([Q] Look / [S] Search / [W] Talk)
    if let Some(mode) = cache.manual_mode {
        let candidates = collect_candidates(mode, player_tile, &npc_query, &map_data);
        cache.candidate_count = candidates.len();

        if candidates.is_empty() {
            cache.last_target = None;
            cache.focus_type = FocusType::None;
            cache.event_id = None;
            cache.npc_id = None;
            cache.target_name.clear();
            return;
        }

        let idx = cache.cycle_offset % candidates.len();
        cache.cycle_offset = idx;
        let chosen = &candidates[idx];

        cache.last_target = Some((chosen.x, chosen.y));
        cache.focus_type = chosen.focus_type;
        cache.event_id = chosen.event_id;
        cache.npc_id = chosen.npc_id;
        cache.target_name = chosen.name.clone();

        commands.spawn(FocusTarget {
            tile_x: chosen.x,
            tile_y: chosen.y,
            focus_type: chosen.focus_type,
            label: chosen.name.clone(),
        });
        return;
    }

    // 2. 자동 방향 포커스 (InputDirection 우선 -> Direction 폴백)
    let dx = input_dir.0.x as i32;
    let dy = -input_dir.0.y as i32;
    let target_x = (player_tile.x as i32 + dx).max(0) as u32;
    let target_y = (player_tile.y as i32 + dy).max(0) as u32;

    let mut chosen = None;
    if target_x < map_data.width && target_y < map_data.height {
        chosen = check_focus_at_tile(target_x, target_y, &npc_query, &map_data);
    }

    if chosen.is_none() {
        let (dx2, dy2) = movement_dir.to_delta();
        let target_x2 = (player_tile.x as i32 + dx2).max(0) as u32;
        let target_y2 = (player_tile.y as i32 + dy2).max(0) as u32;
        if target_x2 < map_data.width && target_y2 < map_data.height {
            chosen = check_focus_at_tile(target_x2, target_y2, &npc_query, &map_data);
        }
    }

    cache.candidate_count = 0;

    if let Some(c) = chosen {
        cache.last_target = Some((c.x, c.y));
        cache.focus_type = c.focus_type;
        cache.event_id = c.event_id;
        cache.npc_id = c.npc_id;
        cache.target_name = c.name.clone();

        commands.spawn(FocusTarget {
            tile_x: c.x,
            tile_y: c.y,
            focus_type: c.focus_type,
            label: c.name,
        });
    } else {
        cache.last_target = None;
        cache.focus_type = FocusType::None;
        cache.event_id = None;
        cache.npc_id = None;
        cache.target_name.clear();
    }
}

fn collect_candidates(
    mode: FocusType,
    player_tile: &TilePosition,
    npc_query: &Query<(&TilePosition, &NpcId, &Npc, &NpcLineOfSight), With<Npc>>,
    map_data: &MapData,
) -> Vec<FocusCandidate> {
    let px = player_tile.x as i32;
    let py = player_tile.y as i32;
    let p_pos = (player_tile.x, player_tile.y);
    let mut out = Vec::new();

    match mode {
        FocusType::Talk => {
            // 시야(3-ray LOS > 0) 내 반경 4타일 NPC 수집
            for (pos, npc_id, npc, los) in npc_query.iter() {
                let dx = pos.x as i32 - px;
                let dy = pos.y as i32 - py;
                let dist_sq = dx * dx + dy * dy;
                if dist_sq <= 16 && los.rays_reached > 0 {
                    let name = if npc.name.is_empty() {
                        "이름을 모르는 사람".to_string()
                    } else {
                        npc.name.clone()
                    };
                    out.push(FocusCandidate {
                        x: pos.x,
                        y: pos.y,
                        focus_type: FocusType::Talk,
                        event_id: None,
                        npc_id: Some(npc_id.0),
                        name,
                        dist_sq,
                    });
                }
            }
        }
        FocusType::Look => {
            // 시야 내 반경 3타일 이내 Read 이벤트 또는 관찰 가능한 오브젝트
            let radius = 3i32;
            for oy in -radius..=radius {
                for ox in -radius..=radius {
                    if ox == 0 && oy == 0 {
                        continue;
                    }
                    let tx = px + ox;
                    let ty = py + oy;
                    if tx < 0 || ty < 0 {
                        continue;
                    }
                    let (ux, uy) = (tx as u32, ty as u32);
                    if ux >= map_data.width || uy >= map_data.height {
                        continue;
                    }
                    // 시야 가림 체크 (벽 너머 오브젝트는 포커스되지 않음)
                    if !is_tile_visible_from(map_data, p_pos, (ux, uy)) {
                        continue;
                    }

                    let read_eid = map_data
                        .events
                        .iter()
                        .find(|e| e.pos == (ux, uy) && matches!(e.event_type, EventType::Read))
                        .map(|e| e.id);
                    let tile_id = map_data.get_tile(ux, uy).unwrap_or(0);
                    let has_label = map_data.label_for_tile(ux, uy).is_some();

                    if read_eid.is_some() || is_lookable_tile(tile_id) || has_label {
                        out.push(FocusCandidate {
                            x: ux,
                            y: uy,
                            focus_type: FocusType::Look,
                            event_id: read_eid,
                            npc_id: None,
                            name: resolved_tile_name(map_data, ux, uy, tile_id),
                            dist_sq: ox * ox + oy * oy,
                        });
                    }
                }
            }
        }
        FocusType::Search => {
            // 시야 내 반경 2타일 이내 Search/Action 이벤트 또는 조사 가능한 오브젝트
            let radius = 2i32;
            for oy in -radius..=radius {
                for ox in -radius..=radius {
                    if ox == 0 && oy == 0 {
                        continue;
                    }
                    let tx = px + ox;
                    let ty = py + oy;
                    if tx < 0 || ty < 0 {
                        continue;
                    }
                    let (ux, uy) = (tx as u32, ty as u32);
                    if ux >= map_data.width || uy >= map_data.height {
                        continue;
                    }
                    if !is_tile_visible_from(map_data, p_pos, (ux, uy)) {
                        continue;
                    }

                    let search_eid = map_data
                        .events
                        .iter()
                        .find(|e| {
                            e.pos == (ux, uy)
                                && matches!(e.event_type, EventType::Search | EventType::Action)
                        })
                        .map(|e| (e.event_type, e.id));
                    let tile_id = map_data.get_tile(ux, uy).unwrap_or(0);
                    let is_searchable_obj =
                        (54..=74).contains(&tile_id) || is_sf_object_tile(tile_id);

                    if let Some((etype, eid)) = search_eid {
                        let ftype = if etype == EventType::Action {
                            FocusType::Action
                        } else {
                            FocusType::Search
                        };
                        out.push(FocusCandidate {
                            x: ux,
                            y: uy,
                            focus_type: ftype,
                            event_id: Some(eid),
                            npc_id: None,
                            name: resolved_tile_name(map_data, ux, uy, tile_id),
                            dist_sq: ox * ox + oy * oy,
                        });
                    } else if ox.abs() <= 1 && oy.abs() <= 1 && is_searchable_obj {
                        out.push(FocusCandidate {
                            x: ux,
                            y: uy,
                            focus_type: FocusType::Search,
                            event_id: None,
                            npc_id: None,
                            name: resolved_tile_name(map_data, ux, uy, tile_id),
                            dist_sq: ox * ox + oy * oy,
                        });
                    }
                }
            }
        }
        _ => {}
    }

    // 거리순(가까운 순), 동일 거리면 좌상단 순 정렬
    out.sort_by_key(|c| (c.dist_sq, c.y, c.x));
    out
}

fn check_focus_at_tile(
    tile_x: u32,
    tile_y: u32,
    npc_query: &Query<(&TilePosition, &NpcId, &Npc, &NpcLineOfSight), With<Npc>>,
    map_data: &MapData,
) -> Option<FocusCandidate> {
    // 1. NPC (Talk)
    for (npc_tile, npc_id, npc, _) in npc_query.iter() {
        if npc_tile.x == tile_x && npc_tile.y == tile_y {
            let name = if npc.name.is_empty() {
                "이름을 모르는 사람".to_string()
            } else {
                npc.name.clone()
            };
            return Some(FocusCandidate {
                x: tile_x,
                y: tile_y,
                focus_type: FocusType::Talk,
                event_id: None,
                npc_id: Some(npc_id.0),
                name,
                dist_sq: 1,
            });
        }
    }

    let tile_id = map_data.get_tile(tile_x, tile_y).unwrap_or(0);
    let display_name = resolved_tile_name(map_data, tile_x, tile_y, tile_id);

    // 2. 문 / 격벽 에어락 타일 (Open)
    if is_door_tile(tile_id) {
        let open_event_id = map_data
            .events
            .iter()
            .find(|e| e.pos == (tile_x, tile_y) && matches!(e.event_type, EventType::Open))
            .map(|e| e.id);
        return Some(FocusCandidate {
            x: tile_x,
            y: tile_y,
            focus_type: FocusType::Open,
            event_id: open_event_id,
            npc_id: None,
            name: display_name,
            dist_sq: 1,
        });
    }

    // 3. 맵 이벤트 (Search -> Action -> Read -> Open 우선순위)
    let mut best: Option<(u8, FocusType, i32)> = None;
    for event in &map_data.events {
        if event.pos == (tile_x, tile_y) {
            let cand = match event.event_type {
                EventType::Action => Some((0, FocusType::Action, event.id)),
                EventType::Search => Some((1, FocusType::Search, event.id)),
                EventType::Read => Some((2, FocusType::Look, event.id)),
                EventType::Open => {
                    // 이미 개방된 검문 게이트(250)나 에어락(191)에는 문 열기 포커스 생략
                    if matches!(
                        tile_id,
                        crate::core::tiles::CITY_GATE_OPEN | crate::core::tiles::SF_AIRLOCK_OPEN
                    ) {
                        None
                    } else {
                        Some((3, FocusType::Open, event.id))
                    }
                }
                _ => None,
            };
            if let Some(c) = cand {
                if best.is_none_or(|b| c.0 < b.0) {
                    best = Some(c);
                }
            }
        }
    }
    if let Some((_, focus_type, eid)) = best {
        return Some(FocusCandidate {
            x: tile_x,
            y: tile_y,
            focus_type,
            event_id: Some(eid),
            npc_id: None,
            name: display_name,
            dist_sq: 1,
        });
    }

    // 4. 이벤트 없더라도 SF 오브젝트/라벨이 붙은 타일이면 자동 Look
    if is_sf_object_tile(tile_id) {
        return Some(FocusCandidate {
            x: tile_x,
            y: tile_y,
            focus_type: FocusType::Look,
            event_id: None,
            npc_id: None,
            name: display_name,
            dist_sq: 1,
        });
    }

    None
}
