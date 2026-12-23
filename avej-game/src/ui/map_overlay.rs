//! `[F10]` 도시 전체 지도 / 현재 위치 확대 지도 오버레이 (단색 CRT 픽셀 맵)
//!
//! - `[F10]` : 지도 오버레이 열기 / 닫기 (언제든 탐색 중 토글, `[Esc]`로도 닫기)
//! - `[Tab]` / `[V]` 또는 상단 버튼 : `전체 지도 (256×256)` ↔ `현재 위치 확대 (64×64)` 즉시 전환
//! - 모든 UI 텍스트는 `DungGeunMo.ttf` 16px 고정 및 활성 4종 단색 CRT 팔레트를 준수한다.

use crate::components::{Npc, NpcPatrol, Player, TilePosition};
use crate::core::config::UI_FONT_PATH;
use crate::core::game_state::GameState;
use crate::core::theme::ThemePalette;
use crate::core::tiles::{
    is_door_tile, is_moveable_tile, is_sf_object_tile, CITY_ELEVATOR_DOOR, CITY_FENCE,
    CITY_GATE_CLOSE, CITY_ROAD, CITY_SEWER_GRATE, CITY_SLIDEWALK_H, CITY_SLIDEWALK_V,
    SF_HATCH_CLOSE,
};
use crate::resources::{MapData, ScreenColorMask};
use crate::ui::layout::fixed_font;
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

const MAP_TEX_SIZE: u32 = 256;
const ZOOM_TILES: i32 = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MapOverlayMode {
    #[default]
    CenteredZoom,
    FullMap,
}

impl MapOverlayMode {
    pub fn toggle(self) -> Self {
        match self {
            MapOverlayMode::CenteredZoom => MapOverlayMode::FullMap,
            MapOverlayMode::FullMap => MapOverlayMode::CenteredZoom,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            MapOverlayMode::CenteredZoom => "현재 위치 확대 (64×64)",
            MapOverlayMode::FullMap => "전체 지도",
        }
    }
}

#[derive(Resource, Default)]
pub struct MapOverlayState {
    pub open: bool,
    pub mode: MapOverlayMode,
    pub tex_handle: Option<Handle<Image>>,
    pub last_render_key: Option<(u32, u32, u32, MapOverlayMode)>,
    pub ui_dirty: bool,
}

#[derive(Component)]
pub struct MapOverlayRoot;

#[derive(Component)]
pub struct MapOverlayHeaderText;

#[derive(Component, Clone, Copy)]
pub enum MapOverlayBtn {
    ToggleMode,
    Close,
}

