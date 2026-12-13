//! 인게임 실시간 맵 편집기 (`[F9]` 토글)
//!
//! 직접 맵을 걸어 다니면서(필요 시 `[G]` 벽 통과) 마우스 클릭이나 키보드로 타일을 즉시 수정하고,
//! `[F8]`(또는 `Ctrl+S`)로 `avej-game/assets/maps/overrides/map_<id>.json`에 영구 저장한다.
//! 저장된 수정 내역은 게임 재실행 및 맵 전환 시 자동으로 덮어써져 반영된다.

use crate::components::{Direction, MainCamera, Player, TilePosition};
use crate::core::config::{TILE_HEIGHT, TILE_WIDTH, UI_FONT_PATH};
use crate::core::game_state::GameState;
use crate::resources::map_overrides::{save_map_override_file, MapOverrideCache};
use crate::resources::{MapData, ScreenColorMask};
use crate::systems::collision::world_to_tile;
use crate::ui::console::ConsoleLog;
use crate::ui::layout::fixed_font;
use bevy::prelude::*;
use std::collections::BTreeMap;

/// 편집기 팔레트 항목 (타일 ID + 짧은 한국어 이름)
#[derive(Clone, Copy)]
pub struct PaletteTile {
    pub tile_id: u32,
    pub short_name: &'static str,
}

/// 자주 쓰는 2400 A.D. 타일 팔레트 (마우스 클릭 또는 `[`/`]` 순환, `1`~`9` 단축키)
pub const EDITOR_PALETTE: &[PaletteTile] = &[
    PaletteTile { tile_id: 235, short_name: "보도" },       // 0 (1)
    PaletteTile { tile_id: 18, short_name: "벽돌" },        // 1 (2)
    PaletteTile { tile_id: 238, short_name: "유리벽" },     // 2 (3)
    PaletteTile { tile_id: 239, short_name: "네온벽" },     // 3
    PaletteTile { tile_id: 38, short_name: "문" },          // 4 (4)
    PaletteTile { tile_id: 36, short_name: "창문문" },      // 5 (5)
    PaletteTile { tile_id: 44, short_name: "창문" },        // 6 (6)
    PaletteTile { tile_id: 242, short_name: "로비" },       // 7
    PaletteTile { tile_id: 234, short_name: "도로" },       // 8
    PaletteTile { tile_id: 3, short_name: "잔디" },         // 9
    PaletteTile { tile_id: 236, short_name: "슬라H" },      // 10
    PaletteTile { tile_id: 237, short_name: "슬라V" },      // 11
    PaletteTile { tile_id: 240, short_name: "철망" },       // 12
    PaletteTile { tile_id: 15, short_name: "계단↑" },       // 13
    PaletteTile { tile_id: 16, short_name: "계단↓" },       // 14
    PaletteTile { tile_id: 62, short_name: "침대" },        // 15
    PaletteTile { tile_id: 61, short_name: "책상" },        // 16 (7)
    PaletteTile { tile_id: 55, short_name: "탁자" },        // 17
    PaletteTile { tile_id: 66, short_name: "의자" },        // 18 (8)
    PaletteTile { tile_id: 57, short_name: "수납" },        // 19
    PaletteTile { tile_id: 65, short_name: "책장" },        // 20
    PaletteTile { tile_id: 183, short_name: "거울" },       // 21
    PaletteTile { tile_id: 244, short_name: "카운터" },     // 22
    PaletteTile { tile_id: 54, short_name: "화분" },        // 23
    PaletteTile { tile_id: 189, short_name: "단말" },       // 24 (9)
    PaletteTile { tile_id: 243, short_name: "안내기" },     // 25
    PaletteTile { tile_id: 245, short_name: "시술대" },     // 26
    PaletteTile { tile_id: 246, short_name: "서버" },       // 27
    PaletteTile { tile_id: 70, short_name: "상자" },        // 28
    PaletteTile { tile_id: 188, short_name: "탱크" },       // 29
    PaletteTile { tile_id: 195, short_name: "작업대" },     // 30
    PaletteTile { tile_id: 249, short_name: "가로등" },     // 31
];

