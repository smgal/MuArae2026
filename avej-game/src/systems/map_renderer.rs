use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
use crate::resources::map_data::MapData;
use crate::resources::screen_color::ScreenColorMask;
use crate::resources::tile_sheet::TileSheet;
use bevy::prelude::*;

/// 맵 렌더링 상태를 추적하는 리소스
/// 향후 사용 예정
#[derive(Resource, Default)]
#[allow(dead_code)]
struct MapRenderState {
    rendered: bool,
}

/// 타일맵 렌더링 시스템
/// 현재는 setup_map_system에서 한 번만 실행되므로 사용하지 않음
/// 향후 동적 타일 업데이트를 위해 준비됨

/// 대규모 맵(예: 256×256)에서 뷰포트 슬라이딩 윈도우 렌더링을 활성화하는 타일 수 임계치
pub const WINDOWED_MAP_THRESHOLD: u32 = 2500;
/// 슬라이딩 윈도우 반경 (31×25 = 최대 775개 타일 엔티티만 유지 -> 256×256에서도 60fps 보장)
pub const TILE_WINDOW_HALF_X: i32 = 15;
pub const TILE_WINDOW_HALF_Y: i32 = 12;

/// 맵 데이터 로드 및 렌더링 초기화 시스템
pub fn setup_map_system(
    mut commands: Commands,
    _asset_server: Res<AssetServer>,
    tile_sheet: Option<Res<TileSheet>>,
    images: Res<Assets<Image>>,
    screen_color: Res<ScreenColorMask>,
    map_data: Res<MapData>,
) {
    // MapData는 이미 setup_initial_map_exclusive에서 채워졌음

    // 카메라 설정 (플레이어 시작 위치로 즉시 스냅)
    let (start_x, start_y) = map_data
        .spawn_pos
        .unwrap_or((map_data.width / 2, map_data.height / 2));
    let cam_x = start_x as f32 * TILE_WIDTH + TILE_WIDTH / 2.0;
    let cam_y = (map_data.height - start_y - 1) as f32 * TILE_HEIGHT + TILE_HEIGHT / 2.0;
    commands.spawn((
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(screen_color.palette.void_bg),
            ..default()
        },
        crate::components::MainCamera,
        Transform::from_translation(Vec3::new(cam_x, cam_y, 1000.0)),
    ));

    // 타일맵 렌더링 (대규모 맵은 플레이어 주변 31×25 슬라이딩 윈도우만 스폰)
    render_map_tiles_around(
        &mut commands,
        &map_data,
        tile_sheet.as_deref(),
        &images,
        screen_color.color,
        Some((start_x, start_y)),
    );

    // 플레이어 스폰 (맵 데이터 로드 후 실행)
    spawn_player(&mut commands, &map_data);
    // NPC 스폰 (맵 데이터의 npcs 리스트 기준)
    spawn_npcs(&mut commands, &map_data);

    // 렌더링 상태 리소스 추가 (향후 사용 예정)
    commands.insert_resource(MapRenderState::default());
}