fn color_to_rgba8(c: Color, scale: f32) -> [u8; 4] {
    let s = c.to_srgba();
    [
        ((s.red * scale).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((s.green * scale).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((s.blue * scale).clamp(0.0, 1.0) * 255.0).round() as u8,
        255,
    ]
}

fn blend_rgba(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] {
    let inv = 1.0 - t;
    [
        (a[0] as f32 * inv + b[0] as f32 * t).round() as u8,
        (a[1] as f32 * inv + b[1] as f32 * t).round() as u8,
        (a[2] as f32 * inv + b[2] as f32 * t).round() as u8,
        255,
    ]
}

fn tile_map_color(tile_id: u32, pal: &ThemePalette) -> [u8; 4] {
    let bg = color_to_rgba8(pal.void_bg, 1.0);
    let wall = color_to_rgba8(pal.primary, 0.92);
    let mid = color_to_rgba8(pal.primary_mid, 0.78);
    let dim = color_to_rgba8(pal.primary_dim, 0.55);
    let accent = color_to_rgba8(pal.focus_accent, 1.0);
    let kw = color_to_rgba8(pal.text_keyword, 0.95);

    match tile_id {
        0 => bg,
        // 수직 연결(계단·승강기·해치·하수 맨홀) -> 밝은 강조색
        14..=17 | CITY_ELEVATOR_DOOR | SF_HATCH_CLOSE | CITY_SEWER_GRATE => accent,
        // 검문 게이트 & 철망 펜스 -> 키워드/강조 톤
        CITY_GATE_CLOSE => accent,
        CITY_FENCE => blend_rgba(bg, accent, 0.65),
        // 고속 슬라이드워크 -> 뚜렷한 중간 밝기
        CITY_SLIDEWALK_H | CITY_SLIDEWALK_V => mid,
        // 아스팔트 도로 -> 어두운 차선
        CITY_ROAD => blend_rgba(bg, dim, 0.45),
        // 문 / 창문
        t if is_door_tile(t) => kw,
        44 => blend_rgba(bg, wall, 0.55),
        // 가구/오브젝트
        t if (54..=76).contains(&t) || is_sf_object_tile(t) => blend_rgba(bg, mid, 0.6),
        // 이동 가능 바닥 (보도·실내·공원·로비)
        t if is_moveable_tile(t) => blend_rgba(bg, dim, 0.25),
        // 건물 외벽 / 내벽
        _ => wall,
    }
}

fn put_px(buf: &mut [u8], x: i32, y: i32, rgba: [u8; 4]) {
    if x < 0 || y < 0 || x >= MAP_TEX_SIZE as i32 || y >= MAP_TEX_SIZE as i32 {
        return;
    }
    let idx = (y as usize * MAP_TEX_SIZE as usize + x as usize) * 4;
    buf[idx..idx + 4].copy_from_slice(&rgba);
}

fn fill_px_rect(buf: &mut [u8], x0: i32, y0: i32, w: i32, h: i32, rgba: [u8; 4]) {
    for dy in 0..h {
        for dx in 0..w {
            put_px(buf, x0 + dx, y0 + dy, rgba);
        }
    }
}

/// 현재 맵 데이터·플레이어·NPC 위치를 256×256 단색 픽셀 버퍼로 렌더링
pub fn rasterize_map_rgba(
    map_data: &MapData,
    player_tile: (u32, u32),
    npcs: &[(u32, u32, bool)], // (x, y, is_android)
    mode: MapOverlayMode,
    pal: &ThemePalette,
) -> Vec<u8> {
    let bg = color_to_rgba8(pal.void_bg, 1.0);
    let accent = color_to_rgba8(pal.focus_accent, 1.0);
    let primary = color_to_rgba8(pal.primary, 1.0);
    let white = [255, 255, 255, 255];

    let mut buf = vec![0u8; (MAP_TEX_SIZE * MAP_TEX_SIZE * 4) as usize];
    for chunk in buf.chunks_exact_mut(4) {
        chunk.copy_from_slice(&bg);
    }

    if map_data.width == 0 || map_data.height == 0 {
        return buf;
    }

    match mode {
        MapOverlayMode::FullMap => {
            let max_dim = map_data.width.max(map_data.height).max(1);
            let scale = (MAP_TEX_SIZE / max_dim).clamp(1, 16) as i32;
            let draw_w = map_data.width as i32 * scale;
            let draw_h = map_data.height as i32 * scale;
            let off_x = (MAP_TEX_SIZE as i32 - draw_w) / 2;
            let off_y = (MAP_TEX_SIZE as i32 - draw_h) / 2;

            for y in 0..map_data.height {
                for x in 0..map_data.width {
                    let tid = map_data.get_tile(x, y).unwrap_or(0);
                    let col = tile_map_color(tid, pal);
                    fill_px_rect(
                        &mut buf,
                        off_x + x as i32 * scale,
                        off_y + y as i32 * scale,
                        scale,
                        scale,
                        col,
                    );
                }
            }

            // 수직 이동(계단·승강기·해치·맨홀) 3×3 강조점 (대도시 전체 지도에서 식별성 향상)
            if scale <= 2 {
                for y in 0..map_data.height {
                    for x in 0..map_data.width {
                        let tid = map_data.get_tile(x, y).unwrap_or(0);
                        if matches!(
                            tid,
                            14..=17 | CITY_ELEVATOR_DOOR | SF_HATCH_CLOSE | CITY_SEWER_GRATE
                        ) {
                            let cx = off_x + x as i32 * scale + scale / 2;
                            let cy = off_y + y as i32 * scale + scale / 2;
                            fill_px_rect(&mut buf, cx - 1, cy - 1, 3, 3, accent);
                        }
                    }
                }
            }

            // NPC 표시
            for &(nx, ny, is_android) in npcs {
                let col = if is_android { accent } else { primary };
                let cx = off_x + nx as i32 * scale + scale / 2;
                let cy = off_y + ny as i32 * scale + scale / 2;
                put_px(&mut buf, cx, cy, col);
            }

            // 플레이어 주변 64×64 확대 영역 가이드 점선 프레임 (대형 맵일 때)
            let px_c = off_x + player_tile.0 as i32 * scale + scale / 2;
            let py_c = off_y + player_tile.1 as i32 * scale + scale / 2;
            if map_data.width > ZOOM_TILES as u32 || map_data.height > ZOOM_TILES as u32 {
                let half = (ZOOM_TILES / 2) * scale;
                let frame_col = blend_rgba(bg, accent, 0.65);
                for d in (-half..=half).step_by(2) {
                    put_px(&mut buf, px_c + d, py_c - half, frame_col);
                    put_px(&mut buf, px_c + d, py_c + half, frame_col);
                    put_px(&mut buf, px_c - half, py_c + d, frame_col);
                    put_px(&mut buf, px_c + half, py_c + d, frame_col);
                }
            }

            // 플레이어 십자(+) 마커
            for d in -4..=4 {
                put_px(&mut buf, px_c + d, py_c, accent);
                put_px(&mut buf, px_c, py_c + d, accent);
            }
            fill_px_rect(&mut buf, px_c - 1, py_c - 1, 3, 3, white);
        }
        MapOverlayMode::CenteredZoom => {
            // 64×64 타일 창 -> 1타일 = 4×4px (256×256 버퍼, 2배 확대 512×512 표시)
            let cell = (MAP_TEX_SIZE as i32) / ZOOM_TILES; // 4px
            let half = ZOOM_TILES / 2;
            let min_x = player_tile.0 as i32 - half;
            let min_y = player_tile.1 as i32 - half;

            for gy in 0..ZOOM_TILES {
                let ty = min_y + gy;
                for gx in 0..ZOOM_TILES {
                    let tx = min_x + gx;
                    if tx < 0
                        || ty < 0
                        || tx >= map_data.width as i32
                        || ty >= map_data.height as i32
                    {
                        continue;
                    }
                    let tid = map_data.get_tile(tx as u32, ty as u32).unwrap_or(0);
                    let col = tile_map_color(tid, pal);
                    let px = gx * cell;
                    let py = gy * cell;

                    if (54..=76).contains(&tid) || is_sf_object_tile(tid) {
                        // 가구는 바닥 위에 2×2 중앙 점으로 그려 실내 통로와 뚜렷이 구분
                        let floor_c = blend_rgba(bg, color_to_rgba8(pal.primary_dim, 0.55), 0.25);
                        fill_px_rect(&mut buf, px, py, cell, cell, floor_c);
                        fill_px_rect(&mut buf, px + 1, py + 1, 2, 2, col);
                    } else if is_door_tile(tid) {
                        fill_px_rect(&mut buf, px, py, cell, cell, bg);
                        fill_px_rect(&mut buf, px + 1, py, 2, cell, col);
                        fill_px_rect(&mut buf, px, py + 1, cell, 2, col);
                    } else {
                        fill_px_rect(&mut buf, px, py, cell, cell, col);
                    }
                }
            }

            // NPC 표시 (확대 모드: 2×2 마커)
            for &(nx, ny, is_android) in npcs {
                let gx = nx as i32 - min_x;
                let gy = ny as i32 - min_y;
                if (0..ZOOM_TILES).contains(&gx) && (0..ZOOM_TILES).contains(&gy) {
                    let col = if is_android { accent } else { primary };
                    fill_px_rect(&mut buf, gx * cell + 1, gy * cell + 1, 2, 2, col);
                }
            }

            // 중앙 플레이어 마커 (강조 십자 + 흰색 중심)
            let cx = half * cell + 2;
            let cy = half * cell + 2;
            for d in -5..=5 {
                put_px(&mut buf, cx + d, cy, accent);
                put_px(&mut buf, cx, cy + d, accent);
            }
            fill_px_rect(&mut buf, cx - 1, cy - 1, 3, 3, white);
        }
    }

    buf
}

/// `[F10]` 지도 오버레이 토글·모드 전환·실시간 픽셀 텍스처 갱신 시스템
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn map_overlay_system(
    mut commands: Commands,
    state: Res<State<GameState>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut overlay: ResMut<MapOverlayState>,
    map_data: Res<MapData>,
    screen_color: Res<ScreenColorMask>,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
    player_q: Query<&TilePosition, With<Player>>,
    npc_q: Query<(&TilePosition, Option<&NpcPatrol>), With<Npc>>,
    root_q: Query<Entity, With<MapOverlayRoot>>,
    mut header_q: Query<&mut Text, With<MapOverlayHeaderText>>,
    btn_q: Query<(&Interaction, &MapOverlayBtn), Changed<Interaction>>,
    mobile: Res<crate::ui::mobile::MobileLayout>,
) {
    // 타이틀 화면 등 Exploring 외 상태에서는 자동 닫힘
    if *state.get() != GameState::Exploring {
        if overlay.open {
            overlay.open = false;
            for e in root_q.iter() {
                commands.entity(e).despawn();
            }
        }
        return;
    }

    // 1. 핫키 처리: [F10] 열기/닫기, 열린 상태에서 [Esc] 닫기, [Tab]/[V] 전체↔확대 전환
    if keyboard.just_pressed(KeyCode::F10) {
        overlay.open = !overlay.open;
        overlay.ui_dirty = true;
        overlay.last_render_key = None;
    } else if overlay.open && keyboard.just_pressed(KeyCode::Escape) {
        overlay.open = false;
        overlay.ui_dirty = true;
    } else if overlay.open
        && (keyboard.just_pressed(KeyCode::Tab) || keyboard.just_pressed(KeyCode::KeyV))
    {
        overlay.mode = overlay.mode.toggle();
        overlay.ui_dirty = true;
        overlay.last_render_key = None;
    }

    // 2. 오버레이 버튼 클릭 처리
    for (inter, btn) in btn_q.iter() {
        if *inter == Interaction::Pressed {
            match btn {
                MapOverlayBtn::ToggleMode => {
                    overlay.mode = overlay.mode.toggle();
                    overlay.ui_dirty = true;
                    overlay.last_render_key = None;
                }
                MapOverlayBtn::Close => {
                    overlay.open = false;
                    overlay.ui_dirty = true;
                }
            }
        }
    }

    if !overlay.open {
        for e in root_q.iter() {
            commands.entity(e).despawn();
        }
        return;
    }

    let player_tile = player_q
        .iter()
        .next()
        .map(|tp| (tp.x, tp.y))
        .unwrap_or((map_data.width / 2, map_data.height / 2));

    let pal = &screen_color.palette;
    let render_key = (map_data.map_id, player_tile.0, player_tile.1, overlay.mode);
    let need_redraw = overlay.tex_handle.is_none()
        || overlay.last_render_key != Some(render_key)
        || map_data.is_changed()
        || screen_color.is_changed();

    // 3. 256×256 지도 픽셀 텍스처 생성/갱신
    if need_redraw {
        let npcs: Vec<(u32, u32, bool)> = npc_q
            .iter()
            .map(|(tp, pat)| (tp.x, tp.y, pat.is_some_and(|p| p.is_android)))
            .collect();
        let rgba = rasterize_map_rgba(&map_data, player_tile, &npcs, overlay.mode, pal);

        if let Some(handle) = overlay.tex_handle.clone() {
            if let Some(img) = images.get_mut(&handle) {
                img.data = Some(rgba);
            }
        } else {
            let mut img = Image::new(
                Extent3d {
                    width: MAP_TEX_SIZE,
                    height: MAP_TEX_SIZE,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                rgba,
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::default(),
            );
            img.sampler = bevy::image::ImageSampler::nearest();
            overlay.tex_handle = Some(images.add(img));
        }
        overlay.last_render_key = Some(render_key);
    }

    let loc_name = map_data.location_name_at(player_tile.0, player_tile.1);
    let header_str = format!(
        "[F10] {} — {} ({}, {})",
        overlay.mode.label(),
        loc_name,
        player_tile.0,
        player_tile.1
    );

    // 4. UI 모달 스폰 또는 헤더 텍스트 갱신
    let has_root = root_q.iter().next().is_some();
    if has_root && !overlay.ui_dirty && !screen_color.is_changed() {
        for mut txt in header_q.iter_mut() {
            if txt.0 != header_str {
                txt.0 = header_str.clone();
            }
        }
        return;
    }

    for e in root_q.iter() {
        commands.entity(e).despawn();
    }
    overlay.ui_dirty = false;

    let Some(tex_handle) = overlay.tex_handle.clone() else {
        return;
    };
    let font = asset_server.load(UI_FONT_PATH);
    if mobile.active {
        spawn_mobile_map(&mut commands, &font, pal, tex_handle, &header_str, overlay.mode);
        return;
    }
    let toggle_label = match overlay.mode {
        MapOverlayMode::CenteredZoom => "[Tab] 전체 지도",
        MapOverlayMode::FullMap => "[Tab] 현재 위치 확대",
    };

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.72)),
            GlobalZIndex(48),
            MapOverlayRoot,
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Node {
                        padding: UiRect::all(Val::Px(10.0)),
                        row_gap: Val::Px(8.0),
                        border: UiRect::all(Val::Px(2.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(pal.panel_bg),
                    BorderColor::from(pal.border_bright),
                ))
                .with_children(|card| {
                    // 상단 헤더 + 전환/닫기 버튼
                    card.spawn((
                        Node {
                            width: Val::Px(512.0),
                            padding: UiRect::bottom(Val::Px(6.0)),
                            border: UiRect::bottom(Val::Px(1.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                        BorderColor::from(pal.border),
                    ))
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new(header_str),
                            fixed_font(font.clone()),
                            TextColor(pal.focus_accent),
                            MapOverlayHeaderText,
                        ));

                        hdr.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|btns| {
                            btns.spawn((
                                Button,
                                Node {
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(pal.panel_bg_alt),
                                BorderColor::from(pal.primary),
                                MapOverlayBtn::ToggleMode,
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(toggle_label),
                                    fixed_font(font.clone()),
                                    TextColor(pal.primary),
                                ));
                            });

                            btns.spawn((
                                Button,
                                Node {
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(pal.void_bg),
                                BorderColor::from(pal.border),
                                MapOverlayBtn::Close,
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("[Esc] 닫기"),
                                    fixed_font(font.clone()),
                                    TextColor(pal.primary_mid),
                                ));
                            });
                        });
                    });

                    // 중앙 512×512 픽셀-정확 단색 CRT 지도 캔버스
                    card.spawn((
                        Node {
                            width: Val::Px(512.0),
                            height: Val::Px(512.0),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BorderColor::from(pal.border_bright),
                    ))
                    .with_children(|frame| {
                        frame.spawn((
                            Node {
                                width: Val::Px(512.0),
                                height: Val::Px(512.0),
                                ..default()
                            },
                            ImageNode::new(tex_handle),
                        ));
                    });

                    // 하단 4구역 안내 & 범례 (16px 고정)
                    card.spawn(Node {
                        width: Val::Px(512.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(3.0),
                        ..default()
                    })
                    .with_children(|leg| {
                        leg.spawn((
                            Text::new(
                                "[+] 현재위치 · 밝은선: 건물벽 · 중간선: 슬라이드워크 · 강조점: 계단/승강기/맨홀/로봇",
                            ),
                            fixed_font(font.clone()),
                            TextColor(pal.primary_mid),
                        ));
                        if map_data.map_id == 100 {
                            leg.spawn((
                                Text::new(
                                    "NW:정부·감찰청·백탑 | NE:유리장터·호스텔·보관소 | SW:술집·여관·시술소·공장 | SE:주거동·공원",
                                ),
                                fixed_font(font.clone()),
                                TextColor(pal.primary_dim),
                            ));
                        }
                    });
                });
        });
}