/// 인게임 맵 편집기 상태 리소스
#[derive(Resource, Default)]
pub struct MapEditorState {
    pub active: bool,
    pub noclip: bool,
    pub palette_idx: usize,
    pub custom_tile_id: Option<u32>,
    pub target_tile: Option<(u32, u32)>,
    pub undo_stack: Vec<(u32, u32, u32, u32)>, // (map_id, x, y, prev_tile_id)
    pub unsaved_edits: usize,
    pub last_drag_tile: Option<(u32, u32, u32)>,
    pub hud_dirty: bool,
    pub status_hint: String,
}

impl MapEditorState {
    pub fn active_tile_id(&self) -> u32 {
        self.custom_tile_id.unwrap_or_else(|| {
            EDITOR_PALETTE
                .get(self.palette_idx)
                .map(|p| p.tile_id)
                .unwrap_or(235)
        })
    }

    pub fn active_tile_label(&self) -> String {
        let tid = self.active_tile_id();
        if let Some(p) = EDITOR_PALETTE.iter().find(|p| p.tile_id == tid) {
            format!("[{}] {}", tid, p.short_name)
        } else {
            format!("[{}] 타일", tid)
        }
    }

    pub fn select_palette(&mut self, idx: usize) {
        self.palette_idx = idx % EDITOR_PALETTE.len();
        self.custom_tile_id = None;
        self.hud_dirty = true;
    }

    pub fn select_tile_id(&mut self, tile_id: u32) {
        if let Some(pos) = EDITOR_PALETTE.iter().position(|p| p.tile_id == tile_id) {
            self.palette_idx = pos;
            self.custom_tile_id = None;
        } else {
            self.custom_tile_id = Some(tile_id);
        }
        self.hud_dirty = true;
    }
}

/// 편집기 월드 커서 하이라이트 마커
#[derive(Component)]
pub struct MapEditorCursor;

/// 편집기 하단 오버레이 HUD 루트 마커
#[derive(Component)]
pub struct MapEditorHudRoot;

/// 편집기 상단 상태 텍스트 마커
#[derive(Component)]
pub struct MapEditorStatusText;

/// 편집기 UI 버튼 액션
#[derive(Component, Clone, Copy)]
pub enum EditorHudButton {
    SelectPalette(usize),
    ToggleNoclip,
    Undo,
    Save,
    Close,
}

/// 지정한 타일 좌표에 새 타일을 칠하고 스프라이트·그림자·오버라이드 캐시·Undo 스택을 즉시 갱신
pub fn paint_tile_in_world(world: &mut World, x: u32, y: u32, new_tile_id: u32) -> bool {
    let (map_id, prev_tile) = {
        let md = world.resource::<MapData>();
        let Some(prev) = md.get_tile(x, y) else {
            return false;
        };
        (md.map_id, prev)
    };
    if prev_tile == new_tile_id {
        return false;
    }

    if !MapData::set_tile_and_update_sprite(world, x, y, new_tile_id) {
        return false;
    }

    {
        let mut cache = world.get_resource_or_insert_with(MapOverrideCache::default);
        cache
            .by_map
            .entry(map_id)
            .or_insert_with(BTreeMap::new)
            .insert((x, y), new_tile_id);
    }

    {
        let mut ed = world.resource_mut::<MapEditorState>();
        ed.undo_stack.push((map_id, x, y, prev_tile));
        ed.unsaved_edits += 1;
        ed.hud_dirty = true;
    }
    true
}

