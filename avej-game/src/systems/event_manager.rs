use bevy::prelude::*;
use crate::resources::{MapData, MapEvent, EventType, EventFlags, ActiveEvents};
use crate::components::{Player, TilePosition};

/// 타일 위치의 이벤트를 찾는 함수
pub fn find_events_at_position(
    map_data: &MapData,
    tile_x: u32,
    tile_y: u32,
) -> Vec<&MapEvent> {
    map_data
        .events
        .iter()
        .filter(|event| event.pos.0 == tile_x && event.pos.1 == tile_y)
        .collect()
}

/// On 이벤트 처리 시스템 (타일 진입 시)
pub fn process_on_event_system(
    query: Query<&TilePosition, (With<Player>, Changed<TilePosition>)>,
    map_data: Res<MapData>,
    mut event_flags: ResMut<EventFlags>,
    mut last_on_tile: Local<Option<(u32, u32)>>,
) {
    for tile_pos in query.iter() {
        // 이미 처리한 타일이면 건너뛰기
        if let Some(last) = *last_on_tile {
            if last == (tile_pos.x, tile_pos.y) {
                continue;
            }
        }
        
        // 현재 위치의 On 이벤트 찾기
        let events = find_events_at_position(&map_data, tile_pos.x, tile_pos.y);
        let mut triggered = false;
        
        for event in events {
            if event.event_type == EventType::On {
                // On 이벤트 처리
                event_flags.set_flag(event.id, true);
                
                // 디버그 출력 (타겟 변경 시에만)
                println!("[EVT][_ON_] ID {} at ({}, {})", event.id, tile_pos.x, tile_pos.y);
                triggered = true;
            }
        }
        
        // 마지막 타일 업데이트
        if triggered {
            *last_on_tile = Some((tile_pos.x, tile_pos.y));
        } else {
            *last_on_tile = None;
        }
    }
}

/// 문 타일 ID 토글 (닫힌 문 <-> 열린 문)
/// 원본: g_tileMap[x, y] := g_tileMap[x, y] xor $01
fn toggle_door_tile(tile_id: u32) -> Option<u32> {
    // 문 타일 범위 확인 (OBJ_DOOR_BASE = 36, OBJ_DOOR_END = 53)
    // 원본: OBJ_DOOR_BASE = 2 * BLOCK_W_PITCH = 36
    // OBJ_DOOR_END = 3 * BLOCK_W_PITCH - 1 = 53
    if tile_id >= 36 && tile_id < 54 {
        // 최하위 비트 토글 (닫힌 문 <-> 열린 문)
        Some(tile_id ^ 1)
    } else {
        None
    }
}

/// 플레이어가 바라보는 방향의 타일 좌표 계산
fn get_faced_tile_position(tile_pos: &TilePosition, direction: &crate::components::Direction) -> (u32, u32) {
    let (dx, dy) = match direction {
        crate::components::Direction::Up => (0, 1),
        crate::components::Direction::Down => (0, -1),
        crate::components::Direction::Left => (-1, 0),
        crate::components::Direction::Right => (1, 0),
    };
    
    let new_x = tile_pos.x as i32 + dx;
    let new_y = tile_pos.y as i32 + dy;
    
    // 음수 체크는 호출자가 처리
    (new_x as u32, new_y as u32)
}

