//! 2400 A.D. 풍 단색 CRT 시작 타이틀 스크린
//! - 1비트 픽셀 아트 타이틀 로고('AVEJ') + 도시 스카이라인 비트맵 (정수 2× 배율, nearest 샘플링)
//! - tiles1bit.bmp 기반 실시간 순찰 안드로이드/시민 걷기 디오라마
//! - '게임 시작' / '이어 하기' / '데모 「잔압 04: 숨의 감속」' 메뉴 (키보드 + 마우스 + F2 색조 전환)
//! - 모든 UI 텍스트는 공식 폰트 DungGeunMo.ttf 16px 고정 준수

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::components::{add_pattern_from_anime_table, face_index_from_char_type};
use crate::core::config::{TILE_HEIGHT, TILE_WIDTH, UI_FONT_PATH};
use crate::core::game_state::{ActiveCampaign, GameState, LaunchRequest, PendingLaunch};
use crate::resources::save_data::SessionSaveCache;
use crate::resources::tile_sheet::TileSheet;
use crate::resources::ScreenColorMask;
use crate::systems::save_load_system::load_save_preview;
use crate::ui::layout::fixed_font;

/// 타이틀 1비트 비트맵 캔버스 원본 해상도 (2× 정수 배율 -> 720x260)
const TITLE_BMP_W: u32 = 360;
const TITLE_BMP_H: u32 = 130;
const TITLE_DISPLAY_W: f32 = (TITLE_BMP_W * 2) as f32;
const TITLE_DISPLAY_H: f32 = (TITLE_BMP_H * 2) as f32;
const MOBILE_TITLE_GAP: f32 = 4.0;
const MOBILE_TITLE_PANEL_PADDING: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct MobileArtLayout {
    size: UVec2,
    scale: u32,
}

impl MobileArtLayout {
    fn for_window(width: f32, height: f32) -> Self {
        // Two equally sized panels, each with a one-pixel border and inner padding.
        let panel_inset = 2.0 * (MOBILE_TITLE_PANEL_PADDING + 1.0);
        let width = ((width - 3.0 * MOBILE_TITLE_GAP) / 2.0 - panel_inset).max(1.0) as u32;
        let height = (height - 2.0 * MOBILE_TITLE_GAP - panel_inset).max(1.0) as u32;
        let scale = if width >= 304 && height >= 240 { 2 } else { 1 };
        Self {
            size: UVec2::new(width / scale, height / scale),
            scale,
        }
    }

    fn display_size(self) -> UVec2 {
        self.size * self.scale
    }
}

/// 타이틀 화면 전용 상태 리소스
#[derive(Resource)]
pub struct TitleScreenState {
    pub selected: usize,
    pub notice: Option<String>,
    pub dirty: bool,
    pub art_handle: Option<Handle<Image>>,
    mobile_art: Option<(MobileArtLayout, Handle<Image>)>,
    /// 메뉴 이동/색조 전환 시에도 타이틀 순찰 캐릭터 위치가 초기화되지 않도록 보관
    pub patrol_x: [f32; 4],
    pub patrol_speed: [f32; 4],
}

impl Default for TitleScreenState {
    fn default() -> Self {
        Self {
            selected: 0,
            notice: None,
            dirty: true,
            art_handle: None,
            mobile_art: None,
            patrol_x: [96.0, 440.0, 610.0, 250.0],
            patrol_speed: [38.0, -28.0, -22.0, 24.0],
        }
    }
}

/// 타이틀 루트 노드 마커
#[derive(Component)]
pub struct TitleScreenRoot;

/// 타이틀 메뉴 버튼 마커 (0: 게임 시작, 1: 이어 하기, 2: 데모)
#[derive(Component)]
pub struct TitleMenuButton(pub usize);

/// 타이틀 아트 이미지 노드 마커 (F2 색조 동기화용)
#[derive(Component)]
pub struct TitleArtImage;

/// 타이틀 하단 거리에서 실시간 순찰하는 1비트 캐릭터/안드로이드 스프라이트
#[derive(Component)]
pub struct TitlePatrolActor {
    pub slot: usize,
    pub char_type: i32,
    pub phase: u32,
    pub speed_px: f32,
    pub x_px: f32,
    pub min_x: f32,
    pub max_x: f32,
}