/// 마지막 타일 편집 실행 취소 (Undo)
pub fn undo_last_tile_edit(world: &mut World) -> bool {
    let cur_map_id = world.resource::<MapData>().map_id;
    let popped = {
        let mut ed = world.resource_mut::<MapEditorState>();
        if ed
            .undo_stack
            .last()
            .is_some_and(|&(mid, _, _, _)| mid == cur_map_id)
        {
            ed.undo_stack.pop()
        } else {
            None
        }
    };
    let Some((map_id, x, y, prev_tile)) = popped else {
        return false;
    };

    MapData::set_tile_and_update_sprite(world, x, y, prev_tile);
    {
        let mut cache = world.get_resource_or_insert_with(MapOverrideCache::default);
        cache
            .by_map
            .entry(map_id)
            .or_insert_with(BTreeMap::new)
            .insert((x, y), prev_tile);
    }
    {
        let mut ed = world.resource_mut::<MapEditorState>();
        ed.unsaved_edits = ed.unsaved_edits.saturating_add(1);
        ed.status_hint = format!("실행 취소: ({},{}) -> [{}]", x, y, prev_tile);
        ed.hud_dirty = true;
    }
    true
}

/// 현재 맵의 모든 타일 오버라이드를 `avej-game/assets/maps/overrides/map_<id>.json`으로 저장
pub fn save_current_map_overrides(world: &mut World) {
    let map_id = world.resource::<MapData>().map_id;
    let overrides = world
        .get_resource::<MapOverrideCache>()
        .and_then(|c| c.by_map.get(&map_id))
        .cloned()
        .unwrap_or_default();

    let count = overrides.len();
    match save_map_override_file(map_id, &overrides) {
        Ok(path) => {
            let msg = format!(
                "맵 {} 편집 저장 완료 ({}타일) -> {}",
                map_id,
                count,
                path.display()
            );
            if let Some(mut ed) = world.get_resource_mut::<MapEditorState>() {
                ed.unsaved_edits = 0;
                ed.status_hint = format!("저장 완료 ({}타일)", count);
                ed.hud_dirty = true;
            }
            if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                console.add_event_message(format!("> [맵 편집 저장] {}", msg));
            }
        }
        Err(err) => {
            if let Some(mut ed) = world.get_resource_mut::<MapEditorState>() {
                ed.status_hint = format!("저장 실패: {}", err);
                ed.hud_dirty = true;
            }
            if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
                console.add_event_message(format!("> [맵 편집 저장 실패] {}", err));
            }
        }
    }
}