/// 플레이어 스폰 함수
pub fn spawn_player(commands: &mut Commands, map_data: &MapData) {
    use crate::components::{Direction, Player, TilePosition};
    use crate::systems::player_sprite::PlayerSpriteAnimation;

    // 플레이어 시작 위치 (맵 지정 spawn_pos 우선, 없으면 맵 중앙)
    let (start_x, start_y) = map_data
        .spawn_pos
        .unwrap_or((map_data.width / 2, map_data.height / 2));

    // Y축 변환: 맵 데이터 Y를 Bevy 월드 좌표로 변환
    let world_x = start_x as f32 * TILE_WIDTH + TILE_WIDTH / 2.0;
    let world_y = (map_data.height - start_y - 1) as f32 * TILE_HEIGHT + TILE_HEIGHT / 2.0;

    let mut initial_inventory = crate::components::Inventory::default();
    // SF 추리 데모 감찰관 기본 장비 (수첩 + 청동 기압계 + 프리즘 거울)
    use crate::resources::item_registry::demo_items;
    initial_inventory.add_item(crate::components::Item::new(demo_items::CASE_DOSSIER, 0, 0));
    initial_inventory.add_item(crate::components::Item::new(demo_items::BAROMETER, 0, 0));
    initial_inventory.add_item(crate::components::Item::new(demo_items::PRISM_MIRROR, 0, 0));

    // 플레이어 엔티티 생성
    commands.spawn((
        Player {
            name: "카일".to_string(),
            movement_accumulator: Vec2::ZERO,
        },
        TilePosition {
            x: start_x,
            y: start_y,
        },
        Direction::Down,
        crate::components::InputDirection::default(),
        PlayerSpriteAnimation { phase: 0 },
        Sprite {
            // 초기 스프라이트는 update_player_sprite_system에서 설정됨
            custom_size: Some(Vec2::new(TILE_WIDTH, TILE_HEIGHT)),
            ..default()
        },
        Transform::from_translation(Vec3::new(world_x, world_y, 1.0)),
        crate::components::PlayerAbility {
            strength: 15,
            intelligence: 18,
            dexterity: 14,
            charisma: 12,
            luck: 20,
        },
        crate::components::PlayerParameter {
            hp: 100,
            mp: 40,
            gold: 120,
        },
        initial_inventory,
    ));

    eprintln!(
        "✅ 플레이어 스폰 완료: 타일 위치 ({}, {}), 월드 위치 ({}, {})",
        start_x, start_y, world_x, world_y
    );
}

/// NPC 스폰 함수 (맵 데이터의 npcs 기준)
pub fn spawn_npcs(commands: &mut Commands, map_data: &MapData) {
    use crate::components::{Npc, NpcId, NpcPatrol, NpcSpriteAnimation, NpcTilePosition};

    for (idx, npc_data) in map_data.npcs.iter().enumerate() {
        let (tx, ty) = npc_data.pos;
        if !map_data.is_valid_position(tx, ty) {
            eprintln!(
                "[NPC] 스킵: {} — 위치 ({}, {})가 맵 범위 밖",
                npc_data.name, tx, ty
            );
            continue;
        }
        let world_x = tx as f32 * TILE_WIDTH + TILE_WIDTH / 2.0;
        let world_y = (map_data.height - ty - 1) as f32 * TILE_HEIGHT + TILE_HEIGHT / 2.0;

        let mut entity_cmds = commands.spawn((
            Npc {
                name: npc_data.name.clone(),
                char_type: npc_data.char_type,
            },
            NpcId(idx as u32), // 원본 TalkData personalId = 배열 인덱스(0-based).
            NpcTilePosition { x: tx, y: ty },
            crate::components::TilePosition { x: tx, y: ty }, // Visibility system uses this
            NpcSpriteAnimation {
                phase: idx as u32, // 원본 m_ani_pattern_inc에 해당, NPC별로 다른 위상
            },
            Sprite {
                custom_size: Some(Vec2::new(TILE_WIDTH, TILE_HEIGHT)),
                ..default()
            },
            Transform::from_translation(Vec3::new(world_x, world_y, 0.5)), // NPCs remain visible above shadows (0.1)
            crate::components::MapEntity,
        ));

        if npc_data.patrol_waypoints.len() >= 2 || npc_data.is_android {
            let interval = if npc_data.patrol_interval > 0.0 {
                npc_data.patrol_interval
            } else if npc_data.is_android {
                0.85
            } else {
                1.35
            };
            entity_cmds.insert(NpcPatrol {
                waypoints: npc_data.patrol_waypoints.clone(),
                current_target: 1.min(npc_data.patrol_waypoints.len().saturating_sub(1)),
                step_interval: interval,
                elapsed: (idx as f32) * 0.2,
                stunned_secs: 0.0,
                is_android: npc_data.is_android,
            });
        }
    }
    if !map_data.npcs.is_empty() {
        eprintln!("✅ NPC 스폰 완료: {}명", map_data.npcs.len());
    }
}

