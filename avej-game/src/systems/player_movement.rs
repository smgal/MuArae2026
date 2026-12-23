//! 플레이어 이동: 원본 UPlayer.Move(dx,dy) — 이동 가능할 때만 위치 갱신 (바운스 없음).

use crate::components::{Direction, Player, TilePosition};
use crate::core::PLAYER_MOVE_SPEED;
use crate::resources::map_data::MapData;
use crate::systems::collision::{check_moveable_rect_with_npc_escape, world_to_tile};
use bevy::prelude::*;
use std::collections::HashSet;

pub fn player_input_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mobile: Res<crate::ui::mobile::MobileInput>,
    map_data: Res<MapData>,
    mut query: Query<(
        &mut Transform,
        &mut TilePosition,
        &mut Direction,
        &mut crate::components::InputDirection,
        &mut Player,
    )>,
    npc_query: Query<&TilePosition, (With<crate::components::Npc>, Without<Player>)>,
    editor: Option<Res<crate::systems::map_editor::MapEditorState>>,
    _time: Res<Time>,
) {
    let noclip = editor.is_some_and(|e| e.active && e.noclip);
    // Collect NPC positions for collision
    let npc_positions: HashSet<(u32, u32)> = npc_query.iter().map(|pos| (pos.x, pos.y)).collect();

    for (mut transform, mut tile_pos, mut direction, mut input_direction, mut player) in
        query.iter_mut()
    {
        let mut move_direction = mobile.movement;
        let mut has_input = move_direction != Vec2::ZERO;

        // Reset input direction for this frame if we are going to calculate it fresh?
        // Actually, we want to capture the "pressed" state.
        // Let's calculate the raw input vector.
        let mut raw_input = move_direction;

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
            player.movement_accumulator = Vec2::ZERO;
            continue;
        }

        // FixedUpdate ensures consistent step.
        // Speed 120 * (1/60) = 2.0 pixels per frame exactly.
        // 2400 A.D. 고속 슬라이드워크(≫/∧) 위에서는 1.65배 가속 이동 (정수 픽셀 누적 유지).
        let dt = crate::core::config::FIXED_TIMESTEP;
        let on_slidewalk = map_data.get_tile(tile_pos.x, tile_pos.y).is_some_and(|t| {
            matches!(
                t,
                crate::core::tiles::CITY_SLIDEWALK_H | crate::core::tiles::CITY_SLIDEWALK_V
            )
        });
        let speed = if on_slidewalk {
            PLAYER_MOVE_SPEED * 1.65
        } else {
            PLAYER_MOVE_SPEED
        };
        let delta = move_direction.normalize() * speed * dt;
        player.movement_accumulator += delta;

        let step_x = player.movement_accumulator.x.trunc();
        let step_y = player.movement_accumulator.y.trunc();
        player.movement_accumulator.x -= step_x;
        player.movement_accumulator.y -= step_y;

        if step_x == 0.0 && step_y == 0.0 {
            continue;
        }

        // Sliding Logic with integer pixel steps
        let mut final_x = transform.translation.x.round();
        let mut final_y = transform.translation.y.round();

        // Try X movement (편집기 벽 통과 ON이면 맵 경계 안에서 자유 이동)
        if step_x != 0.0 {
            let cur_pos = Vec2::new(final_x, final_y);
            let next_x_pos = Vec2::new(final_x + step_x, final_y);
            let max_x = map_data.width as f32 * crate::core::config::TILE_WIDTH - 14.0;
            if noclip {
                if next_x_pos.x >= 14.0 && next_x_pos.x <= max_x {
                    final_x += step_x;
                }
            } else if check_moveable_rect_with_npc_escape(
                cur_pos,
                next_x_pos,
                &map_data,
                &npc_positions,
            ) {
                final_x += step_x;
            }
        }

        // Try Y movement (편집기 벽 통과 ON이면 맵 경계 안에서 자유 이동)
        if step_y != 0.0 {
            let cur_pos = Vec2::new(final_x, final_y);
            let next_y_pos = Vec2::new(final_x, final_y + step_y);
            let max_y = map_data.height as f32 * crate::core::config::TILE_HEIGHT - 16.0;
            if noclip {
                if next_y_pos.y >= 16.0 && next_y_pos.y <= max_y {
                    final_y += step_y;
                }
            } else if check_moveable_rect_with_npc_escape(
                cur_pos,
                next_y_pos,
                &map_data,
                &npc_positions,
            ) {
                final_y += step_y;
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
