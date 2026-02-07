use bevy::prelude::*;
use crate::components::{Player, TilePosition, Direction, Npc, FocusTarget, FocusType, FocusHighlight};
use crate::resources::MapData;

/// 포커스 감지 시스템
/// 플레이어가 바라보는 방향의 타일을 감지하고 이벤트 타입을 결정
/// 우선순위: 1) InputDirection (키 입력) 2) Direction (실제 이동)
/// 캐시: 타겟 타일이 변경될 때만 재평가
pub fn focus_detection_system(
    player_query: Query<(&TilePosition, &crate::components::InputDirection, &Direction), With<Player>>,
    npc_query: Query<(&TilePosition, &crate::components::NpcId), With<Npc>>,
    map_data: Res<MapData>,
    mut commands: Commands,
    focus_query: Query<Entity, With<FocusTarget>>,
    mut cache: ResMut<crate::components::FocusCache>,
) {
    // 기존 포커스 타겟 제거
    for entity in focus_query.iter() {
        commands.entity(entity).despawn();
    }
    
    // 플레이어 위치와 방향 가져오기
    let Ok((player_tile, input_dir, movement_dir)) = player_query.single() else {
        return;
    };
    
    // Phase 1: InputDirection Check (Supports Diagonal)
    // InputDirection is Vec2 (e.g., (1.0, 1.0) for Up-Right)
    // Bevy World Y+ is Up, but Tile Map Y+ is Down.
    // So Input Y+ means Tile Y- (Decrease index).
    let dx = input_dir.0.x as i32;
    let dy = -input_dir.0.y as i32; // Invert Y for tile coordinates

    let target_x = (player_tile.x as i32 + dx).max(0) as u32;
    let target_y = (player_tile.y as i32 + dy).max(0) as u32;
    
    let mut final_target = None;
    
    // Check direct input target (Diagonal or Cardinal)
    if target_x < map_data.width && target_y < map_data.height {
        // If there's something here, focus it.
        if check_focus_at_tile_with_details(target_x, target_y, &npc_query, &map_data).is_some() {
            final_target = Some((target_x, target_y));
        }
    }

    // Phase 2: Fallback to Face Direction (Cardinal)
    // If no target found at direct input (e.g. diagonal empty), try the cardinal direction the player is facing.
    if final_target.is_none() {
        let (dx2, dy2) = movement_dir.to_delta();
        let target_x2 = (player_tile.x as i32 + dx2).max(0) as u32;
        let target_y2 = (player_tile.y as i32 + dy2).max(0) as u32;
        
        if target_x2 < map_data.width && target_y2 < map_data.height {
             // Just set it as target, validation happens later or we accept empty focus?
             // Usually we only focus if there is something. 
             // But valid tile should be focused if it's "selectable"? 
             // Existing code set final_target if valid pos. 
             // Let's trigger check loop below to see if it's a valid event.
             final_target = Some((target_x2, target_y2));
        }
    }
    
    // 타겟이 없으면 캐시 초기화
    let Some((final_x, final_y)) = final_target else {
        cache.last_target = None;
        cache.focus_type = FocusType::None;
        cache.event_id = None;
        cache.npc_id = None;
        return;
    };
    
    // 타겟이 변경되었는지 확인
    let target_changed = cache.last_target != Some((final_x, final_y));
    
    if target_changed {
        // 타겟 변경됨 - 재평가
        if let Some((focus_type, event_id, npc_id)) = check_focus_at_tile_with_details(final_x, final_y, &npc_query, &map_data) {
            // 캐시 업데이트
            cache.last_target = Some((final_x, final_y));
            cache.focus_type = focus_type;
            cache.event_id = event_id;
            cache.npc_id = npc_id;
            
            // 로그 출력 (타겟 변경 시에만)
            match focus_type {
                FocusType::Look => {
                    if let Some(eid) = event_id {
                        println!("[EVT][LOOK] ID {} at ({}, {})", eid, final_x, final_y);
                    }
                }
                FocusType::Search => {
                    if let Some(eid) = event_id {
                        println!("[EVT][SRCH] ID {} at ({}, {})", eid, final_x, final_y);
                    }
                }
                FocusType::Talk => {
                    if let Some(nid) = npc_id {
                        println!("[EVT][TALK] ID {} at ({}, {})", nid, final_x, final_y);
                    }
                }
                FocusType::Action => {
                    if let Some(eid) = event_id {
                        println!("[EVT][ACTN] ID {} at ({}, {})", eid, final_x, final_y);
                    }
                }
                FocusType::Open => {
                    if let Some(eid) = event_id {
                        println!("[EVT][OPEN] ID {} at ({}, {})", eid, final_x, final_y);
                    }
                }
                _ => {}
            }
            
            spawn_focus_target(&mut commands, final_x, final_y, focus_type);
        } else {
            // 이벤트 없음
            cache.last_target = Some((final_x, final_y));
            cache.focus_type = FocusType::None;
            cache.event_id = None;
            cache.npc_id = None;
        }
    } else {
        // 타겟 동일 - 캐시된 값 사용 (재평가 없음, 로그 출력 없음)
        if cache.focus_type != FocusType::None {
            spawn_focus_target(&mut commands, final_x, final_y, cache.focus_type);
        }
    }
}

/// 특정 타일에서 포커스 타입 및 상세 정보 확인
fn check_focus_at_tile_with_details(
    tile_x: u32,
    tile_y: u32,
    npc_query: &Query<(&TilePosition, &crate::components::NpcId), With<Npc>>,
    map_data: &MapData,
) -> Option<(FocusType, Option<i32>, Option<u32>)> {
    // 우선순위 1: Talk (NPC)
    for (npc_tile, npc_id) in npc_query.iter() {
        if npc_tile.x == tile_x && npc_tile.y == tile_y {
            return Some((FocusType::Talk, None, Some(npc_id.0)));
        }
    }
    
    // 우선순위 2: Door tiles (Pascal: in SET_OBJ_DOOR)
    // Check if tile is a door (OBJ_DOOR_BASE=36 to OBJ_DOOR_END=53)
    if let Some(tile_id) = map_data.get_tile(tile_x, tile_y) {
        const OBJ_DOOR_BASE: u32 = 36;
        const OBJ_DOOR_END: u32 = 43; // Total 8 doors
        
        if tile_id >= OBJ_DOOR_BASE && tile_id <= OBJ_DOOR_END {
            // Check if there's an Open event registered for this tile
            let open_event_id = map_data.events.iter()
                .find(|e| e.pos.0 == tile_x && e.pos.1 == tile_y && matches!(e.event_type, crate::resources::EventType::Open))
                .map(|e| e.id);
            
            // Return FocusType::Open with event_id if exists, None if not (for auto-toggle)
            return Some((FocusType::Open, open_event_id, None));
        }
    }
    
    // 우선순위 3 & 4 & 5: Search, Look, Action (이벤트)
    for event in &map_data.events {
        if event.pos.0 == tile_x && event.pos.1 == tile_y {
            use crate::resources::EventType;
            
            // Search 우선
            if matches!(event.event_type, EventType::Search) {
                return Some((FocusType::Search, Some(event.id), None));
            }
            
            // Look (Read)
            if matches!(event.event_type, EventType::Read) {
                return Some((FocusType::Look, Some(event.id), None));
            }

            // Action
            if matches!(event.event_type, EventType::Action) {
                return Some((FocusType::Action, Some(event.id), None));
            }
            
            // Open (이미 위에서 문 타일로 처리되었으므로 여기는 도달하지 않음)
            if matches!(event.event_type, EventType::Open) {
                return Some((FocusType::Open, Some(event.id), None));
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