/// 단일 타일 엔티티 스폰 헬퍼 (전체 렌더 및 256×256 슬라이딩 윈도우 공용)
#[allow(clippy::too_many_arguments)]
fn spawn_single_tile(
    commands: &mut Commands,
    map_data: &MapData,
    x: u32,
    y: u32,
    tile_id: u32,
    tile_sheet: Option<&TileSheet>,
    image_size: Option<Vec2>,
    color_mask: Color,
    initial_hidden: bool,
) {
    let world_x = x as f32 * TILE_WIDTH;
    let world_y = (map_data.height - y - 1) as f32 * TILE_HEIGHT;

    let sprite = if let (Some(ts), Some(img_size)) = (tile_sheet, image_size) {
        if let Some(rect) = ts.get_tile_rect(tile_id, img_size) {
            Sprite {
                image: ts.image.clone(),
                rect: Some(rect),
                custom_size: Some(Vec2::new(TILE_WIDTH, TILE_HEIGHT)),
                color: color_mask,
                ..default()
            }
        } else {
            fallback_color_sprite(tile_id, color_mask)
        }
    } else {
        fallback_color_sprite(tile_id, color_mask)
    };

    // Z-Index Sorting:
    // Floor (0.0) < Objects (0.05) < Shadow (0.1) < Wall (0.2) < NPC (0.5) < Player (1.0)
    let z_index = if tile_id < 18
        || matches!(
            tile_id,
            crate::core::tiles::SF_HATCH_OPEN
                | crate::core::tiles::SF_PIPE_FLOOR_H
                | crate::core::tiles::SF_PIPE_FLOOR_V
                | crate::core::tiles::SF_AIRLOCK_OPEN
                | crate::core::tiles::CITY_ROAD
                | crate::core::tiles::CITY_SIDEWALK
                | crate::core::tiles::CITY_SLIDEWALK_H
                | crate::core::tiles::CITY_SLIDEWALK_V
                | crate::core::tiles::CITY_ELEVATOR_FLOOR
                | crate::core::tiles::CITY_SUBWAY_TRACK
                | crate::core::tiles::CITY_SEWER_GRATE
                | crate::core::tiles::CITY_GATE_OPEN
        ) {
        0.0
    } else if (54..72).contains(&tile_id)
        || (144..=148).contains(&tile_id)
        || crate::core::tiles::is_sf_object_tile(tile_id)
        || matches!(
            tile_id,
            crate::core::tiles::CITY_FENCE | crate::core::tiles::CITY_GATE_CLOSE
        )
    {
        0.05
    } else {
        0.2
    };

    let vis = if initial_hidden {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };

    let mut entity_cmds = commands.spawn((
        sprite,
        Transform::from_translation(Vec3::new(
            world_x + TILE_WIDTH / 2.0,
            world_y + TILE_HEIGHT / 2.0,
            z_index,
        )),
        vis,
        crate::components::MapEntity,
        crate::components::TilePosition { x, y },
    ));

    if crate::core::tiles::casts_shadow(tile_id) {
        entity_cmds.insert(crate::systems::shadow::ShadowCaster {
            shadow_entity: None,
        });
    }

    if (21..=26).contains(&tile_id) {
        let pattern = vec![21, 22, 23, 24, 25, 26];
        let start_idx = pattern.iter().position(|&id| id == tile_id).unwrap_or(0);
        entity_cmds.insert(crate::systems::tile_animation::TileAnimation {
            pattern,
            timer: Timer::from_seconds(0.2, TimerMode::Repeating),
            current_idx: start_idx,
        });
    }
}

