use bevy::prelude::*;
use crate::components::{Player, FocusCache, FocusType};

/// Action 키 입력 시스템 ('A' 키)
/// 캐시된 포커스 정보를 사용하여 이벤트 실행
pub fn action_key_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    cache: Res<FocusCache>,

) {
    if !keyboard.just_pressed(KeyCode::KeyA) {
        return;
    }
    
    // 포커스 타겟이 없으면 무시
    if cache.focus_type == FocusType::None {
        return;
    }
    
    match cache.focus_type {
        FocusType::Look => {
            // Look은 자동 표시되므로 Action 키 불필요
            // 향후 텍스트 창 닫기 등에 사용 가능
        }
        FocusType::Search => {
            if let Some(event_id) = cache.event_id {
                println!("[EVT][SRCH] Action - ID: {}", event_id);
                // TODO: event_data_01(EventType::Search, event_id) 호출
            }
        }
        FocusType::Talk => {
            if let Some(npc_id) = cache.npc_id {
                println!("[EVT][TALK] Action - ID: {}", npc_id);
                // TODO: talk_data_01(npc_id, "안녕") 호출
            }
        }
        _ => {}
    }
}
