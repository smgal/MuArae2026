use crate::resources::map_data::MapEvent;
use bevy::prelude::*;

/// 이벤트 플래그 관리 리소스
#[derive(Resource, Default)]
pub struct EventFlags {
    /// 이벤트 플래그 맵 (이벤트 ID -> 활성화 여부)
    pub flags: std::collections::HashMap<i32, bool>,
}

impl EventFlags {
    /// 새 이벤트 플래그 리소스 생성
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self {
            flags: std::collections::HashMap::new(),
        }
    }

    /// 이벤트 플래그 설정
    pub fn set_flag(&mut self, event_id: i32, value: bool) {
        self.flags.insert(event_id, value);
    }

    /// 이벤트 플래그 확인
    pub fn get_flag(&self, event_id: i32) -> bool {
        self.flags.get(&event_id).copied().unwrap_or(false)
    }

    /// 이벤트가 활성화되어 있는지 확인
    #[allow(dead_code)]
    pub fn is_event_active(&self, event_id: i32) -> bool {
        self.get_flag(event_id)
    }
}

/// 현재 활성화된 이벤트 리소스
#[derive(Resource, Default)]
#[allow(dead_code)]
pub struct ActiveEvents {
    /// 현재 위치의 활성 이벤트 리스트
    pub events: Vec<MapEvent>,
}

#[allow(dead_code)]
impl ActiveEvents {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// 이벤트 추가
    pub fn add_event(&mut self, event: MapEvent) {
        self.events.push(event);
    }

    /// 이벤트 클리어
    pub fn clear(&mut self) {
        self.events.clear();
    }
}
