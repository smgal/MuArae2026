use bevy::prelude::*;
use crate::components::{Player, TilePosition};
use crate::resources::MapData;
use std::collections::HashSet;

/// DFS 기반 시야/가림 시스템 (Original 'ProcessMap' Logic Port)
/// 플레이어 위치에서 시작하여 벽에 막히지 않는 타일만 Visible로 설정합니다.
/// DFS 기반 시야/가림 시스템 (Original 'ProcessMap' Logic Port)
/// 플레이어 위치에서 시작하여 벽에 막히지 않는 타일만 Visible로 설정합니다.
pub fn visibility_system(
    // Ref<T>를 사용하여 변경 여부를 확인하면서 값에도 접근
    player_query: Query<Ref<TilePosition>, With<Player>>,
    mut tile_query: Query<(&TilePosition, &mut Visibility)>,
    map_data_res: Option<Res<MapData>>,
) {
    // MapData 가져오기
    let map = match map_data_res {
        Some(res) => res,
        None => return,
    };

    // 플레이어 위치 가져오기 (Ref로)
    let player_pos_ref = match player_query.iter().next() {
        Some(pos) => pos,
        None => return, // 플레이어가 없음
    };

    // 최적화: MapData도 변경되지 않았고, 플레이어도 움직이지 않았으면 스킵
    if !map.is_changed() && !player_pos_ref.is_changed() {
         return;
    }
    
    // 위치 값 가져오기
    let player_pos = *player_pos_ref;

    let start_x = player_pos.x as i32;
    let start_y = player_pos.y as i32;

    // DFS 초기화
    let mut visible_tiles = HashSet::new();
    let mut visited = HashSet::new(); // 중복 방문 방지

    // 스택 기반 DFS (재귀 대신 반복문 사용)
    let mut stack = Vec::new();
    stack.push((start_x, start_y));
    
    // 거리 제한 (원본 SHOW_TILE_RADIUS 유사)
    let max_distance_sq = 25 * 25; // 제곱 거리로 비교 (25칸)

    while let Some((cx, cy)) = stack.pop() {
        // 1. 맵 범위 및 유효성 검사
        if cx < 0 || cy < 0 || cx >= map.width as i32 || cy >= map.height as i32 {
            continue;
        }

        // 2. 방문 여부 체크 (이미 방문했으면 패스)
        if visited.contains(&(cx, cy)) {
            continue;
        }
        visited.insert((cx, cy));

        // 3. 거리 제한 체크 (성능 및 시야 제한)
        let dx = cx - start_x;
        let dy = cy - start_y;
        if dx*dx + dy*dy > max_distance_sq {
            continue;
        }

        // 4. 시야 처리 (무조건 보임 처리)
        // 원본: SetMap에서 shadowMap=1, 즉 벽이든 바닥이든 도달하면 보임.
        visible_tiles.insert((cx, cy));

        // 5. 벽 검사 (벽이면 더 이상 전파하지 않음 - DFS 가지치기)
        // 원본 IsWall: [WALL_BASE..WALL_END, OBJ_DOOR_BASE..OBJ_DOOR_END]
        // WALL_BASE=18, WALL_END=35
        // OBJ_DOOR_BASE=36, OBJ_DOOR_END=53 (OBJ_BASE=54 이므로 54 미만)
        // 즉, 18 <= tile_id <= 53 이면 시야 차단.
        // (기존에 차단하던 54~71 오브젝트는 시야 통과됨)
        
        let is_wall = if let Some(tile_id) = map.get_tile(cx as u32, cy as u32) {
             (tile_id >= 18 && tile_id <= 53) && !matches!(tile_id, 37 | 39 | 41 | 43)
        } else {
            false 
        };

        if is_wall {
            continue; 
        }

        // 6. 8방향 전파 (원본 ProcessMap 순서)
        // 스택이므로 push 순서를 역순으로 넣어야 원본 재귀 호출 순서와 유사해짐.
        // 원본: (x, y-1), (x+1, y-1), ...
        // 여기서는 그냥 8방향을 넣음. Flood Fill 결과 집합은 동일함.
        let dirs = [
            (0, -1),   // 상
            (1, -1),   // 우상
            (1, 0),    // 우
            (1, 1),    // 우하
            (0, 1),    // 하
            (-1, 1),   // 좌하
            (-1, 0),   // 좌
            (-1, -1)   // 좌상
        ];
        
        for (dx, dy) in dirs.iter() {
            stack.push((cx + dx, cy + dy));
        }
    }

    // Visibility 컴포넌트 업데이트
    for (tile_pos, mut visibility) in tile_query.iter_mut() {
        let tx = tile_pos.x as i32;
        let ty = tile_pos.y as i32;

        if visible_tiles.contains(&(tx, ty)) {
            *visibility = Visibility::Inherited;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}
