//! 충돌: 원본 UTileMap.IsMoveable / IsWall, UPlayer.Move(dx,dy) — 이동 전 검사로만 막음(바운스 없음).
//! 원본 m_MoveTest: 플레이어 사각형 4코너 타일을 모두 IsMoveable로 검사.

use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
use crate::resources::map_data::MapData;
use bevy::prelude::*;

/// 원본 m_space: BLOCK_W_SIZE div 2, BLOCK_H_SIZE div 2
pub const PLAYER_HALF_W: f32 = TILE_WIDTH / 2.0 - 2.0; // 12.0 (To allow passing through gaps)
pub const PLAYER_HALF_H: f32 = TILE_HEIGHT / 2.0 - 2.0; // 14.0

use crate::core::tiles;

/// 타일이 이동 가능한지 (원본 MOVEABLE_TILE_SET)
pub fn is_tile_moveable(tile_id: u32) -> bool {
    tiles::is_moveable_tile(tile_id)
}

/// 타일이 벽인지 (원본 IsWall)
#[allow(dead_code)]
pub fn is_tile_wall(tile_id: u32) -> bool {
    // 원본 IsWall: [WALL_BASE..WALL_END, OBJ_DOOR_BASE..OBJ_DOOR_END]
    (tile_id >= 18 && tile_id <= 35) || (tile_id >= 36 && tile_id <= 53)
}

/// 월드 좌표 → 타일 좌표 (Y축: Bevy 위가 +, 맵은 아래가 +)
pub fn world_to_tile(world_pos: Vec2, map_height: u32) -> (u32, u32) {
    let tile_x = (world_pos.x / TILE_WIDTH) as u32;
    let world_y_flipped = map_height as f32 * TILE_HEIGHT - world_pos.y;
    let tile_y = (world_y_flipped / TILE_HEIGHT) as u32;
    (tile_x, tile_y)
}

/// 타일 좌표 → 월드 좌표
#[allow(dead_code)]
pub fn tile_to_world(tile_x: u32, tile_y: u32, map_height: u32) -> Vec2 {
    let world_x = tile_x as f32 * TILE_WIDTH + TILE_WIDTH / 2.0;
    let world_y = (map_height - tile_y - 1) as f32 * TILE_HEIGHT + TILE_HEIGHT / 2.0;
    Vec2::new(world_x, world_y)
}

/// 단일 타일 이동 가능 여부
pub fn check_tile_collision(tile_x: u32, tile_y: u32, map_data: &MapData) -> bool {
    if !map_data.is_valid_position(tile_x, tile_y) {
        return false;
    }
    if let Some(tile_id) = map_data.get_tile(tile_x, tile_y) {
        return is_tile_moveable(tile_id);
    }
    false
}

/// 플레이어의 4코너 충돌 박스가 걸쳐 있는 모든 타일 좌표를 반환한다.
pub fn player_occupied_tiles(
    world_center: Vec2,
    map_height: u32,
) -> std::collections::HashSet<(u32, u32)> {
    let left = world_center.x - PLAYER_HALF_W;
    let right = world_center.x + PLAYER_HALF_W - 1.0;
    let top = world_center.y + PLAYER_HALF_H;
    let bottom = world_center.y - PLAYER_HALF_H;
    let corners = [
        Vec2::new(left, top),
        Vec2::new(right, top),
        Vec2::new(right, bottom),
        Vec2::new(left, bottom),
    ];
    let mut out = std::collections::HashSet::with_capacity(4);
    for p in corners {
        out.insert(world_to_tile(p, map_height));
    }
    out
}

/// 원본 m_MoveTest + NPC Collision
#[allow(dead_code)]
pub fn check_moveable_rect_with_npcs(
    world_center: Vec2,
    map_data: &MapData,
    npc_positions: &std::collections::HashSet<(u32, u32)>,
) -> bool {
    // 1. Check Map Collision
    if !check_moveable_rect(world_center, map_data) {
        return false;
    }

    // 2. Check NPC Collision
    for tile in player_occupied_tiles(world_center, map_data.height) {
        if npc_positions.contains(&tile) {
            return false;
        }
    }

    true
}

