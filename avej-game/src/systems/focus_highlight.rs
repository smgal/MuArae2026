use crate::components::{FocusHighlight, FocusTarget, FocusType};
use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
use crate::resources::MapData;
use bevy::prelude::*;

/// 포커스 하이라이트 렌더링 시스템
pub fn focus_highlight_system(
    mut commands: Commands,
    focus_query: Query<&FocusTarget>,
    highlight_query: Query<Entity, With<FocusHighlight>>,
    map_data: Res<MapData>,
    screen_color: Res<crate::resources::screen_color::ScreenColorMask>,
) {
    // 기존 하이라이트 제거
    for entity in highlight_query.iter() {
        commands.entity(entity).despawn();
    }

    // 새 하이라이트 생성
    let Ok(focus) = focus_query.single() else {
        return;
    };

    if focus.focus_type == FocusType::None {
        return;
    }

    // 색상 결정 (시스템 테마 팔레트 사용)
    let palette = &screen_color.palette;
    let color = match focus.focus_type {
        FocusType::Look | FocusType::Action | FocusType::Open => palette.focus_look,
        FocusType::Search => palette.focus_search,
        FocusType::Talk => palette.focus_talk,
        FocusType::None => return,
        // Enemy 타입이 추가된다면: FocusType::Enemy => palette.focus_enemy,
    };

    // 타일 월드 좌표 계산 (타일 중심, Y축 반전)
    // 타일 좌표는 Y가 증가하면 아래로, 월드 좌표는 Y가 증가하면 위로
    let world_x = focus.tile_x as f32 * TILE_WIDTH + TILE_WIDTH / 2.0;
    let world_y = (map_data.height - focus.tile_y - 1) as f32 * TILE_HEIGHT + TILE_HEIGHT / 2.0; // Y-flip for rendering

    // 사각형 테두리 메쉬 생성 (4개의 선)
    create_outline_highlight(
        &mut commands,
        world_x,
        world_y,
        TILE_WIDTH,
        TILE_HEIGHT,
        color,
    );
}

/// 테두리 하이라이트 생성
fn create_outline_highlight(
    commands: &mut Commands,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: Color,
) {
    let line_width = 2.0;
    let half_w = width / 2.0;
    let half_h = height / 2.0;
    let inset = line_width / 2.0;

    // 4개의 선으로 테두리 구성 (타일 안쪽으로 들여서 그림)
    let lines = [
        // Top
        (x, y + half_h - inset, width, line_width),
        // Bottom
        (x, y - half_h + inset, width, line_width),
        // Left
        (x - half_w + inset, y, line_width, height),
        // Right
        (x + half_w - inset, y, line_width, height),
    ];

    for (lx, ly, lw, lh) in lines {
        commands.spawn((
            Sprite {
                color,
                custom_size: Some(Vec2::new(lw, lh)),
                ..default()
            },
            Transform::from_translation(Vec3::new(lx, ly, 1.0)), // Top layer
            FocusHighlight,
        ));
    }
}
