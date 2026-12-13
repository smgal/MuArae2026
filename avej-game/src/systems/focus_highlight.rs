use crate::components::{FocusHighlight, FocusTarget, FocusType, Player, TilePosition};
use crate::core::config::{TILE_HEIGHT, TILE_WIDTH, UI_FONT_PATH, UI_FONT_SIZE};
use crate::resources::{MapData, ScreenColorMask};
use bevy::prelude::*;

/// 포커스 하이라이트 렌더링 시스템
/// - 타일 네 모서리에 7px L자 코너 브래킷
/// - 은은한 반투명 하이라이트 채움
/// - 포커스 타일 바로 위 월드 공간 16px DungGeunMo 라벨 태그
pub fn focus_highlight_system(
    mut commands: Commands,
    focus_query: Query<&FocusTarget>,
    player_query: Query<&TilePosition, With<Player>>,
    highlight_query: Query<Entity, With<FocusHighlight>>,
    map_data: Res<MapData>,
    screen_color: Res<ScreenColorMask>,
    asset_server: Res<AssetServer>,
) {
    for entity in highlight_query.iter() {
        commands.entity(entity).despawn();
    }

    let Ok(focus) = focus_query.single() else {
        return;
    };

    if focus.focus_type == FocusType::None {
        return;
    }

    let palette = &screen_color.palette;
    let bracket_color = match focus.focus_type {
        FocusType::Look | FocusType::Action | FocusType::Open => palette.focus_accent,
        FocusType::Search => palette.focus_search,
        FocusType::Talk => palette.focus_talk,
        FocusType::None => return,
    };

    let world_x = focus.tile_x as f32 * TILE_WIDTH + TILE_WIDTH / 2.0;
    let world_y = (map_data.height - focus.tile_y - 1) as f32 * TILE_HEIGHT + TILE_HEIGHT / 2.0;

    // 1. 반투명 내부 채움
    let fill_color = bracket_color.with_alpha(0.18);
    commands.spawn((
        Sprite {
            color: fill_color,
            custom_size: Some(Vec2::new(TILE_WIDTH, TILE_HEIGHT)),
            ..default()
        },
        Transform::from_translation(Vec3::new(world_x, world_y, 1.05)),
        FocusHighlight,
    ));

    // 2. 4개 코너 L자 브래킷 (각 모서리 7px × 2px)
    let thick = 2.0;
    let arm = 7.0;
    let hw = TILE_WIDTH / 2.0 + 1.0;
    let hh = TILE_HEIGHT / 2.0 + 1.0;

    let segments = [
        // Top-Left
        (world_x - hw + arm / 2.0, world_y + hh, arm, thick),
        (world_x - hw, world_y + hh - arm / 2.0, thick, arm),
        // Top-Right
        (world_x + hw - arm / 2.0, world_y + hh, arm, thick),
        (world_x + hw, world_y + hh - arm / 2.0, thick, arm),
        // Bottom-Left
        (world_x - hw + arm / 2.0, world_y - hh, arm, thick),
        (world_x - hw, world_y - hh + arm / 2.0, thick, arm),
        // Bottom-Right
        (world_x + hw - arm / 2.0, world_y - hh, arm, thick),
        (world_x + hw, world_y - hh + arm / 2.0, thick, arm),
    ];

    for (lx, ly, lw, lh) in segments {
        commands.spawn((
            Sprite {
                color: bracket_color,
                custom_size: Some(Vec2::new(lw, lh)),
                ..default()
            },
            Transform::from_translation(Vec3::new(lx, ly, 1.1)),
            FocusHighlight,
        ));
    }

    // 3. 월드 공간 16px DungGeunMo 포커스 태그
    if !focus.label.is_empty() {
        let font_handle = asset_server.load(UI_FONT_PATH);
        let char_units: f32 = focus
            .label
            .chars()
            .map(|c| if c.is_ascii() { 8.0 } else { 16.0 })
            .sum();
        let box_w = char_units + 14.0;
        let box_h = 22.0;
        // 포커스 대상이 주인공보다 아래쪽(tile_y > player.y)에 있으면 주인공을 가리지 않도록 태그를 아래쪽에 배치
        let place_below = player_query
            .iter()
            .next()
            .is_some_and(|p| focus.tile_y > p.y);
        let tag_y = if place_below {
            world_y - hh - box_h / 2.0 - 4.0
        } else {
            world_y + hh + box_h / 2.0 + 4.0
        };

        // 태그 테두리
        commands.spawn((
            Sprite {
                color: bracket_color,
                custom_size: Some(Vec2::new(box_w + 2.0, box_h + 2.0)),
                ..default()
            },
            Transform::from_translation(Vec3::new(world_x, tag_y, 1.15)),
            FocusHighlight,
        ));
        // 태그 배경
        commands.spawn((
            Sprite {
                color: palette.void_bg.with_alpha(0.94),
                custom_size: Some(Vec2::new(box_w, box_h)),
                ..default()
            },
            Transform::from_translation(Vec3::new(world_x, tag_y, 1.16)),
            FocusHighlight,
        ));
        // 태그 텍스트 (16px 고정)
        commands.spawn((
            Text2d::new(focus.label.clone()),
            TextFont {
                font: font_handle,
                font_size: UI_FONT_SIZE,
                ..default()
            },
            TextColor(bracket_color),
            Transform::from_translation(Vec3::new(world_x, tag_y, 1.18)),
            FocusHighlight,
        ));
    }
}