/// 타일맵 타일 렌더링 (소형 맵은 전체, 256×256 등 대형 맵은 `center` 주변 31×25 슬라이딩 윈도우만 스폰)
pub fn render_map_tiles_around(
    commands: &mut Commands,
    map_data: &MapData,
    tile_sheet: Option<&TileSheet>,
    images: &Assets<Image>,
    color_mask: Color,
    center: Option<(u32, u32)>,
) {
    let image_size = tile_sheet.and_then(|ts| images.get(&ts.image).map(|img| img.size_f32()));
    let is_windowed = map_data.width * map_data.height > WINDOWED_MAP_THRESHOLD;

    let (x_min, x_max, y_min, y_max) = if is_windowed {
        let (cx, cy) = center
            .or(map_data.spawn_pos)
            .unwrap_or((map_data.width / 2, map_data.height / 2));
        (
            (cx as i32 - TILE_WINDOW_HALF_X).max(0) as u32,
            (cx as i32 + TILE_WINDOW_HALF_X).min(map_data.width.saturating_sub(1) as i32) as u32,
            (cy as i32 - TILE_WINDOW_HALF_Y).max(0) as u32,
            (cy as i32 + TILE_WINDOW_HALF_Y).min(map_data.height.saturating_sub(1) as i32) as u32,
        )
    } else {
        (
            0,
            map_data.width.saturating_sub(1),
            0,
            map_data.height.saturating_sub(1),
        )
    };

    if map_data.width == 0 || map_data.height == 0 {
        return;
    }

    for y in y_min..=y_max {
        for x in x_min..=x_max {
            if let Some(tile_id) = map_data.get_tile(x, y) {
                spawn_single_tile(
                    commands, map_data, x, y, tile_id, tile_sheet, image_size, color_mask, false,
                );
            }
        }
    }
}

/// 대규모 맵(256×256)에서 플레이어 이동에 맞춰 31×25 타일 윈도우를 실시간 동기화하는 시스템
/// 범위를 벗어난 타일과 그 그림자 엔티티를 제거하고, 새로 시야 창에 진입한 타일만 스폰한다.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_tile_window_system(
    mut commands: Commands,
    map_data: Res<MapData>,
    tile_sheet: Option<Res<TileSheet>>,
    images: Res<Assets<Image>>,
    screen_color: Res<ScreenColorMask>,
    player_query: Query<&crate::components::TilePosition, With<crate::components::Player>>,
    tile_query: Query<
        (
            Entity,
            &crate::components::TilePosition,
            Option<&crate::systems::shadow::ShadowCaster>,
        ),
        (
            With<crate::components::MapEntity>,
            Without<crate::components::Npc>,
        ),
    >,
    mut last_window: Local<Option<(u32, u32, u32)>>,
) {
    if map_data.width * map_data.height <= WINDOWED_MAP_THRESHOLD {
        *last_window = None;
        return;
    }
    let Some(p_tile) = player_query.iter().next() else {
        return;
    };
    let key = (map_data.map_id, p_tile.x, p_tile.y);
    if !map_data.is_changed() && *last_window == Some(key) {
        return;
    }
    *last_window = Some(key);

    let x_min = (p_tile.x as i32 - TILE_WINDOW_HALF_X).max(0) as u32;
    let x_max =
        (p_tile.x as i32 + TILE_WINDOW_HALF_X).min(map_data.width.saturating_sub(1) as i32) as u32;
    let y_min = (p_tile.y as i32 - TILE_WINDOW_HALF_Y).max(0) as u32;
    let y_max =
        (p_tile.y as i32 + TILE_WINDOW_HALF_Y).min(map_data.height.saturating_sub(1) as i32) as u32;

    let mut existing = std::collections::HashSet::with_capacity(800);
    for (entity, tp, caster) in tile_query.iter() {
        if tp.x < x_min || tp.x > x_max || tp.y < y_min || tp.y > y_max {
            if let Some(shadow_id) = caster.and_then(|c| c.shadow_entity) {
                commands.entity(shadow_id).despawn();
            }
            commands.entity(entity).despawn();
        } else {
            existing.insert((tp.x, tp.y));
        }
    }

    let image_size = tile_sheet
        .as_ref()
        .and_then(|ts| images.get(&ts.image).map(|img| img.size_f32()));

    for y in y_min..=y_max {
        for x in x_min..=x_max {
            if !existing.contains(&(x, y)) {
                if let Some(tile_id) = map_data.get_tile(x, y) {
                    spawn_single_tile(
                        &mut commands,
                        &map_data,
                        x,
                        y,
                        tile_id,
                        tile_sheet.as_deref(),
                        image_size,
                        screen_color.color,
                        true,
                    );
                }
            }
        }
    }
}

