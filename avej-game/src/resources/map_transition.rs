use bevy::prelude::*;

/// 맵 전환 관리 리소스
#[derive(Resource, Default, Debug)]
pub struct MapTransition {
    /// 전환할 맵 ID (Some일 경우 전환 트리거됨)
    pub target_map_id: Option<u32>,
    /// 플레이어 시작 위치 (타일 좌표, None이면 맵 기본값)
    pub target_position: Option<(u32, u32)>,
}

impl MapTransition {
    /// 맵 전환 예약
    pub fn schedule(&mut self, map_id: u32, pos: Option<(u32, u32)>) {
        self.target_map_id = Some(map_id);
        self.target_position = pos;
        eprintln!(
            "[MapTransition] 맵 전환 예약: ID={}, 위치={:?}",
            map_id, pos
        );
    }
}
