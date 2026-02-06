use bevy::prelude::*;

/// 포커스 타겟 컴포넌트
#[derive(Component)]
pub struct FocusTarget {
    pub tile_x: u32,
    pub tile_y: u32,
    pub focus_type: FocusType,
}

/// 포커스 타입
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusType {
    None,
    Look,    // Read events (etRead)
    Search,  // Search events (etSearch)
    Talk,    // NPCs
}

/// 포커스 하이라이트 마커
#[derive(Component)]
pub struct FocusHighlight;
