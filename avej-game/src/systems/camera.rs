use crate::components::Player;
use bevy::prelude::*;

/// 카메라가 플레이어를 추적하는 시스템
pub fn camera_follow_player_system(
    player_query: Query<&Transform, (With<Player>, Without<crate::components::MainCamera>)>,
    mut camera_query: Query<&mut Transform, (With<crate::components::MainCamera>, Without<Player>)>,
) {
    // 플레이어 위치 가져오기
    if let Some(player_transform) = player_query.iter().next() {
        for mut camera_transform in camera_query.iter_mut() {
            // 카메라를 플레이어 위치로 이동 (스무스 추적은 향후 구현)
            camera_transform.translation.x = player_transform.translation.x;
            camera_transform.translation.y = player_transform.translation.y;
        }
    }
}
