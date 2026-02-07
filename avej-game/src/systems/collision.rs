//! 충돌: 원본 UTileMap.IsMoveable / IsWall, UPlayer.Move(dx,dy) — 이동 전 검사로만 막음(바운스 없음).
//! 원본 m_MoveTest: 플레이어 사각형 4코너 타일을 모두 IsMoveable로 검사.

use bevy::prelude::*;
use crate::resources::map_data::MapData;
use crate::core::constants::{TILE_WIDTH, TILE_HEIGHT};

/// 원본 m_space: BLOCK_W_SIZE div 2, BLOCK_H_SIZE div 2
pub const PLAYER_HALF_W: f32 = TILE_WIDTH / 2.0 - 2.0;  // 12.0 (To allow passing through gaps)
pub const PLAYER_HALF_H: f32 = TILE_HEIGHT / 2.0 - 2.0; // 14.0

// 원본 UConfig.pas 상수 (BLOCK_W_PITCH = 18)
const FLOOR_END: u32 = 1 * 18 - 1 - 4;           // 13
const STAIRS_BASE: u32 = FLOOR_END + 1;           // 14
const STAIRS_END: u32 = 1 * 18 - 1;               // 17
const WALL_BASE: u32 = 1 * 18;                    // 18
const WALL_END: u32 = 2 * 18 - 1;                 // 35
const OBJ_DOOR_BASE: u32 = 2 * 18;                // 36
const OBJ_DOOR_END: u32 = 2 * 18 + 7;             // 43 (Total 8 doors)
const OBJ_DOOR_WINDOWED_OPEN: u32 = OBJ_DOOR_BASE + 1;  // 37
const OBJ_DOOR_OPEN: u32 = OBJ_DOOR_BASE + 3;           // 39
const OBJ_DOOR_LOCKED_OPEN: u32 = OBJ_DOOR_BASE + 5;    // 41
const OBJ_DOOR_NAMED_OPEN: u32 = OBJ_DOOR_BASE + 7;     // 43

/// 타일이 이동 가능한지 (원본 MOVEABLE_TILE_SET)
pub fn is_tile_moveable(tile_id: u32) -> bool {
    if tile_id <= FLOOR_END {
        return true;
    }
    if tile_id >= STAIRS_BASE && tile_id <= STAIRS_END {
        return true;
    }
    if tile_id == OBJ_DOOR_WINDOWED_OPEN
        || tile_id == OBJ_DOOR_OPEN
        || tile_id == OBJ_DOOR_LOCKED_OPEN
        || tile_id == OBJ_DOOR_NAMED_OPEN
    {
        return true;
    }
    false
}

/// 타일이 벽인지 (원본 IsWall)
#[allow(dead_code)]
pub fn is_tile_wall(tile_id: u32) -> bool {
    (tile_id >= WALL_BASE && tile_id <= WALL_END)
        || (tile_id >= OBJ_DOOR_BASE && tile_id <= OBJ_DOOR_END)
}

/// 월드 좌표 → 타일 좌표 (Y축: Bevy 위가 +, 맵은 아래가 +)
pub fn world_to_tile(world_pos: Vec2, map_height: u32) -> (u32, u32) {
    let tile_x = (world_pos.x / TILE_WIDTH) as u32;
    let world_y_flipped = map_height as f32 * TILE_HEIGHT - world_pos.y;
    let tile_y = (world_y_flipped / TILE_HEIGHT) as u32;
    (tile_x, tile_y)
}

/// 타일 좌표 → 월드 좌표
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

/// 원본 m_MoveTest + NPC Collision
pub fn check_moveable_rect_with_npcs(
    world_center: Vec2, 
    map_data: &MapData, 
    npc_positions: &std::collections::HashSet<(u32, u32)>
) -> bool {
    // 1. Check Map Collision
    if !check_moveable_rect(world_center, map_data) {
        return false;
    }
    
    // 2. Check NPC Collision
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
        if npc_positions.contains(&(tx, ty)) {
            return false;
        }
    }
    
    true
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
    mut query: Query<(&Transform, &mut crate::components::TilePosition), With<crate::components::Player>>,
    map_data: Res<MapData>,
) {
    for (transform, mut tile_pos) in query.iter_mut() {
        let world_pos = Vec2::new(transform.translation.x, transform.translation.y);
        let (tile_x, tile_y) = world_to_tile(world_pos, map_data.height);
        if check_tile_collision(tile_x, tile_y, &map_data) {
            tile_pos.x = tile_x;
            tile_pos.y = tile_y;
        }
    }
}