/// 인게임 실시간 맵 편집기 메인 시스템 (Exclusive, `Update`에서 `sync_tile_window_system` 직전 실행)
pub fn map_editor_exclusive_system(world: &mut World) {
    let state = *world.resource::<State<GameState>>().get();
    if state != GameState::Exploring {
        // 탐색 상태가 아닐 때는 커서/HUD 숨김 유지
        if world.resource::<MapEditorState>().active {
            world.resource_mut::<MapEditorState>().active = false;
            world.resource_mut::<MapEditorState>().hud_dirty = true;
            sync_editor_visuals(world);
        }
        return;
    }

    // 1. [F9] 맵 편집 모드 토글
    let toggle_f9 = world
        .resource::<ButtonInput<KeyCode>>()
        .just_pressed(KeyCode::F9);
    if toggle_f9 {
        let now_active = {
            let mut ed = world.resource_mut::<MapEditorState>();
            ed.active = !ed.active;
            ed.last_drag_tile = None;
            ed.hud_dirty = true;
            if ed.active {
                ed.status_hint = "좌클릭/E:배치 · 우클릭/X:바닥 · C:스포이드 · G:벽통과 · F8:저장".to_string();
            }
            ed.active
        };
        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
            if now_active {
                console.add_event_message(
                    "> [맵 편집 모드 ON] 마우스 좌클릭/[E] 타일 배치 · 우클릭/[X] 바닥 지우기 · [C] 스포이드 · [G] 벽 통과 · [U] 취소 · [F8/Ctrl+S] 저장"
                        .to_string(),
                );
            } else {
                console.add_event_message("> [맵 편집 모드 OFF] 일반 탐색으로 복귀했다.".to_string());
            }
        }
        sync_editor_visuals(world);
        return;
    }

    if !world.resource::<MapEditorState>().active {
        return;
    }

    // 2. 편집기 HUD 버튼 클릭 처리 (UI 위를 클릭했을 때 맵 타일 칠하기 차단)
    let mut ui_hovered = false;
    let mut clicked_action: Option<EditorHudButton> = None;
    {
        let mut btn_q = world.query::<(&Interaction, &EditorHudButton)>();
        for (interaction, action) in btn_q.iter(world) {
            if *interaction != Interaction::None {
                ui_hovered = true;
            }
            if *interaction == Interaction::Pressed {
                clicked_action = Some(*action);
            }
        }
    }

    let just_pressed_left = world
        .resource::<ButtonInput<MouseButton>>()
        .just_pressed(MouseButton::Left);
    if let Some(action) = clicked_action {
        if just_pressed_left {
            match action {
                EditorHudButton::SelectPalette(idx) => {
                    world.resource_mut::<MapEditorState>().select_palette(idx);
                }
                EditorHudButton::ToggleNoclip => {
                    let mut ed = world.resource_mut::<MapEditorState>();
                    ed.noclip = !ed.noclip;
                    ed.status_hint = if ed.noclip {
                        "벽 통과(Noclip) ON".to_string()
                    } else {
                        "벽 통과(Noclip) OFF".to_string()
                    };
                    ed.hud_dirty = true;
                }
                EditorHudButton::Undo => {
                    undo_last_tile_edit(world);
                }
                EditorHudButton::Save => {
                    save_current_map_overrides(world);
                }
                EditorHudButton::Close => {
                    let mut ed = world.resource_mut::<MapEditorState>();
                    ed.active = false;
                    ed.hud_dirty = true;
                }
            }
            sync_editor_visuals(world);
            return;
        }
    }

    // 3. 키보드 단축키 읽기
    let (
        key_prev,
        key_next,
        key_paint,
        key_erase,
        key_pick,
        key_noclip,
        key_undo,
        key_save,
        digit_pick,
    ) = {
        let kb = world.resource::<ButtonInput<KeyCode>>();
        let ctrl = kb.pressed(KeyCode::ControlLeft) || kb.pressed(KeyCode::ControlRight);
        let digit = if kb.just_pressed(KeyCode::Digit1) {
            Some(0) // 보도
        } else if kb.just_pressed(KeyCode::Digit2) {
            Some(1) // 벽돌
        } else if kb.just_pressed(KeyCode::Digit3) {
            Some(2) // 유리벽
        } else if kb.just_pressed(KeyCode::Digit4) {
            Some(4) // 문
        } else if kb.just_pressed(KeyCode::Digit5) {
            Some(5) // 창문형문
        } else if kb.just_pressed(KeyCode::Digit6) {
            Some(6) // 창문
        } else if kb.just_pressed(KeyCode::Digit7) {
            Some(16) // 책상
        } else if kb.just_pressed(KeyCode::Digit8) {
            Some(18) // 의자
        } else if kb.just_pressed(KeyCode::Digit9) {
            Some(24) // 단말
        } else {
            None
        };
        (
            kb.just_pressed(KeyCode::BracketLeft),
            kb.just_pressed(KeyCode::BracketRight),
            kb.just_pressed(KeyCode::KeyE),
            kb.just_pressed(KeyCode::KeyX) || kb.just_pressed(KeyCode::Backspace),
            kb.just_pressed(KeyCode::KeyC),
            kb.just_pressed(KeyCode::KeyG),
            kb.just_pressed(KeyCode::KeyU) || (ctrl && kb.just_pressed(KeyCode::KeyZ)),
            kb.just_pressed(KeyCode::F8) || (ctrl && kb.just_pressed(KeyCode::KeyS)),
            digit,
        )
    };

    if let Some(d_idx) = digit_pick {
        world.resource_mut::<MapEditorState>().select_palette(d_idx);
    }
    if key_prev {
        let mut ed = world.resource_mut::<MapEditorState>();
        let next = if ed.palette_idx == 0 {
            EDITOR_PALETTE.len() - 1
        } else {
            ed.palette_idx - 1
        };
        ed.select_palette(next);
    }
    if key_next {
        let mut ed = world.resource_mut::<MapEditorState>();
        let next = (ed.palette_idx + 1) % EDITOR_PALETTE.len();
        ed.select_palette(next);
    }
    if key_noclip {
        let mut ed = world.resource_mut::<MapEditorState>();
        ed.noclip = !ed.noclip;
        ed.status_hint = if ed.noclip {
            "벽 통과(Noclip) ON".to_string()
        } else {
            "벽 통과(Noclip) OFF".to_string()
        };
        ed.hud_dirty = true;
    }
    if key_undo {
        undo_last_tile_edit(world);
    }
    if key_save {
        save_current_map_overrides(world);
    }

    // 4. 대상 타일 계산 (마우스가 맵 뷰포트 안에 있으면 마우스 타일 우선, 아니면 플레이어 정면 타일)
    let mouse_tile = if ui_hovered {
        None
    } else {
        compute_mouse_hovered_tile(world)
    };
    let facing_tile = compute_player_facing_tile(world);
    let target = mouse_tile.or(facing_tile);
    world.resource_mut::<MapEditorState>().target_tile = target;

    // 5. 스포이드([C]) / 배치(좌클릭·[E]) / 지우기(우클릭·[X])
    let (mouse_left, mouse_right) = {
        let mb = world.resource::<ButtonInput<MouseButton>>();
        (
            !ui_hovered && mouse_tile.is_some() && mb.pressed(MouseButton::Left),
            !ui_hovered && mouse_tile.is_some() && mb.pressed(MouseButton::Right),
        )
    };
    if !mouse_left && !mouse_right {
        world.resource_mut::<MapEditorState>().last_drag_tile = None;
    }

    if let Some((tx, ty)) = target {
        if key_pick {
            if let Some(tid) = world.resource::<MapData>().get_tile(tx, ty) {
                let mut ed = world.resource_mut::<MapEditorState>();
                ed.select_tile_id(tid);
                ed.status_hint = format!("스포이드 복사: ({},{}) = [{}]", tx, ty, tid);
            }
        } else if key_paint || mouse_left {
            let brush = world.resource::<MapEditorState>().active_tile_id();
            let already = world.resource::<MapEditorState>().last_drag_tile == Some((tx, ty, brush));
            if key_paint || !already {
                if paint_tile_in_world(world, tx, ty, brush) {
                    world.resource_mut::<MapEditorState>().last_drag_tile = Some((tx, ty, brush));
                }
            }
        } else if key_erase || mouse_right {
            let erase_id = crate::core::tiles::CITY_SIDEWALK; // 235 보도 바닥
            let already =
                world.resource::<MapEditorState>().last_drag_tile == Some((tx, ty, erase_id));
            if key_erase || !already {
                if paint_tile_in_world(world, tx, ty, erase_id) {
                    world.resource_mut::<MapEditorState>().last_drag_tile =
                        Some((tx, ty, erase_id));
                }
            }
        }
    }

    // 6. 커서 하이라이트 & 하단 16px 단색 팔레트 바 갱신
    sync_editor_visuals(world);
}