/// 플레이어 이동 가능 여부 검사 (겹침 자동 탈출 포함):
/// - 평상시에는 NPC가 점유한 타일로 진입을 차단한다.
/// - 어떤 이유로 이미 NPC 타일과 겹친 상태라면, 지형이 이동 가능하고 겹친 NPC 중심에서
///   멀어지거나 겹침이 줄어드는 방향의 이동을 허용해 영구 교착(끼임)을 방지한다.
pub fn check_moveable_rect_with_npc_escape(
    current_center: Vec2,
    next_center: Vec2,
    map_data: &MapData,
    npc_positions: &std::collections::HashSet<(u32, u32)>,
) -> bool {
    // 1. 맵 지형 충돌은 항상 엄격히 준수
    if !check_moveable_rect(next_center, map_data) {
        return false;
    }

    let next_overlap: Vec<(u32, u32)> = player_occupied_tiles(next_center, map_data.height)
        .into_iter()
        .filter(|t| npc_positions.contains(t))
        .collect();

    if next_overlap.is_empty() {
        return true;
    }

    // 현재 이미 NPC와 겹쳐 있는 상태인지 확인
    let current_overlap: Vec<(u32, u32)> = player_occupied_tiles(current_center, map_data.height)
        .into_iter()
        .filter(|t| npc_positions.contains(t))
        .collect();

    if current_overlap.is_empty() {
        // 정상 상태에서는 NPC 타일로 새로 겹쳐 들어가는 것을 차단
        return false;
    }

    // 이미 겹쳐 있는 상태: 새로 다른 NPC와 겹치는 것이 아니고,
    // 겹친 NPC 타일 중심들과의 거리가 멀어지거나 겹치는 타일 수가 줄어들면 탈출 이동 허용!
    let introduced_new_npc = next_overlap.iter().any(|t| !current_overlap.contains(t));
    if introduced_new_npc {
        return false;
    }
    if next_overlap.len() < current_overlap.len() {
        return true;
    }

    let dist_sum = |center: Vec2| -> f32 {
        current_overlap
            .iter()
            .map(|&(nx, ny)| center.distance_squared(tile_to_world(nx, ny, map_data.height)))
            .sum()
    };
    dist_sum(next_center) > dist_sum(current_center) + f32::EPSILON
}

/// 원본 m_MoveTest: 플레이어 중심 월드에서 4코너 타일이 모두 이동 가능한지 검사
pub fn check_moveable_rect(world_center: Vec2, map_data: &MapData) -> bool {
    let left = world_center.x - PLAYER_HALF_W;
    let right = world_center.x + PLAYER_HALF_W - 1.0;
    let top = world_center.y + PLAYER_HALF_H;
    let bottom = world_center.y - PLAYER_HALF_H;
    let corners = [
        Vec2::new(left, top),
        Vec2::new(right, top),
        Vec2::new(right, bottom),
        Vec2::new(left, bottom),
    ];
    for p in corners {
        let (tx, ty) = world_to_tile(p, map_data.height);
        if !check_tile_collision(tx, ty, map_data) {
            return false;
        }
    }
    true
}

/// 타일 위치 동기화 (되돌리기 없음)
pub fn player_collision_system(
    mut query: Query<
        (&Transform, &mut crate::components::TilePosition),
        With<crate::components::Player>,
    >,
    map_data: Res<MapData>,
) {
    for (transform, mut tile_pos) in query.iter_mut() {
        let world_pos = Vec2::new(transform.translation.x, transform.translation.y);
        let (tile_x, tile_y) = world_to_tile(world_pos, map_data.height);
        if check_tile_collision(tile_x, tile_y, &map_data)
            && (tile_pos.x != tile_x || tile_pos.y != tile_y)
        {
            *tile_pos = crate::components::TilePosition {
                x: tile_x,
                y: tile_y,
            };
        }
    }
}