/// 1비트 픽셀 아트 타이틀 + 백야항 스카이라인 비트맵 생성 (RGBA, 흰색/투명 -> tint 적용)
fn generate_2400ad_title_bitmap(images: &mut Assets<Image>) -> Handle<Image> {
    let w = TITLE_BMP_W as usize;
    let h = TITLE_BMP_H as usize;
    let mut grid = vec![false; w * h];

    let set_px = |g: &mut [bool], x: i32, y: i32, on: bool| {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            g[y as usize * w + x as usize] = on;
        }
    };
    let fill_rect = |g: &mut [bool], x0: i32, y0: i32, rw: i32, rh: i32, on: bool| {
        for yy in y0..(y0 + rh) {
            for xx in x0..(x0 + rw) {
                set_px(g, xx, yy, on);
            }
        }
    };
    let fill_rect_shaded = |g: &mut [bool], x0: i32, y0: i32, rw: i32, rh: i32, odd_phase: bool| {
        let phase = if odd_phase { 1 } else { 0 };
        for yy in y0..(y0 + rh) {
            for xx in x0..(x0 + rw) {
                if (xx & 1) == phase {
                    set_px(g, xx, yy, true);
                }
            }
        }
    };
    let draw_rect_outline = |g: &mut [bool], x0: i32, y0: i32, rw: i32, rh: i32| {
        for xx in x0..(x0 + rw) {
            set_px(g, xx, y0, true);
            set_px(g, xx, y0 + rh - 1, true);
        }
        for yy in y0..(y0 + rh) {
            set_px(g, x0, yy, true);
            set_px(g, x0 + rw - 1, yy, true);
        }
    };

    // 1. 2400 A.D. 풍 이중 외곽 회로 테두리 + 모서리 노치
    draw_rect_outline(&mut grid, 1, 1, w as i32 - 2, h as i32 - 2);
    draw_rect_outline(&mut grid, 4, 4, w as i32 - 8, h as i32 - 8);
    // 모서리 픽셀 블록 장식
    for &(cx, cy) in &[
        (1, 1),
        (w as i32 - 7, 1),
        (1, h as i32 - 7),
        (w as i32 - 7, h as i32 - 7),
    ] {
        fill_rect(&mut grid, cx, cy, 6, 6, true);
        fill_rect(&mut grid, cx + 2, cy + 2, 2, 2, false);
    }

    // 2. 밤하늘 별빛 & 미세 디더 궤도링 (1비트 레트로 우주/도시 느낌)
    let stars: [(i32, i32); 24] = [
        (20, 14),
        (38, 22),
        (56, 13),
        (78, 19),
        (300, 14),
        (322, 22),
        (340, 15),
        (286, 28),
        (26, 46),
        (48, 54),
        (68, 42),
        (312, 48),
        (334, 40),
        (292, 58),
        (110, 62),
        (248, 60),
        (152, 66),
        (205, 64),
        (18, 66),
        (344, 62),
        (88, 56),
        (270, 52),
        (134, 58),
        (228, 55),
    ];
    for (sx, sy) in stars {
        set_px(&mut grid, sx, sy, true);
    }

    // 3. 거대 2400 A.D. 스타일 기하학 픽셀 로고 "A V E J" (상단 중앙)
    // 7x9 마스터 글리프를 4x4 블록 + 수평 주사선 스트라이프 컷으로 렌더링!
    let glyphs: [(&[&str], i32); 4] = [
        (
            &[
                "..###..", ".#####.", "##...##", "##...##", "#######", "#######", "##...##",
                "##...##", "##...##",
            ],
            0,
        ),
        (
            &[
                "##...##", "##...##", "##...##", "##...##", "##...##", ".##.##.", ".#####.",
                "..###..", "...#...",
            ],
            1,
        ),
        (
            &[
                "#######", "#######", "##.....", "######.", "######.", "##.....", "##.....",
                "#######", "#######",
            ],
            2,
        ),
        (
            &[
                "..#####", "..#####", ".....##", ".....##", ".....##", "##...##", "##...##",
                ".#####.", "..###..",
            ],
            3,
        ),
    ];

    let scale_x = 4;
    let scale_y = 4;
    let glyph_w = 7 * scale_x; // 28
    let glyph_gap = 12;
    let total_logo_w = 4 * glyph_w + 3 * glyph_gap; // 148
    let start_x = (w as i32 - total_logo_w) / 2;
    let start_y = 12;

    // 좌우 2400 A.D. 스타일 수평 속도선 (로고 양옆 — Apple II 2px 페어 연한 톤)
    for row in 0..7i32 {
        let ly = start_y + 4 + row * 5;
        let len = 56 - (row - 3).abs() * 8;
        fill_rect_shaded(&mut grid, start_x - 14 - len, ly, len, 2, row % 2 == 1);
        fill_rect_shaded(
            &mut grid,
            start_x + total_logo_w + 14,
            ly,
            len,
            2,
            row % 2 == 1,
        );
    }

    // 1단계: Apple II 2px 페어(50% 연한 음영) 3D 입체 그림자 먼저 렌더
    for (rows, idx) in &glyphs {
        let gx = start_x + idx * (glyph_w + glyph_gap);
        for (ry, line) in rows.iter().enumerate() {
            for (rx, ch) in line.chars().enumerate() {
                if ch == '#' {
                    let bx = gx + rx as i32 * scale_x;
                    let by = start_y + ry as i32 * scale_y;
                    fill_rect_shaded(&mut grid, bx + 2, by + 2, scale_x, scale_y, false);
                }
            }
        }
    }

    // 2단계: 밝은 100%(##) 전면 글리프 + 하단 주사선 스트라이프
    for (rows, idx) in glyphs {
        let gx = start_x + idx * (glyph_w + glyph_gap);
        for (ry, line) in rows.iter().enumerate() {
            for (rx, ch) in line.chars().enumerate() {
                if ch == '#' {
                    let bx = gx + rx as i32 * scale_x;
                    let by = start_y + ry as i32 * scale_y;
                    fill_rect(&mut grid, bx, by, scale_x, scale_y, true);
                    if ry >= 4 && ry % 2 == 1 {
                        for sx in 0..scale_x {
                            set_px(&mut grid, bx + sx, by + scale_y - 1, false);
                        }
                    }
                }
            }
        }
    }

    // 4. 부제 1비트 명판: "MUARAE  //  SECTOR 09" (5x5 미니 픽셀 폰트)
    let banner_y = 54;
    fill_rect(&mut grid, 64, banner_y - 2, w as i32 - 128, 11, true);
    fill_rect(&mut grid, 66, banner_y - 1, w as i32 - 132, 9, false);
    draw_mini_pixel_text(
        &mut grid,
        w,
        h,
        "MUARAE  ::  BAEK-YA  CITY  2400",
        86,
        banner_y + 1,
    );

    // 5. 백야항 4구역 스카이라인 실루엣 + 10층 선우 백탑 첨탑 + 스카이브릿지 + 창문 격자
    let horizon_y = 104;
    // 수평 구분선 (거리 지평선)
    fill_rect(&mut grid, 8, horizon_y, w as i32 - 16, 1, true);

    // 건물 목록: (x, width, height, has_spire, window_style)
    let buildings: [(i32, i32, i32, bool, u8); 14] = [
        (10, 22, 24, false, 1),  // 빈민가 창고
        (34, 18, 30, false, 2),  // 하층 여관
        (54, 24, 20, false, 1),  // 부두 술집
        (80, 20, 34, false, 2),  // 주거동 A
        (102, 22, 32, false, 2), // 주거동 B
        (126, 18, 26, false, 1), // 상가
        (146, 26, 40, false, 3), // 중앙 정보보관소
        (174, 28, 44, true, 3),  // 10층 선우 백탑 (중앙 랜드마크!)
        (204, 22, 36, false, 3), // 도시 감찰청
        (228, 24, 30, false, 2), // 그랜드 호스텔
        (254, 20, 38, false, 3), // 유리장터 타워
        (276, 24, 28, false, 1), // 상업 아케이드
        (302, 22, 33, false, 2), // 동부 주거동
        (326, 24, 22, false, 1), // 외곽 성벽 탑
    ];

    for (bx, bw, bh, spire, style) in buildings {
        let top_y = horizon_y - bh;
        // 건물 외곽선 + 우측 측면 Apple II 2px 연한 음영(입체감)
        draw_rect_outline(&mut grid, bx, top_y, bw, bh);
        fill_rect_shaded(&mut grid, bx + bw - 4, top_y + 1, 3, bh - 2, style % 2 == 1);
        // 상단 지붕 단차 (연한 2px 톤)
        fill_rect_shaded(&mut grid, bx + 2, top_y - 2, bw - 4, 2, false);
        if spire {
            // 선우 백탑 10층 첨탑 안테나 (100% 밝은 하이라이트)
            let mid = bx + bw / 2;
            fill_rect(&mut grid, mid - 4, top_y - 6, 8, 4, true);
            fill_rect(&mut grid, mid - 1, top_y - 14, 2, 8, true);
            set_px(&mut grid, mid, top_y - 16, true);
            // 전파 링
            set_px(&mut grid, mid - 4, top_y - 14, true);
            set_px(&mut grid, mid + 4, top_y - 14, true);
        }
        // 건물 내부 창문 격자 (100% ## 밝은 창문 vs 50% #. 연한 창문 혼합)
        let mut wy = top_y + 3;
        while wy < horizon_y - 3 {
            let mut wx = bx + 3;
            while wx < bx + bw - 5 {
                let lit = match style {
                    1 => ((wx + wy) % 7) != 0 && ((wx * 3 + wy) % 5) < 2,
                    2 => ((wx - bx) % 4 == 0) && ((wy + wx) % 3 != 0),
                    _ => (wx - bx) % 3 == 0,
                };
                if lit {
                    set_px(&mut grid, wx, wy, true);
                    if (wx + wy) % 2 == 0 {
                        set_px(&mut grid, wx + 1, wy, true); // 100% 밝은 창
                    }
                }
                wx += 4;
            }
            wy += 4;
        }
    }

    // 고가 스카이브릿지 (Apple II 2px 연한 톤)
    fill_rect_shaded(&mut grid, 120, horizon_y - 18, 28, 2, false);
    fill_rect_shaded(&mut grid, 200, horizon_y - 24, 30, 2, true);

    // 6. 하단 2400 A.D. 풍 거리 아스팔트 점선 (연한 2px 점선)
    let road_mid = 116;
    let mut rx = 14;
    while rx < w as i32 - 18 {
        fill_rect_shaded(&mut grid, rx, road_mid, 10, 1, false);
        rx += 18;
    }

    // 1비트 grid -> RGBA 버퍼 (켜진 픽셀 = 순백 0xFF, 꺼진 픽셀 = 투명 0x00)
    let mut rgba = vec![0u8; w * h * 4];
    for (i, &on) in grid.iter().enumerate() {
        if on {
            rgba[i * 4] = 0xFF;
            rgba[i * 4 + 1] = 0xFF;
            rgba[i * 4 + 2] = 0xFF;
            rgba[i * 4 + 3] = 0xFF;
        }
    }

    let mut image = Image::new(
        Extent3d {
            width: TITLE_BMP_W,
            height: TITLE_BMP_H,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = bevy::image::ImageSampler::nearest();
    images.add(image)
}

/// Compose the existing 1-bit logo and city skyline in a taller landscape panel.
/// Both strips stay pixel-aligned and the image fills the panel at an integer scale.
fn generate_mobile_title_bitmap(source: &Image, layout: MobileArtLayout) -> Image {
    let width = layout.size.x as usize;
    let height = layout.size.y as usize;
    let mut grid = vec![false; width * height];
    let source_width = TITLE_BMP_W as usize;
    let source_pixels = source.data.as_deref().unwrap_or_default();

    let mut copy_strip = |source_y: usize, rows: usize, target_y: usize| {
        let columns = width.min(source_width - 12);
        let source_x = (source_width - columns) / 2;
        let target_x = (width - columns) / 2;
        for y in 0..rows.min(height.saturating_sub(target_y)) {
            for x in 0..columns {
                let alpha = ((source_y + y) * source_width + source_x + x) * 4 + 3;
                grid[(target_y + y) * width + target_x + x] =
                    source_pixels.get(alpha).is_some_and(|alpha| *alpha != 0);
            }
        }
    };

    let city_top = height.saturating_sub(65);
    let logo_top = (city_top.saturating_sub(53) / 3 + 4).min(height);
    copy_strip(8, 44, logo_top);
    copy_strip(64, 60, city_top);

    let subtitle = "MUARAE :: 2400";
    let subtitle_width = subtitle.len() * 6;
    let subtitle_y = logo_top + 46;
    if width >= subtitle_width && subtitle_y + 5 < city_top {
        draw_mini_pixel_text(
            &mut grid,
            width,
            height,
            subtitle,
            ((width - subtitle_width) / 2) as i32,
            subtitle_y as i32,
        );
    }

    // Sparse pixels join the two original art strips without stretching their geometry.
    for y in (subtitle_y + 11..city_top).step_by(7) {
        for x in (12..width.saturating_sub(12)).step_by(19) {
            if (x * 3 + y * 5) % 11 < 3 {
                grid[y * width + x] = true;
            }
        }
    }

    let rgba = grid
        .into_iter()
        .flat_map(|on| [if on { 255 } else { 0 }; 4])
        .collect();
    let mut image = Image::new(
        Extent3d {
            width: layout.size.x,
            height: layout.size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = bevy::image::ImageSampler::nearest();
    image
}

/// 5x5 1비트 미니 픽셀 폰트 렌더러 (비트맵 명판 전용)
fn draw_mini_pixel_text(grid: &mut [bool], w: usize, h: usize, text: &str, start_x: i32, y0: i32) {
    let mut cx = start_x;
    for ch in text.chars() {
        let pat: [&str; 5] = match ch {
            'A' => [".###.", "#...#", "#####", "#...#", "#...#"],
            'B' => ["####.", "#...#", "####.", "#...#", "####."],
            'C' => [".####", "#....", "#....", "#....", ".####"],
            'E' => ["#####", "#....", "####.", "#....", "#####"],
            'I' => [".###.", "..#..", "..#..", "..#..", ".###."],
            'K' => ["#...#", "#..#.", "###..", "#..#.", "#...#"],
            'M' => ["#...#", "##.##", "#.#.#", "#...#", "#...#"],
            'R' => ["####.", "#...#", "####.", "#..#.", "#...#"],
            'T' => ["#####", "..#..", "..#..", "..#..", "..#.."],
            'U' => ["#...#", "#...#", "#...#", "#...#", ".###."],
            'Y' => ["#...#", ".#.#.", "..#..", "..#..", "..#.."],
            '2' => ["####.", "....#", ".###.", "#....", "#####"],
            '4' => ["#..#.", "#..#.", "#####", "...#.", "...#."],
            '0' => [".###.", "#..##", "#.#.#", "##..#", ".###."],
            '-' => [".....", ".....", ".###.", ".....", "....."],
            ':' => [".....", "..#..", ".....", "..#..", "....."],
            _ => [".....", ".....", ".....", ".....", "....."],
        };
        for (ry, row) in pat.iter().enumerate() {
            for (rx, px) in row.chars().enumerate() {
                if px == '#' {
                    let gx = cx + rx as i32;
                    let gy = y0 + ry as i32;
                    if gx >= 0 && gy >= 0 && (gx as usize) < w && (gy as usize) < h {
                        grid[gy as usize * w + gx as usize] = true;
                    }
                }
            }
        }
        cx += 6;
    }
}

fn spawn_mobile_title_screen(
    commands: &mut Commands,
    title_state: &TitleScreenState,
    screen_color: &ScreenColorMask,
    font: &Handle<Font>,
    menu_items: &[(&str, String, bool); 3],
) {
    let pal = &screen_color.palette;
    let panel = Node {
        flex_basis: Val::Px(0.0),
        flex_grow: 1.0,
        min_width: Val::Px(0.0),
        min_height: Val::Px(0.0),
        padding: UiRect::all(Val::Px(MOBILE_TITLE_PANEL_PADDING)),
        border: UiRect::all(Val::Px(1.0)),
        flex_direction: FlexDirection::Column,
        ..default()
    };

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Stretch,
                padding: UiRect::all(Val::Px(MOBILE_TITLE_GAP)),
                column_gap: Val::Px(MOBILE_TITLE_GAP),
                ..default()
            },
            BackgroundColor(pal.void_bg),
            GlobalZIndex(100),
            TitleScreenRoot,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    overflow: Overflow::clip(),
                    ..panel.clone()
                },
                BackgroundColor(pal.void_bg),
                BorderColor::from(pal.border_bright),
            ))
            .with_children(|art| {
                if let Some((layout, handle)) = &title_state.mobile_art {
                    let size = layout.display_size();
                    art.spawn((
                        Node {
                            width: Val::Px(size.x as f32),
                            height: Val::Px(size.y as f32),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        ImageNode {
                            image: handle.clone(),
                            color: screen_color.color,
                            ..default()
                        },
                        TitleArtImage,
                    ));
                }
            });

            root.spawn((
                Node {
                    row_gap: Val::Px(4.0),
                    ..panel
                },
                BackgroundColor(pal.panel_bg),
                BorderColor::from(pal.border_bright),
            ))
            .with_children(|menu| {
                menu.spawn((
                    Node {
                        flex_shrink: 0.0,
                        min_height: Val::Px(28.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        border: UiRect::bottom(Val::Px(1.0)),
                        padding: UiRect::horizontal(Val::Px(4.0)),
                        ..default()
                    },
                    BorderColor::from(pal.border),
                ))
                .with_children(|header| {
                    header.spawn((
                        Text::new("AVEJ // MuArae"),
                        fixed_font(font.clone()),
                        TextColor(pal.primary),
                    ));
                    header.spawn((
                        Text::new(format!("CRT: {}", screen_color.theme.label())),
                        fixed_font(font.clone()),
                        TextColor(pal.text_monolog),
                    ));
                });

                for (idx, (label, description, enabled)) in menu_items.iter().enumerate() {
                    let selected = title_state.selected == idx;
                    let background = if selected {
                        pal.primary
                    } else {
                        pal.panel_bg_alt
                    };
                    let foreground = if selected {
                        pal.void_bg
                    } else if *enabled {
                        pal.primary
                    } else {
                        pal.primary_dim
                    };
                    let secondary = if selected {
                        pal.void_bg
                    } else if *enabled {
                        pal.primary_mid
                    } else {
                        pal.primary_dim
                    };
                    let description = match idx {
                        0 => "백야항 · 도시 탐험",
                        1 if !*enabled => "저장된 기록 없음",
                        2 => "단편 SF 밀실 추리",
                        _ => description.as_str(),
                    };
                    menu.spawn((
                        Button,
                        Node {
                            flex_basis: Val::Px(0.0),
                            flex_grow: 1.0,
                            min_height: Val::Px(48.0),
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Start,
                            justify_content: JustifyContent::Center,
                            row_gap: Val::Px(2.0),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(background),
                        BorderColor::from(if selected {
                            pal.border_bright
                        } else {
                            pal.border
                        }),
                        TitleMenuButton(idx),
                    ))
                    .with_children(|button| {
                        let prefix = if selected { "▶ " } else { "  " };
                        button.spawn((
                            Text::new(format!("{}{}", prefix, label)),
                            fixed_font(font.clone()),
                            TextColor(foreground),
                        ));
                        button.spawn((
                            Text::new(description),
                            fixed_font(font.clone()),
                            TextColor(secondary),
                        ));
                    });
                }
                if let Some(notice) = &title_state.notice {
                    menu.spawn((
                        Node {
                            flex_shrink: 0.0,
                            ..default()
                        },
                        Text::new(notice.clone()),
                        fixed_font(font.clone()),
                        TextColor(pal.focus_accent),
                    ));
                }
            });
        });
}

