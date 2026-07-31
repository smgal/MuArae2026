//! 플레이어 이동: 원본 UPlayer.Move(dx,dy) — 이동 가능할 때만 위치 갱신 (바운스 없음).

use crate::components::{Direction, Player, TilePosition};
use crate::core::PLAYER_MOVE_SPEED;
use crate::resources::map_data::MapData;
use crate::systems::collision::{check_moveable_rect_with_npcs, world_to_tile};
use bevy::prelude::*;
use std::collections::HashSet;

pub fn player_input_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    map_data: Res<MapData>,
    mut query: Query<(
        &mut Transform,
        &mut TilePosition,
        &mut Direction,
        &mut crate::components::InputDirection,
        &mut Player,
    )>,
    npc_query: Query<&TilePosition, (With<crate::components::Npc>, Without<Player>)>,
    _time: Res<Time>,
) {
    // Collect NPC positions for collision
    let npc_positions: HashSet<(u32, u32)> = npc_query.iter().map(|pos| (pos.x, pos.y)).collect();

    for (mut transform, mut tile_pos, mut direction, mut input_direction, _) in query.iter_mut() {
        let mut move_direction = Vec2::ZERO;
        let mut has_input = false;

        // Reset input direction for this frame if we are going to calculate it fresh?
        // Actually, we want to capture the "pressed" state.
        // Let's calculate the raw input vector.
        let mut raw_input = Vec2::ZERO;

        if keyboard_input.pressed(KeyCode::ArrowUp) {
            move_direction.y += 1.0;
            raw_input.y += 1.0;
            has_input = true;
        }
        if keyboard_input.pressed(KeyCode::ArrowDown) {
            move_direction.y -= 1.0;
            raw_input.y -= 1.0;
            has_input = true;
        }
        if keyboard_input.pressed(KeyCode::ArrowLeft) {
            move_direction.x -= 1.0;
            raw_input.x -= 1.0;
            has_input = true;
        }
        if keyboard_input.pressed(KeyCode::ArrowRight) {
            move_direction.x += 1.0;
            raw_input.x += 1.0;
            has_input = true;
        }

        if has_input {
            // Store raw input vector (e.g., (1, 1) for diagonal)
            input_direction.0 = raw_input;
        }

        if move_direction.length() <= 0.0 {
            continue;
        }

        // FixedUpdate ensures consistent step.
        // Speed 120 * (1/60) = 2.0 pixels per frame exactly.

        // Use fixed timestep for deterministic movement
        let dt = crate::core::config::FIXED_TIMESTEP;

        let movement = if move_direction.length() > 0.0 {
            move_direction.normalize() * PLAYER_MOVE_SPEED * dt
        } else {
            Vec2::ZERO
        };

        // Sliding Logic with direct integer steps (guaranteed by FixedUpdate + 120 speed)
        let mut final_x = transform.translation.x;
        let mut final_y = transform.translation.y;

        // Try X movement
        if movement.x != 0.0 {
            let next_x_pos = Vec2::new(final_x + movement.x, final_y);
            if check_moveable_rect_with_npcs(next_x_pos, &map_data, &npc_positions) {
                final_x += movement.x;
            }
        }

        // Try Y movement
        if movement.y != 0.0 {
            let next_y_pos = Vec2::new(final_x, final_y + movement.y);
            if check_moveable_rect_with_npcs(next_y_pos, &map_data, &npc_positions) {
                final_y += movement.y;
            }
        }

        // 실제 이동량을 먼저 계산한다. 충돌로 제자리에 머문 경우 Transform을 다시
        // 대입하지 않아 그림자 등 Changed<Transform> 소비자를 불필요하게 깨우지 않는다.
        let old_x = transform.translation.x;
        let old_y = transform.translation.y;
        let dx = final_x - old_x;
        let dy = final_y - old_y;

        if dx == 0.0 && dy == 0.0 {
            continue;
        }

        transform.translation.x = final_x;
        transform.translation.y = final_y;

        // Update Direction based on actual movement
        if dx.abs() > dy.abs() {
            *direction = if dx > 0.0 {
                Direction::Right
            } else {
                Direction::Left
            };
        } else if dy.abs() > 0.0 {
            *direction = if dy > 0.0 {
                Direction::Up
            } else {
                Direction::Down
            };
        }
        // If no movement, Direction stays the same (last movement direction)

        // Update Tile Position only if changed
        let (next_tx, next_ty) = world_to_tile(transform.translation.truncate(), map_data.height);
        if tile_pos.x != next_tx || tile_pos.y != next_ty {
            tile_pos.x = next_tx;
            tile_pos.y = next_ty;
        }
    }
}
