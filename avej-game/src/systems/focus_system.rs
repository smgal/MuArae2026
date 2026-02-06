use bevy::prelude::*;
use crate::components::{Player, TilePosition, Direction, Npc, FocusTarget, FocusType, FocusHighlight};
use crate::resources::MapData;

/// 포커스 감지 시스템
/// 플레이어가 바라보는 방향의 타일을 감지하고 이벤트 타입을 결정
/// 우선순위: 1) InputDirection (키 입력) 2) Direction (실제 이동)
pub fn focus_detection_system(
    player_query: Query<(&TilePosition, &crate::components::InputDirection, &Direction), With<Player>>,
    npc_query: Query<&TilePosition, With<Npc>>,
    map_data: Res<MapData>,
    mut commands: Commands,
    focus_query: Query<Entity, With<FocusTarget>>,
) {
    // 기존 포커스 타겟 제거
    for entity in focus_query.iter() {
        commands.entity(entity).despawn();
    }
    
    // 플레이어 위치와 방향 가져오기
    let Ok((player_tile, input_dir, movement_dir)) = player_query.single() else {
        return;
    };
    
    // Phase 1: InputDirection으로 타겟 찾기
    let (dx, dy) = input_dir.0.to_delta();
    let target_x = (player_tile.x as i32 + dx).max(0) as u32;
    let target_y = (player_tile.y as i32 + dy).max(0) as u32;
    
    // 맵 범위 체크
    if target_x < map_data.width && target_y < map_data.height {
        if let Some(focus_type) = check_focus_at_tile(target_x, target_y, &npc_query, &map_data) {
            spawn_focus_target(&mut commands, target_x, target_y, focus_type);
            return;
        }
    }
    
    // Phase 2: Direction으로 타겟 찾기 (InputDirection에서 못 찾았을 때)
    let (dx2, dy2) = movement_dir.to_delta();
    let target_x2 = (player_tile.x as i32 + dx2).max(0) as u32;
    let target_y2 = (player_tile.y as i32 + dy2).max(0) as u32;
    
    // 맵 범위 체크
    if target_x2 < map_data.width && target_y2 < map_data.height {
        if let Some(focus_type) = check_focus_at_tile(target_x2, target_y2, &npc_query, &map_data) {
            spawn_focus_target(&mut commands, target_x2, target_y2, focus_type);
        }
    }
}

/// 특정 타일에서 포커스 타입 확인
fn check_focus_at_tile(
    tile_x: u32,
    tile_y: u32,
    npc_query: &Query<&TilePosition, With<Npc>>,
    map_data: &MapData,
) -> Option<FocusType> {
    // 우선순위 1: Talk (NPC)
    for npc_tile in npc_query.iter() {
        if npc_tile.x == tile_x && npc_tile.y == tile_y {
            return Some(FocusType::Talk);
        }
    }
    
    // 우선순위 2 & 3: Search, Look (이벤트)
    for event in &map_data.events {
        if event.pos.0 == tile_x && event.pos.1 == tile_y {
            use crate::resources::EventType;
            
            // Search 우선
            if matches!(event.event_type, EventType::Search) {
                return Some(FocusType::Search);
            }
            
            // Look (Read)
            if matches!(event.event_type, EventType::Read) {
                eprintln!("[Look] 타겟 타일 ({}, {}) - Read 이벤트 ID: {}", tile_x, tile_y, event.id);
                return Some(FocusType::Look);
            }
        }
    }
    
    None
}

/// 포커스 타겟 엔티티 생성
fn spawn_focus_target(commands: &mut Commands, tile_x: u32, tile_y: u32, focus_type: FocusType) {
    commands.spawn(FocusTarget {
        tile_x,
        tile_y,
        focus_type,
    });
}