/// 타이틀 스크린 진입/유지/종료 및 입력·렌더링 통합 시스템
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn title_screen_system(
    mut commands: Commands,
    state: Res<State<GameState>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut title_state: ResMut<TitleScreenState>,
    mut pending_launch: ResMut<PendingLaunch>,
    mut screen_color: ResMut<ScreenColorMask>,
    save_cache: Res<SessionSaveCache>,
    tile_sheet: Option<Res<TileSheet>>,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
    root_query: Query<Entity, With<TitleScreenRoot>>,
    mut btn_query: Query<(&Interaction, &TitleMenuButton), (Changed<Interaction>, With<Button>)>,
    mobile: Res<crate::ui::mobile::MobileLayout>,
    mut mobile_input: ResMut<crate::ui::mobile::MobileInput>,
    touches: Res<Touches>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    let is_title = *state.get() == GameState::TitleScreen;

    if !is_title {
        for entity in root_query.iter() {
            commands.entity(entity).despawn();
        }
        return;
    }

    // 1비트 타이틀 비트맵 최초 1회 생성
    if title_state.art_handle.is_none() {
        title_state.art_handle = Some(generate_2400ad_title_bitmap(&mut images));
        title_state.dirty = true;
    }

    if mobile.active {
        let size = windows
            .single()
            .map(|window| (window.width(), window.height()))
            .unwrap_or((800.0, 360.0));
        let layout = MobileArtLayout::for_window(size.0, size.1);
        if title_state
            .mobile_art
            .as_ref()
            .is_none_or(|(previous, _)| *previous != layout)
        {
            if let Some(source) = title_state
                .art_handle
                .as_ref()
                .and_then(|handle| images.get(handle))
            {
                let image = generate_mobile_title_bitmap(source, layout);
                title_state.mobile_art = Some((layout, images.add(image)));
                title_state.dirty = true;
            }
        }
    }

    // [F2] 타이틀에서도 단색 CRT 팔레트 실시간 순환!
    if keyboard.just_pressed(KeyCode::F2) {
        let next = screen_color.theme.next();
        screen_color.set_theme(next);
        title_state.dirty = true;
    }

    // 키보드 메뉴 이동 (↑/↓ 또는 W/S)
    if keyboard.just_pressed(KeyCode::ArrowUp) || keyboard.just_pressed(KeyCode::KeyW) {
        title_state.selected = if title_state.selected == 0 {
            2
        } else {
            title_state.selected - 1
        };
        title_state.notice = None;
        title_state.dirty = true;
    } else if keyboard.just_pressed(KeyCode::ArrowDown) || keyboard.just_pressed(KeyCode::KeyS) {
        title_state.selected = (title_state.selected + 1) % 3;
        title_state.notice = None;
        title_state.dirty = true;
    }

    // 마우스 호버 / 클릭 처리
    let mut trigger_idx = mobile_input.title_choice.take();
    let touch_active = mobile.active
        && (touches.iter().next().is_some()
            || touches.any_just_pressed()
            || touches.any_just_released()
            || touches.any_just_canceled());
    for (interaction, btn) in btn_query.iter_mut() {
        if touch_active {
            continue;
        }
        match *interaction {
            Interaction::Hovered => {
                if title_state.selected != btn.0 {
                    title_state.selected = btn.0;
                    title_state.dirty = true;
                }
            }
            Interaction::Pressed => {
                title_state.selected = btn.0;
                trigger_idx = Some(btn.0);
            }
            Interaction::None => {}
        }
    }

    // Enter / Space / A 로 확정
    if keyboard.just_pressed(KeyCode::Enter)
        || keyboard.just_pressed(KeyCode::Space)
        || keyboard.just_pressed(KeyCode::KeyA)
    {
        trigger_idx = Some(title_state.selected);
    }

    let save_preview = load_save_preview(Some(&save_cache));

    if let Some(choice) = trigger_idx {
        match choice {
            0 => {
                title_state.notice = None;
                pending_launch.request = Some(LaunchRequest::StartNewCity);
                return;
            }
            1 => {
                if save_preview.is_some() {
                    title_state.notice = None;
                    pending_launch.request = Some(LaunchRequest::ContinueSaved);
                    return;
                } else {
                    title_state.notice = Some(if mobile.active {
                        "저장된 기록이 없습니다. 게임 메뉴에서 저장하세요.".to_string()
                    } else {
                        "> 저장된 기록이 없습니다. '게임 시작'으로 새 여정을 시작하거나 게임 중 [F5]로 저장하세요.".to_string()
                    });
                    title_state.dirty = true;
                }
            }
            2 => {
                title_state.notice = None;
                pending_launch.request = Some(LaunchRequest::StartDemo);
                return;
            }
            _ => {}
        }
    }

    // UI 최초 생성 또는 상태/색조 변경 시 재구성
    if !root_query.is_empty() && !title_state.dirty && !screen_color.is_changed() {
        return;
    }

    for entity in root_query.iter() {
        commands.entity(entity).despawn();
    }

    let font: Handle<Font> = asset_server.load(UI_FONT_PATH);
    let pal = &screen_color.palette;
    let art_handle = title_state.art_handle.clone();
    let ts_image = tile_sheet.as_ref().map(|t| t.image.clone());

    let continue_desc = match &save_preview {
        Some(prev) => {
            let tag = match prev.campaign {
                ActiveCampaign::MainCity => format!("{} Cr", prev.credits),
                ActiveCampaign::DemoResidualPressure => "추리 데모".to_string(),
            };
            format!("{} · {} ({})", prev.location_name, prev.clock_text, tag)
        }
        None => "[저장된 기록 없음 — 게임 중 F5로 저장]".to_string(),
    };

    let menu_items: [(&str, String, bool); 3] = [
        (
            "게임 시작",
            "백야항 — 4개 구역 · 10층 선우 백탑 · 지하 회선망".to_string(),
            true,
        ),
        ("이어 하기", continue_desc, save_preview.is_some()),
        (
            "데모 「잔압 04: 숨의 감속」",
            "단편 SF 밀실 추리 데모 (제4 기압구역)".to_string(),
            true,
        ),
    ];

    if mobile.active {
        spawn_mobile_title_screen(
            &mut commands,
            &title_state,
            &screen_color,
            &font,
            &menu_items,
        );
        title_state.dirty = false;
        return;
    }

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(14.0),
                padding: UiRect::all(Val::Px(16.0)),
                ..default()
            },
            BackgroundColor(pal.void_bg),
            GlobalZIndex(100),
            TitleScreenRoot,
        ))
        .with_children(|root| {
            // [1] 상단 2400 A.D. 풍 1비트 비트맵 아트 + 실시간 순찰 스트립 컨테이너 (720 x 260)
            root.spawn((
                Node {
                    width: Val::Px(TITLE_DISPLAY_W),
                    height: Val::Px(TITLE_DISPLAY_H),
                    max_width: Val::Percent(96.0),
                    position_type: PositionType::Relative,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(pal.void_bg),
            ))
            .with_children(|art_box| {
                if let Some(handle) = art_handle {
                    art_box.spawn((
                        ImageNode {
                            image: handle,
                            color: screen_color.color,
                            ..default()
                        },
                        Node {
                            width: Val::Px(TITLE_DISPLAY_W),
                            height: Val::Px(TITLE_DISPLAY_H),
                            ..default()
                        },
                        TitleArtImage,
                    ));
                }

                // 하단 거리 위를 걷는 1비트 순찰 안드로이드 & 시민 디오라마 (tiles1bit.bmp 직접 사용!)
                if let Some(sheet_img) = ts_image {
                    let actor_defs: [(i32, u32); 4] = [
                        (13, 0), // 순찰 안드로이드 MK-IV
                        (12, 2), // 은빛 안경 유리
                        (19, 4), // 중장갑 경호 안드로이드
                        (0, 1),  // 회선 잠수부 서진
                    ];
                    for (slot, (char_type, phase)) in actor_defs.into_iter().enumerate() {
                        let start_x = title_state.patrol_x[slot];
                        let speed_px = title_state.patrol_speed[slot];
                        let initial_rect = tile_sheet.as_ref().and_then(|t| {
                            t.get_character_rect(face_index_from_char_type(char_type), 0)
                        });
                        art_box.spawn((
                            ImageNode {
                                image: sheet_img.clone(),
                                rect: initial_rect,
                                color: screen_color.color,
                                ..default()
                            },
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(start_x),
                                bottom: Val::Px(14.0),
                                width: Val::Px(TILE_WIDTH),
                                height: Val::Px(TILE_HEIGHT),
                                ..default()
                            },
                            TitlePatrolActor {
                                slot,
                                char_type,
                                phase,
                                speed_px,
                                x_px: start_x,
                                min_x: 20.0,
                                max_x: TITLE_DISPLAY_W - 48.0,
                            },
                        ));
                    }
                }
            });

            // [2] 중앙 2400 A.D. 스타일 명령 메뉴 프레임 (720px, DungGeunMo 16px 고정)
            root.spawn((
                Node {
                    width: Val::Px(TITLE_DISPLAY_W),
                    max_width: Val::Percent(96.0),
                    border: UiRect::all(Val::Px(2.0)),
                    padding: UiRect::all(Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    ..default()
                },
                BackgroundColor(pal.panel_bg),
                BorderColor::from(pal.border_bright),
            ))
            .with_children(|menu_box| {
                // 메뉴 헤더 바
                menu_box
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::bottom(Val::Px(8.0)),
                            border: UiRect::bottom(Val::Px(1.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderColor::from(pal.border),
                    ))
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new(":: SYSTEM COMMAND TERMINAL ::"),
                            fixed_font(font.clone()),
                            TextColor(pal.primary),
                        ));
                        hdr.spawn((
                            Text::new(format!("CRT: {}", screen_color.theme.label())),
                            fixed_font(font.clone()),
                            TextColor(pal.text_monolog),
                        ));
                    });

                // 3개 메뉴 항목
                for (idx, (label, desc, enabled)) in menu_items.iter().enumerate() {
                    let selected = title_state.selected == idx;
                    let row_bg = if selected {
                        pal.primary
                    } else {
                        pal.panel_bg_alt
                    };
                    let row_border = if selected {
                        pal.border_bright
                    } else {
                        pal.border
                    };
                    let title_color = if selected {
                        pal.void_bg
                    } else if *enabled {
                        pal.primary
                    } else {
                        pal.primary_dim
                    };
                    let desc_color = if selected {
                        pal.void_bg
                    } else if *enabled {
                        pal.primary_mid
                    } else {
                        pal.primary_dim
                    };
                    let prefix = if selected { "▶ " } else { "  " };

                    menu_box
                        .spawn((
                            Button,
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(row_bg),
                            BorderColor::from(row_border),
                            TitleMenuButton(idx),
                        ))
                        .with_children(|row| {
                            row.spawn((
                                Text::new(format!("{}{}", prefix, label)),
                                fixed_font(font.clone()),
                                TextColor(title_color),
                            ));
                            row.spawn((
                                Text::new(desc.clone()),
                                fixed_font(font.clone()),
                                TextColor(desc_color),
                            ));
                        });
                }

                // 안내 메시지 또는 세계관 한 줄 프롬프트
                let footer_msg = title_state.notice.as_deref().unwrap_or(
                    "> \"주사선 너머의 도시는 잠들지 않는다. 단색 화면 속 진실을 추적하라.\"",
                );
                let footer_color = if title_state.notice.is_some() {
                    pal.focus_accent
                } else {
                    pal.text_monolog
                };
                menu_box.spawn((
                    Node {
                        margin: UiRect::top(Val::Px(4.0)),
                        ..default()
                    },
                    Text::new(footer_msg),
                    fixed_font(font.clone()),
                    TextColor(footer_color),
                ));
            });

            // [3] 하단 조작 키 & 크레딧 바 (16px 고정)
            root.spawn((
                Node {
                    width: Val::Px(TITLE_DISPLAY_W),
                    max_width: Val::Percent(96.0),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(pal.panel_bg),
                BorderColor::from(pal.border),
            ))
            .with_children(|bar| {
                bar.spawn((
                    Text::new("[↑/↓] 선택  ·  [Enter / A] 실행  ·  [F2] 단색 CRT 색조 전환"),
                    fixed_font(font.clone()),
                    TextColor(pal.primary),
                ));
                bar.spawn((
                    Text::new("AVEJ // MuArae 2026"),
                    fixed_font(font.clone()),
                    TextColor(pal.primary_mid),
                ));
            });
        });

    title_state.dirty = false;
}