/// Open 이벤트 처리 시스템 (문 열기/닫기)
pub fn process_open_event_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut map_data: ResMut<MapData>,
    mut event_flags: ResMut<EventFlags>,
    query: Query<(&TilePosition, &crate::components::Direction), With<Player>>,
) {
    // Space 키 또는 Enter 키로 Open 액션 수행
    if !keyboard_input.just_pressed(KeyCode::Space) && !keyboard_input.just_pressed(KeyCode::Enter) {
        return;
    }
    
    for (tile_pos, direction) in query.iter() {
        // 플레이어가 바라보는 방향의 타일 좌표 계산
        let (dx, dy) = match direction {
            crate::components::Direction::Up => (0i32, 1i32),
            crate::components::Direction::Down => (0i32, -1i32),
            crate::components::Direction::Left => (-1i32, 0i32),
            crate::components::Direction::Right => (1i32, 0i32),
        };
        
        let faced_x = tile_pos.x as i32 + dx;
        let faced_y = tile_pos.y as i32 + dy;
        
        // 맵 범위 체크
        if faced_x < 0 || faced_y < 0 {
            return;
        }
        
        let faced_tile_x = faced_x as u32;
        let faced_tile_y = faced_y as u32;
        
        if !map_data.is_valid_position(faced_tile_x, faced_tile_y) {
            return;
        }
        
        // 해당 타일의 Open 이벤트 찾기
        let events = find_events_at_position(&map_data, faced_tile_x, faced_tile_y);
        
        // 이벤트 처리 (이벤트 참조가 해제된 후 타일 변경)
        let mut should_toggle_door = false;
        let mut event_flag_to_set: Option<i32> = None;
        
        for event in events {
            if event.event_type == EventType::Open {
                // 이벤트 플래그 확인 (원본: CheckOpenEvent)
                // 플래그가 설정되어 있으면 이벤트가 비활성화됨
                if event.flag >= 0 && event_flags.get_flag(event.flag) {
                    continue; // 이벤트가 비활성화됨
                }
                
                // 이벤트 프로시저 호출 (향후 구현)
                // 현재는 항상 성공으로 간주
                let success = true;
                
                if success {
                    should_toggle_door = true;
                    if event.flag >= 0 {
                        event_flag_to_set = Some(event.flag);
                    }
                    break; // 첫 번째 Open 이벤트만 처리
                }
            }
        }
        
        // 이벤트 참조가 해제된 후 타일 변경
        if should_toggle_door {
            if let Some(current_tile_id) = map_data.get_tile(faced_tile_x, faced_tile_y) {
                if let Some(new_tile_id) = toggle_door_tile(current_tile_id) {
                    map_data.set_tile(faced_tile_x, faced_tile_y, new_tile_id);
                    
                    // 이벤트 플래그 설정 (이벤트가 한 번 실행되면 비활성화)
                    if let Some(flag) = event_flag_to_set {
                        event_flags.set_flag(flag, true);
                    }
                    
                    // Emit MapExecutionEvent (Open) - if needed to trigger script
                    // Usually Open event just toggles door, but script might have extra logic
                    // Currently finding event again to get ID is hard here as we iterated.
                    // But we iterated `events`. 
                    // Let's defer this or assume Open is purely mechanical for now.
                    // Actually, map01.json has Open events.
                    
                    println!("[EVT][OPEN] 타일 ({}, {}) {} -> {}", 
                        faced_tile_x, faced_tile_y, current_tile_id, new_tile_id);
                }
            }
        }
    }
}

/// Read 이벤트 쿼리 (읽기 가능 여부 확인)
/// 원본: QueryReadingEvent
pub fn query_read_event<'a>(
    map_data: &'a MapData,
    tile_x: u32,
    tile_y: u32,
    event_flags: &EventFlags,
) -> Option<&'a MapEvent> {
    let events = find_events_at_position(map_data, tile_x, tile_y);
    
    for event in events {
        if event.event_type == EventType::Read {
            // 이벤트 플래그 확인
            if event.flag >= 0 && event_flags.get_flag(event.flag) {
                continue; // 이벤트가 비활성화됨
            }
            
            // 읽기 가능한 이벤트 발견
            return Some(event);
        }
    }
    
    None
}

/// Read 이벤트 처리 시스템
/// 원본: 게임 모드를 gmReadBook으로 변경하고 텍스트 표시
/// 현재는 기본 구조만 구현 (향후 UI 시스템과 연동 필요)
pub fn process_read_event_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    map_data: Res<MapData>,
    event_flags: Res<EventFlags>,
    query: Query<(&TilePosition, &crate::components::Direction), With<Player>>,
) {
    // R 키로 Read 액션 수행 (원본: 특정 키 조합)
    if !keyboard_input.just_pressed(KeyCode::KeyR) {
        return;
    }
    
    for (tile_pos, direction) in query.iter() {
        // 플레이어가 바라보는 방향의 타일 좌표 계산
        let (dx, dy) = match direction {
            crate::components::Direction::Up => (0i32, 1i32),
            crate::components::Direction::Down => (0i32, -1i32),
            crate::components::Direction::Left => (-1i32, 0i32),
            crate::components::Direction::Right => (1i32, 0i32),
        };
        
        let faced_x = tile_pos.x as i32 + dx;
        let faced_y = tile_pos.y as i32 + dy;
        
        // 맵 범위 체크
        if faced_x < 0 || faced_y < 0 {
            return;
        }
        
        let faced_tile_x = faced_x as u32;
        let faced_tile_y = faced_y as u32;
        
        if !map_data.is_valid_position(faced_tile_x, faced_tile_y) {
            return;
        }
        
        // Read 이벤트 확인
        if let Some(event) = query_read_event(&map_data, faced_tile_x, faced_tile_y, &event_flags) {
            // 이벤트 프로시저 호출 (향후 구현)
            // 현재는 디버그 출력만
            
            // 향후: 게임 모드를 ReadBook 모드로 변경하고 텍스트 표시
            // 예: 게임 상태를 ReadBook으로 변경, 텍스트 UI 표시
        }
    }
}

/// Search 이벤트 쿼리 (검색 가능 여부 확인)
/// 원본: QuerySearchEvent
pub fn query_search_event<'a>(
    map_data: &'a MapData,
    tile_x: u32,
    tile_y: u32,
    event_flags: &EventFlags,
) -> Option<&'a MapEvent> {
    let events = find_events_at_position(map_data, tile_x, tile_y);
    
    for event in events {
        if event.event_type == EventType::Search {
            // 이벤트 플래그 확인
            if event.flag >= 0 && event_flags.get_flag(event.flag) {
                continue; // 이벤트가 비활성화됨
            }
            
            // 검색 가능한 이벤트 발견
            return Some(event);
        }
    }
    
    None
}