/// TileSheet가 없거나 타일 ID가 범위를 벗어날 때 사용하는 색상 스프라이트 (color_mask 적용)
fn fallback_color_sprite(tile_id: u32, tint: Color) -> Sprite {
    let base = match tile_id {
        id if id < 18 => Color::srgb(0.8, 0.8, 0.8), // 바닥
        id if id < 36 => Color::srgb(0.4, 0.4, 0.4), // 벽
        id if id < 54 => Color::srgb(0.6, 0.4, 0.2), // 문/창문
        id if id < 72 => Color::srgb(0.5, 0.3, 0.1), // 오브젝트
        _ => Color::srgb(0.2, 0.2, 0.2),             // 기타
    };
    let b = base.to_srgba();
    let t = tint.to_srgba();
    let color = Color::srgba(b.red * t.red, b.green * t.green, b.blue * t.blue, 1.0);
    Sprite {
        color,
        custom_size: Some(Vec2::new(TILE_WIDTH, TILE_HEIGHT)),
        ..default()
    }
}

/// Update map tiles when MapData changes (e.g., door toggle)
pub fn update_map_tiles_system(
    map_data: Res<MapData>,
    tile_sheet: Option<Res<TileSheet>>,
    images: Res<Assets<Image>>,
    screen_color: Res<ScreenColorMask>,
    mut tile_query: Query<
        (&crate::components::TilePosition, &mut Sprite),
        (
            With<crate::components::MapEntity>,
            Without<crate::components::Npc>,
        ),
    >,
    mut main_camera_query: Query<&mut Camera, With<crate::components::MainCamera>>,
) {
    // MapData 또는 ScreenColorMask가 변경되었을 때 갱신 (F2 색조 전환 즉시 반영)
    if !map_data.is_changed() && !screen_color.is_changed() {
        return;
    }

    if screen_color.is_changed() {
        for mut cam in main_camera_query.iter_mut() {
            cam.clear_color = ClearColorConfig::Custom(screen_color.palette.void_bg);
        }
    }

    let image_size = tile_sheet
        .as_ref()
        .and_then(|ts| images.get(&ts.image).map(|img| img.size_f32()));

    // Update each tile entity's sprite based on current MapData
    for (tile_pos, mut sprite) in tile_query.iter_mut() {
        if let Some(tile_id) = map_data.get_tile(tile_pos.x, tile_pos.y) {
            // Update sprite to match current tile_id
            if let (Some(ts), Some(img_size)) = (tile_sheet.as_ref(), image_size) {
                // Use texture atlas
                if let Some(rect) = ts.get_tile_rect(tile_id, img_size) {
                    sprite.image = ts.image.clone();
                    sprite.rect = Some(rect);
                    sprite.custom_size = Some(Vec2::new(TILE_WIDTH, TILE_HEIGHT));
                    sprite.color = screen_color.color;
                } else {
                    // Fallback to color
                    *sprite = fallback_color_sprite(tile_id, screen_color.color);
                }
            } else {
                // No tile sheet, use color fallback
                *sprite = fallback_color_sprite(tile_id, screen_color.color);
            }
        }
    }
}
