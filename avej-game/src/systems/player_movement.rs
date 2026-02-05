//! 플레이어 이동: 원본 UPlayer.Move(dx,dy) — 이동 가능할 때만 위치 갱신 (바운스 없음).

use bevy::prelude::*;
use crate::components::{Player, TilePosition, Direction};
use crate::core::constants::PLAYER_MOVE_SPEED;
use crate::resources::map_data::MapData;
use crate::systems::collision::{check_moveable_rect, world_to_tile};

pub fn player_input_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    map_data: Res<MapData>,
    mut query: Query<(&mut Transform, &mut TilePosition, &mut Direction), With<Player>>,
    time: Res<Time>,
) {
    for (mut transform, mut tile_pos, mut direction) in query.iter_mut() {
        let mut move_direction = Vec2::ZERO;

        if keyboard_input.pressed(KeyCode::ArrowUp) {
            move_direction.y += 1.0;
            *direction = Direction::Up;
        }
        if keyboard_input.pressed(KeyCode::ArrowDown) {
            move_direction.y -= 1.0;
            *direction = Direction::Down;
        }
        if keyboard_input.pressed(KeyCode::ArrowLeft) {
            move_direction.x -= 1.0;
            *direction = Direction::Left;
        }
        if keyboard_input.pressed(KeyCode::ArrowRight) {
            move_direction.x += 1.0;
            *direction = Direction::Right;
        }

        if move_direction.length() <= 0.0 {
            continue;
        }

        let normalized = move_direction.normalize();
        let movement = normalized * PLAYER_MOVE_SPEED * time.delta_secs();
        let next_world = Vec2::new(
            transform.translation.x + movement.x,
            transform.translation.y + movement.y,
        );
        let (next_tx, next_ty) = world_to_tile(next_world, map_data.height);

        if check_moveable_rect(next_world, &map_data) {
            transform.translation.x = next_world.x;
            transform.translation.y = next_world.y;
            tile_pos.x = next_tx;
            tile_pos.y = next_ty;
        }
    }
}
