use bevy::prelude::*;
use crate::components::{Player, TilePosition};
use crate::resources::MapData;
use std::collections::{VecDeque, HashSet};

/// BFS 기반 시야/가림 시스템
/// 플레이어 위치에서 시작하여 벽에 막히지 않는 타일만 Visible로 설정합니다.
pub fn visibility_system(
    player_query: Query<&TilePosition, (With<Player>, Changed<TilePosition>)>,
    mut tile_query: Query<(&TilePosition, &mut Visibility)>,
    map_data_res: Option<Res<MapData>>,
) {
    // 플레이어 위치가 변경되었을 때만 실행 (최적화)
    let player_pos = match player_query.iter().next() {
        Some(pos) => pos,
        None => return, // 플레이어가 없거나 위치 변경 없음
    };

    let map_data = match map_data_res {
        Some(res) => res,
        None => return,
    };

    let start_x = player_pos.x as i32;
    let start_y = player_pos.y as i32;

    // BFS 초기화
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    
    // 시작점 (플레이어 위치)
    visited.insert((start_x, start_y));
    queue.push_back((start_x, start_y, 0)); // x, y, distance

    let max_distance = 30; // 시야 거리 제한 (2배로 증가)

    while let Some((cx, cy, dist)) = queue.pop_front() {
        if dist >= max_distance {
            continue;
        }

        // 8방향 탐색 (대각선 포함 - 원작 ProcessMap 참조)
        let directions = [
            (0, 1), (0, -1), (1, 0), (-1, 0), 
            (1, 1), (1, -1), (-1, 1), (-1, -1)
        ];
        for (dx, dy) in directions.iter() {
            let nx = cx + dx;
            let ny = cy + dy;

            // 맵 범위 체크
            if nx < 0 || ny < 0 || nx >= map_data.width as i32 || ny >= map_data.height as i32 {
                continue;
            }

            if visited.contains(&(nx, ny)) {
                continue;
            }

            // 타일 ID 확인 (벽인지 바닥인지)
            // 좌표를 u32로 변환하여 맵 데이터 접근
            // 벽(18~35, 54~71)이면 시야 차단 -> Visited에는 추가하되 큐에는 안 넣음
            // 바닥(0~17)이면 시야 통과 -> Visited 추가, 큐에 넣음
            
            // map_data.get_tile expects u32
            if let Some(tile_id) = map_data.get_tile(nx as u32, ny as u32) {
                visited.insert((nx, ny)); // 일단 보임

                // 벽 체크 (ShadowCaster 로직과 유사)
                // 벽이면 여기서 확산 중단 (큐에 넣지 않음)
                 if (tile_id >= 18 && tile_id < 36) || (tile_id >= 54 && tile_id < 72) {
                    // Wall: Visible but blocks sight behind it.
                    // Stop propagation.
                } else {
                    // Floor: Visible and allows sight through.
                    queue.push_back((nx, ny, dist + 1));
                }
            }
        }
    }

    // 모든 타일 엔티티의 Visibility 업데이트
    for (tile_pos, mut visibility) in tile_query.iter_mut() {
        // 플레이어 주변 일정 반경 내의 타일만 관리 (전체 맵 순회 비효율 방지?)
        // 하지만 전체를 Hidden으로 해야 벽 너머가 안 보임.
        // 최적화: 청크 단위가 아니면 전체 순회해야 함. 맵 크기가 작으니(e.g 50x50) 일단 전체 순회.
        
        // Visited에 있으면 Visible, 없으면 Hidden
        // 플레이어 본인, NPC 등은 별도 처리? TilePosition 컴포넌트가 있는 것만 영향받음.
        // Player도 TilePosition이 있으므로 숨겨질 수 있음 -> Player, NPC entity는 제외해야 함?
        // -> tile_query 필터에 Without<Player>, Without<Npc> 추가 필요할 수도 있음.
        // 하지만 Player는 항상 visited (start point) 이므로 Visible 유지됨.
        // NPC는? NPC가 벽 너머에 있으면 안 보여야 함 -> 맞음.
        // 바닥 타일이 안 보이면 그 위의 NPC도 안 보여야 정상.
        // 그러나 NPC 엔티티 자체의 Visibility도 제어해야 함.
        // 현재 tile_query는 TilePosition을 가진 모든 엔티티를 포함함.
        
        let tx = tile_pos.x as i32;
        let ty = tile_pos.y as i32;

        if visited.contains(&(tx, ty)) {
            *visibility = Visibility::Inherited;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}
