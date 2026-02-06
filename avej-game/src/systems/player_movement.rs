//! 플레이어 이동: 원본 UPlayer.Move(dx,dy) — 이동 가능할 때만 위치 갱신 (바운스 없음).

use bevy::prelude::*;
use crate::components::{Player, TilePosition, Direction};
use crate::core::constants::PLAYER_MOVE_SPEED;
use crate::resources::map_data::MapData;
use std::collections::HashSet;
use crate::systems::collision::{check_moveable_rect_with_npcs, world_to_tile};

pub fn player_input_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    map_data: Res<MapData>,
    mut query: Query<(&mut Transform, &mut TilePosition, &mut Direction), With<Player>>,
    npc_query: Query<&TilePosition, (With<crate::components::Npc>, Without<Player>)>,
    time: Res<Time>,
) {
    // Collect NPC positions for collision
    let npc_positions: HashSet<(u32, u32)> = npc_query.iter()
        .map(|pos| (pos.x, pos.y))
        .collect();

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
        
        // Sliding Logic: Check X and Y independently
        let mut final_x = transform.translation.x;
        let mut final_y = transform.translation.y;
        
        // Try X movement
        if movement.x != 0.0 {
            let next_x_pos = Vec2::new(final_x + movement.x, final_y);
            if check_moveable_rect_with_npcs(next_x_pos, &map_data, &npc_positions) {
                final_x += movement.x;
            }
        }
        
        // Try Y movement (independent check from current position to allowing sliding)
        // If we want "slide against wall", we theoretically check Y from the *new* X?
        // But if X failed, we check from old X.
        // So we just check from (final_x, final_y + movement.y).
        if movement.y != 0.0 {
            let next_y_pos = Vec2::new(final_x, final_y + movement.y);
            if check_moveable_rect_with_npcs(next_y_pos, &map_data, &npc_positions) {
                final_y += movement.y;
            }
        }

        // Apply final position
        transform.translation.x = final_x;
        transform.translation.y = final_y;
        
        // Update Tile Position
        let (next_tx, next_ty) = world_to_tile(transform.translation.truncate(), map_data.height);
        tile_pos.x = next_tx;
        tile_pos.y = next_ty;
    }
}