/// 타이틀 화면 하단 1비트 순찰 안드로이드 & 시민 실시간 보행 애니메이션 시스템
pub fn title_patrol_animation_system(
    state: Res<State<GameState>>,
    time: Res<Time>,
    tile_sheet: Option<Res<TileSheet>>,
    screen_color: Res<ScreenColorMask>,
    mut title_state: ResMut<TitleScreenState>,
    mut query: Query<(&mut TitlePatrolActor, &mut Node, &mut ImageNode)>,
) {
    if *state.get() != GameState::TitleScreen {
        return;
    }
    let Some(ts) = tile_sheet else { return };
    let dt = time.delta_secs();
    let tick = (time.elapsed_secs() / 0.24) as u32;

    for (mut actor, mut node, mut img) in query.iter_mut() {
        actor.x_px += actor.speed_px * dt;
        if actor.x_px < actor.min_x {
            actor.x_px = actor.min_x;
            actor.speed_px = actor.speed_px.abs();
        } else if actor.x_px > actor.max_x {
            actor.x_px = actor.max_x;
            actor.speed_px = -actor.speed_px.abs();
        }
        if actor.slot < 4 {
            title_state.patrol_x[actor.slot] = actor.x_px;
            title_state.patrol_speed[actor.slot] = actor.speed_px;
        }
        node.left = Val::Px(actor.x_px.round());

        let add_pattern =
            add_pattern_from_anime_table(actor.char_type, tick.wrapping_add(actor.phase)) as u32;
        let face = face_index_from_char_type(actor.char_type);
        img.rect = ts.get_character_rect(face, add_pattern);
        img.color = screen_color.color;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_title_art_fills_equal_landscape_panels_at_integer_scale() {
        for (width, height) in [
            (600.0, 280.0),
            (640.0, 320.0),
            (800.0, 360.0),
            (915.0, 412.0),
        ] {
            let layout = MobileArtLayout::for_window(width, height);
            let rendered = layout.display_size();
            let expected_width =
                (width - 3.0 * MOBILE_TITLE_GAP) / 2.0 - 2.0 * (MOBILE_TITLE_PANEL_PADDING + 1.0);
            let expected_height =
                height - 2.0 * MOBILE_TITLE_GAP - 2.0 * (MOBILE_TITLE_PANEL_PADDING + 1.0);
            assert!((0.0..2.0).contains(&(expected_width - rendered.x as f32)));
            assert!((0.0..2.0).contains(&(expected_height - rendered.y as f32)));
            assert!(matches!(layout.scale, 1 | 2));
        }
    }

    #[test]
    fn mobile_title_art_contains_original_logo_and_city_in_one_bit_pixels() {
        let mut images = Assets::<Image>::default();
        let original = generate_2400ad_title_bitmap(&mut images);
        let layout = MobileArtLayout::for_window(800.0, 360.0);
        let mobile = generate_mobile_title_bitmap(images.get(&original).unwrap(), layout);
        let pixels = mobile.data.unwrap();
        let width = layout.size.x as usize;
        let split = width * (layout.size.y as usize / 2) * 4;
        assert!(pixels[..split].iter().any(|&value| value == 255));
        assert!(pixels[split..].iter().any(|&value| value == 255));
        assert!(pixels
            .chunks_exact(4)
            .all(|pixel| pixel == [0; 4] || pixel == [255; 4]));
    }
}