/// Search 이벤트 처리 시스템
/// 원본: CheckSearchEvent - 검색 수행 및 이벤트 제거
pub fn process_search_event_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut map_data: ResMut<MapData>,
    mut event_flags: ResMut<EventFlags>,
    query: Query<(&TilePosition, &crate::components::Direction), With<Player>>,
) {
    // S 키로 Search 액션 수행 (원본: 특정 키 조합)
    if !keyboard_input.just_pressed(KeyCode::KeyS) {
        return;
    }
    
    for (tile_pos, direction) in query.iter() {
        // 플레이어가 바라보는 방향의 타일 좌표 계산
        let (dx, dy) = match direction {
            crate::components::Direction::Up => (0i32, 1i32),
            crate::components::Direction::Down => (0i32, -1i32),
            crate::components::Direction::Left => (-1i32, 0i32),
            crate::components::Direction::Right => (1i32, 0i32),
        };
        
        let faced_x = tile_pos.x as i32 + dx;
        let faced_y = tile_pos.y as i32 + dy;
        
        // 맵 범위 체크
        if faced_x < 0 || faced_y < 0 {
            return;
        }
        
        let faced_tile_x = faced_x as u32;
        let faced_tile_y = faced_y as u32;
        
        if !map_data.is_valid_position(faced_tile_x, faced_tile_y) {
            return;
        }
        
        // Search 이벤트 확인 및 처리
        let events = find_events_at_position(&map_data, faced_tile_x, faced_tile_y);
        
        let mut event_flag_to_set: Option<i32> = None;
        
        for event in events {
            if event.event_type == EventType::Search {
                // 이벤트 플래그 확인
                if event.flag >= 0 && event_flags.get_flag(event.flag) {
                    continue; // 이벤트가 비활성화됨
                }
                
                // 이벤트 프로시저 호출 (향후 구현)
                // 현재는 항상 성공으로 간주
                let success = true;
                
                if success {
                    // 이벤트 플래그 설정 (이벤트 비활성화)
                    if event.flag >= 0 {
                        event_flag_to_set = Some(event.flag);
                    }
                    
                    println!("[EVT][SRCH] ID={}, 위치=({}, {})", event.id, faced_tile_x, faced_tile_y);
                    break; // 첫 번째 Search 이벤트만 처리
                }
            }
        }
        
        // 이벤트 플래그 설정 (이벤트 비활성화)
        if let Some(flag) = event_flag_to_set {
            event_flags.set_flag(flag, true);
        }
        
        // 향후: 맵 데이터에서 이벤트 제거 구현 필요
        // 현재는 플래그로 비활성화만 처리
    }
}

/// 시간 이벤트 체크 시스템
/// 원본: CheckTimeEvent(refTick)
/// 매 프레임마다 실행되어 시간이 된 이벤트를 처리
pub fn check_time_event_system(
    time: Res<Time>,
    mut time_events: ResMut<crate::resources::time_events::TimeEvents>,
    mut event_flags: ResMut<EventFlags>,
    map_data: Res<MapData>,
) {
    // 게임 틱 증가 (원본: g_refTick)
    // Bevy의 Time을 사용하여 게임 시간 추적
    // 원본은 틱 기반이지만, 여기서는 초 단위로 변환
    // 1 틱 = 약 0.05초 (20 FPS 기준)로 가정
    let ticks_per_second = 20.0;
    let delta_ticks = (time.delta_secs() * ticks_per_second) as u64;
    
    // 틱 증가
    for _ in 0..delta_ticks {
        time_events.increment_tick();
    }
    
    // 시간 이벤트 체크 및 처리
    let processed_event_ids = time_events.check();
    
    for event_id in processed_event_ids {
        // 이벤트 프로시저 호출 (향후 구현)
        // 현재는 디버그 출력만
        println!("[EVT][TIME] ID={}, 틱={}", event_id, time_events.current_tick);
        
        // 맵 데이터에서 Time 이벤트 찾기
        for event in &map_data.events {
            if event.event_type == EventType::Time && event.id == event_id {
                // 이벤트 플래그 설정
                if event.flag >= 0 {
                    event_flags.set_flag(event.flag, true);
                }
                
                // 향후: 이벤트 프로시저 호출
                // 예: MAP_DESC[m_.mapId].fnEventProc(etTime, eventId)
                break;
            }
        }
    }
}

/// 시간 이벤트 등록 함수 (외부에서 호출 가능)
/// 원본: RegisterTimeEvent(reachedTick, eventId)
pub fn register_time_event(
    time_events: &mut crate::resources::time_events::TimeEvents,
    reached_tick: u64,
    event_id: i32,
) -> bool {
    time_events.register(reached_tick, event_id)
}
