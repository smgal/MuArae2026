use bevy::prelude::*;

/// 포커스 타겟 컴포넌트
#[derive(Component)]
pub struct FocusTarget {
    pub tile_x: u32,
    pub tile_y: u32,
    pub focus_type: FocusType,
}

/// 포커스 타입
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FocusType {
    #[default]
    None,
    Look,    // Read 이벤트
    Search,  // Search 이벤트
    Talk,    // NPC 대화
    Action,  // Action 이벤트
    Open,    // Open 이벤트 (문 열기 등)
}

/// 포커스 하이라이트 마커
#[derive(Component)]
pub struct FocusHighlight;

/// 포커스 캐시 (타겟 변경 감지 및 재평가 최적화)
#[derive(Resource, Default)]
pub struct FocusCache {
    pub last_target: Option<(u32, u32)>,
    pub focus_type: FocusType,
    pub event_id: Option<i32>,
    pub npc_id: Option<u32>,
}