/// 마우스 커서 위치를 `MainCamera` 뷰포트 기준 맵 타일 좌표 `(tx, ty)`로 변환
fn compute_mouse_hovered_tile(world: &mut World) -> Option<(u32, u32)> {
    let cursor_pos = {
        let mut wq = world.query::<&Window>();
        wq.iter(world).next()?.cursor_position()?
    };

    let (map_w, map_h) = {
        let md = world.resource::<MapData>();
        (md.width, md.height)
    };
    if map_w == 0 || map_h == 0 {
        return None;
    }

    let mut cq = world.query_filtered::<(&Camera, &GlobalTransform), With<MainCamera>>();
    let (camera, cam_gt) = cq.iter(world).next()?;

    // 맵 뷰포트 사각형 내부인지 확인 (우측 패널·하단 HUD 침범 방지)
    let vp_rect = camera.logical_viewport_rect()?;
    if !vp_rect.contains(cursor_pos) {
        return None;
    }

    let world_pos = camera.viewport_to_world_2d(cam_gt, cursor_pos).ok()?;
    let (tx, ty) = world_to_tile(world_pos, map_h);
    if tx < map_w && ty < map_h {
        Some((tx, ty))
    } else {
        None
    }
}

/// 플레이어가 바라보는 정면 1칸 타일 좌표
fn compute_player_facing_tile(world: &mut World) -> Option<(u32, u32)> {
    let (map_w, map_h) = {
        let md = world.resource::<MapData>();
        (md.width, md.height)
    };
    let mut pq = world.query_filtered::<(&TilePosition, &Direction), With<Player>>();
    let (tp, dir) = pq.iter(world).next()?;
    let (dx, dy): (i32, i32) = match dir {
        Direction::Up => (0, -1),
        Direction::Down => (0, 1),
        Direction::Left => (-1, 0),
        Direction::Right => (1, 0),
    };
    let nx = tp.x as i32 + dx;
    let ny = tp.y as i32 + dy;
    if nx >= 0 && ny >= 0 && nx < map_w as i32 && ny < map_h as i32 {
        Some((nx as u32, ny as u32))
    } else {
        Some((tp.x, tp.y))
    }
}