fn spawn_mobile_map(commands: &mut Commands, font: &Handle<Font>, pal: &ThemePalette,
    texture: Handle<Image>, header: &str, mode: MapOverlayMode) {
    use crate::ui::input::ButtonAction;
    use crate::ui::mobile::spawn_button;
    commands.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0),
        height: Val::Percent(100.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center,
        ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.84)), GlobalZIndex(48), MapOverlayRoot))
        .with_children(|root| {
            root.spawn((Node { padding: UiRect::all(Val::Px(4.0)), column_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.0)), max_width: Val::Percent(98.0), ..default() },
                BackgroundColor(pal.panel_bg), BorderColor::from(pal.primary)))
                .with_children(|card| {
                    card.spawn((Node { width: Val::Px(256.0), height: Val::Px(256.0), flex_shrink: 0.0, ..default() }, ImageNode::new(texture)));
                    card.spawn(Node { width: Val::Px(236.0), flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0), justify_content: JustifyContent::Center, ..default() })
                        .with_children(|info| {
                            info.spawn((Text::new(header), fixed_font(font.clone()), TextColor(pal.focus_accent), MapOverlayHeaderText));
                            info.spawn((Text::new("[+] 현재 위치\n밝은선: 건물벽 · 강조점: 출입구"), fixed_font(font.clone()), TextColor(pal.primary_mid)));
                            for (label, action) in [(if mode == MapOverlayMode::FullMap { "현재 위치 확대" } else { "전체 지도" }, ButtonAction::MapToggleMode), ("닫기", ButtonAction::MapClose)] {
                                info.spawn(Node { width: Val::Percent(100.0), ..default() })
                                    .with_children(|row| spawn_button(row, label, action, font, pal));
                            }
                        });
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rasterize_map_rgba_produces_256x256_buffer_for_both_modes() {
        let mut md = MapData::new(100, 256, 256);
        md.set_tile(113, 146, 235);
        md.set_tile(113, 145, 36);
        md.set_tile(112, 145, 18);
        let pal = ScreenColorMask::default().palette;

        let full = rasterize_map_rgba(&md, (113, 146), &[(119, 135, false)], MapOverlayMode::FullMap, &pal);
        assert_eq!(full.len(), (256 * 256 * 4) as usize);

        let zoomed = rasterize_map_rgba(&md, (113, 146), &[(119, 135, true)], MapOverlayMode::CenteredZoom, &pal);
        assert_eq!(zoomed.len(), (256 * 256 * 4) as usize);
    }
}
