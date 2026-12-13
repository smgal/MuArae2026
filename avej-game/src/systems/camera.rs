use crate::components::Player;
use bevy::prelude::*;

/// 카메라가 플레이어를 추적하는 시스템 (정수 픽셀 스냅으로 pixel-exact 렌더링 보장)
pub fn camera_follow_player_system(
    player_query: Query<&Transform, (With<Player>, Without<crate::components::MainCamera>)>,
    mut camera_query: Query<&mut Transform, (With<crate::components::MainCamera>, Without<Player>)>,
) {
    if let Some(player_transform) = player_query.iter().next() {
        let snap_x = player_transform.translation.x.round();
        let snap_y = player_transform.translation.y.round();
        for mut camera_transform in camera_query.iter_mut() {
            if camera_transform.translation.x != snap_x {
                camera_transform.translation.x = snap_x;
            }
            if camera_transform.translation.y != snap_y {
                camera_transform.translation.y = snap_y;
            }
        }
    }
}