/// 월드 커서 하이라이트 및 하단 16px 단색 편집 팔레트 바 동기화
fn sync_editor_visuals(world: &mut World) {
    let active = world.resource::<MapEditorState>().active;
    let pal = world.resource::<ScreenColorMask>().palette;

    if !active {
        let cursors: Vec<Entity> = world
            .query_filtered::<Entity, With<MapEditorCursor>>()
            .iter(world)
            .collect();
        for e in cursors {
            world.despawn(e);
        }
        let huds: Vec<Entity> = world
            .query_filtered::<Entity, With<MapEditorHudRoot>>()
            .iter(world)
            .collect();
        for e in huds {
            world.despawn(e);
        }
        return;
    }

    // 1. 월드 커서 하이라이트 스폰/이동
    let target = world.resource::<MapEditorState>().target_tile;
    let map_h = world.resource::<MapData>().height;
    let existing_cursor = world
        .query_filtered::<Entity, With<MapEditorCursor>>()
        .iter(world)
        .next();

    if let Some((tx, ty)) = target {
        let wx = tx as f32 * TILE_WIDTH + TILE_WIDTH / 2.0;
        let wy = (map_h.saturating_sub(ty + 1)) as f32 * TILE_HEIGHT + TILE_HEIGHT / 2.0;
        let c = pal.focus_accent.to_srgba();
        let cursor_color = Color::srgba(c.red, c.green, c.blue, 0.42);
        if let Some(ent) = existing_cursor {
            if let Some(mut tr) = world.get_mut::<Transform>(ent) {
                tr.translation = Vec3::new(wx, wy, 2.0);
            }
            if let Some(mut sp) = world.get_mut::<Sprite>(ent) {
                sp.color = cursor_color;
            }
        } else {
            world.spawn((
                Sprite {
                    color: cursor_color,
                    custom_size: Some(Vec2::new(TILE_WIDTH, TILE_HEIGHT)),
                    ..default()
                },
                Transform::from_translation(Vec3::new(wx, wy, 2.0)),
                MapEditorCursor,
            ));
        }
    }

    // 2. 상태 바 텍스트 실시간 갱신
    let status_line = {
        let ed = world.resource::<MapEditorState>();
        let md = world.resource::<MapData>();
        let pos_str = match ed.target_tile {
            Some((tx, ty)) => {
                let cur = md.get_tile(tx, ty).unwrap_or(0);
                format!("({},{})=[{}]", tx, ty, cur)
            }
            None => "(-,-)".to_string(),
        };
        let noclip_str = if ed.noclip { "ON" } else { "OFF" };
        let hint = if ed.status_hint.is_empty() {
            "좌클릭/E:배치 · 우클릭/X:바닥 · C:스포이드 · F8:저장".to_string()
        } else {
            ed.status_hint.clone()
        };
        format!(
            "[F9 편집] 브러시:{} | 대상:{} | 벽통과:{} | 미저장:{} | {}",
            ed.active_tile_label(),
            pos_str,
            noclip_str,
            ed.unsaved_edits,
            hint
        )
    };

    let has_hud = world
        .query_filtered::<Entity, With<MapEditorHudRoot>>()
        .iter(world)
        .next()
        .is_some();
    let hud_dirty = world.resource::<MapEditorState>().hud_dirty;

    if has_hud && !hud_dirty {
        let mut tq = world.query_filtered::<&mut Text, With<MapEditorStatusText>>();
        for mut txt in tq.iter_mut(world) {
            if txt.0 != status_line {
                txt.0 = status_line.clone();
            }
        }
        return;
    }

    // HUD 리빌드 (16px 둥근모꼴, 단색 CRT 팔레트)
    let old_huds: Vec<Entity> = world
        .query_filtered::<Entity, With<MapEditorHudRoot>>()
        .iter(world)
        .collect();
    for e in old_huds {
        world.despawn(e);
    }
    world.resource_mut::<MapEditorState>().hud_dirty = false;

    let active_tile_id = world.resource::<MapEditorState>().active_tile_id();
    let noclip_on = world.resource::<MapEditorState>().noclip;
    let font = world.resource::<AssetServer>().load(UI_FONT_PATH);

    let mut queue = bevy::ecs::world::CommandQueue::default();
    {
        let mut commands = Commands::new(&mut queue, world);
        commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(8.0),
                    right: Val::Px(8.0),
                    bottom: Val::Px(8.0),
                    padding: UiRect::all(Val::Px(8.0)),
                    row_gap: Val::Px(6.0),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(pal.panel_bg),
                BorderColor::from(pal.focus_accent),
                GlobalZIndex(45),
                MapEditorHudRoot,
            ))
            .with_children(|root| {
                // 상단 상태 + 기능 버튼 행
                root.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|top| {
                    top.spawn((
                        Text::new(status_line),
                        fixed_font(font.clone()),
                        TextColor(pal.focus_accent),
                        MapEditorStatusText,
                    ));

                    top.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|acts| {
                        let tools: &[(&str, EditorHudButton, bool)] = &[
                            (
                                if noclip_on { "[G] 벽통과:ON" } else { "[G] 벽통과" },
                                EditorHudButton::ToggleNoclip,
                                noclip_on,
                            ),
                            ("[U] 취소", EditorHudButton::Undo, false),
                            ("[F8] 저장", EditorHudButton::Save, true),
                            ("[F9] 닫기", EditorHudButton::Close, false),
                        ];
                        for &(lbl, act, highlight) in tools {
                            acts.spawn((
                                Button,
                                Node {
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(if highlight {
                                    pal.panel_bg_alt
                                } else {
                                    pal.void_bg
                                }),
                                BorderColor::from(if highlight {
                                    pal.focus_accent
                                } else {
                                    pal.border
                                }),
                                act,
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(lbl),
                                    fixed_font(font.clone()),
                                    TextColor(if highlight {
                                        pal.focus_accent
                                    } else {
                                        pal.primary
                                    }),
                                ));
                            });
                        }
                    });
                });

                // 하단 클릭형 타일 팔레트 칩 모음
                root.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(4.0),
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|strip| {
                    for (idx, item) in EDITOR_PALETTE.iter().enumerate() {
                        let selected = item.tile_id == active_tile_id;
                        strip
                            .spawn((
                                Button,
                                Node {
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(if selected {
                                    pal.primary
                                } else {
                                    pal.void_bg
                                }),
                                BorderColor::from(if selected {
                                    pal.focus_accent
                                } else {
                                    pal.border
                                }),
                                EditorHudButton::SelectPalette(idx),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(item.short_name),
                                    fixed_font(font.clone()),
                                    TextColor(if selected {
                                        pal.void_bg
                                    } else {
                                        pal.primary_mid
                                    }),
                                ));
                            });
                    }
                });
            });
    }
    queue.apply(world);
}
