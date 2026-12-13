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

    // 타일맵 렌더링 (텍스처 아틀라스 사용, 없으면 색상으로 폴백. 원본 g_colorMask 적용)
    render_map_tiles(
        &mut commands,
        &map_data,
        tile_sheet.as_deref(),
        &images,
        screen_color.color,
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
    use crate::components::{Npc, NpcId, NpcSpriteAnimation, NpcTilePosition};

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

        commands.spawn((
            Npc {
                name: npc_data.name.clone(),
                char_type: npc_data.char_type,
            },
            NpcId(idx as u32), // 원본 TalkData personalId = 배열 인덱스(0-based). map01: 0=빈이름, 1=도움맨1, 2=도움맨2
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
    }
    if !map_data.npcs.is_empty() {
        eprintln!("✅ NPC 스폰 완료: {}명", map_data.npcs.len());
    }
}

/// 타일맵 타일 렌더링
/// TileSheet가 있으면 텍스처 아틀라스 사용, 없으면 색상 사각형으로 폴백.
/// color_mask: 원본 g_colorMask (녹색/흰색/오렌지 등 단색 틴트)
pub fn render_map_tiles(
    commands: &mut Commands,
    map_data: &MapData,
    tile_sheet: Option<&TileSheet>,
    images: &Assets<Image>,
    color_mask: Color,
) {
    // 디버깅: TileSheet 상태 확인
    if tile_sheet.is_some() {
        eprintln!("[MapRenderer] TileSheet 리소스 발견");
        if let Some(ts) = tile_sheet {
            if images.contains(&ts.image) {
                let img_size = images.get(&ts.image).map(|img| img.size_f32());
                eprintln!("[MapRenderer] 이미지 Assets에 있음, 크기: {:?}", img_size);
            } else {
                eprintln!("[MapRenderer] 경고: TileSheet.image 핸들이 Assets에 없음");
            }
        }
    } else {
        eprintln!("[MapRenderer] TileSheet 리소스 없음 — 색상 폴백 사용");
    }

    let image_size = tile_sheet.and_then(|ts| images.get(&ts.image).map(|img| img.size_f32()));

    for y in 0..map_data.height {
        for x in 0..map_data.width {
            if let Some(tile_id) = map_data.get_tile(x, y) {
                // 타일 위치 계산
                let world_x = x as f32 * TILE_WIDTH;
                let world_y = (map_data.height - y - 1) as f32 * TILE_HEIGHT; // Y축 뒤집기

                let sprite = if let (Some(ts), Some(img_size)) = (tile_sheet, image_size) {
                    // 텍스처 아틀라스 사용
                    if let Some(rect) = ts.get_tile_rect(tile_id, img_size) {
                        // 첫 번째 타일만 로그 (너무 많이 출력 방지)
                        if x == 0 && y == 0 {
                            eprintln!("[MapRenderer] 타일 ID {} → rect: {:?}", tile_id, rect);
                        }
                        Sprite {
                            image: ts.image.clone(),
                            rect: Some(rect),
                            custom_size: Some(Vec2::new(TILE_WIDTH, TILE_HEIGHT)),
                            color: color_mask,
                            ..default()
                        }
                    } else {
                        // 타일 ID가 시트 범위를 벗어나면 색상으로 폴백
                        if x == 0 && y == 0 {
                            eprintln!(
                                "[MapRenderer] 타일 ID {} → rect 계산 실패 (범위 밖), 색상 폴백",
                                tile_id
                            );
                        }
                        fallback_color_sprite(tile_id, color_mask)
                    }
                } else {
                    // TileSheet 없으면 색상으로 폴백
                    fallback_color_sprite(tile_id, color_mask)
                };

                // Z-Index Sorting:
                // Floor (0.0) < Objects (0.05) < Shadow (0.1) < Wall (0.2)
                // < NPC (0.5) < Player (1.0)
                let z_index = if tile_id < 18
                    || matches!(
                        tile_id,
                        crate::core::tiles::SF_HATCH_OPEN
                            | crate::core::tiles::SF_PIPE_FLOOR_H
                            | crate::core::tiles::SF_PIPE_FLOOR_V
                            | crate::core::tiles::SF_AIRLOCK_OPEN
                    ) {
                    0.0 // Floor & walkable conduits
                } else if (54..72).contains(&tile_id)
                    || (144..=148).contains(&tile_id)
                    || crate::core::tiles::is_sf_object_tile(tile_id)
                {
                    0.05 // Objects (below shadows)
                } else {
                    0.2 // Walls & closed airlocks
                };

                // 타일 엔티티 생성
                let mut entity_cmds = commands.spawn((
                    sprite,
                    Transform::from_translation(Vec3::new(
                        world_x + TILE_WIDTH / 2.0,
                        world_y + TILE_HEIGHT / 2.0,
                        z_index,
                    )),
                    crate::components::MapEntity,
                    crate::components::TilePosition { x, y }, // Track tile position for updates
                ));

                // 그림자를 생성해야 하는 타일인지 확인 (시야를 막는 타일만 그림자 생성)
                if crate::core::tiles::casts_shadow(tile_id) {
                    entity_cmds.insert(crate::systems::shadow::ShadowCaster {
                        shadow_entity: None,
                    });
                }

                // 타일 애니메이션 (원본 분석 결과)
                // ID 21~26 (WALL_MOVEABLE_BASE ~ WALL_MOVEABLE_END) -> 6프레임 애니메이션 (ABCDEF)
                // 패턴: 21, 22, 23, 24, 25, 26 순환
                let anim_pattern = if tile_id >= 21 && tile_id <= 26 {
                    Some(vec![21, 22, 23, 24, 25, 26])
                } else {
                    None
                };

                if let Some(pattern) = anim_pattern {
                    // 현재 타일 ID에 맞는 시작 인덱스 계산
                    let start_idx = pattern.iter().position(|&x| x == tile_id).unwrap_or(0);

                    entity_cmds.insert(crate::systems::tile_animation::TileAnimation {
                        pattern,
                        timer: Timer::from_seconds(0.2, TimerMode::Repeating), // 원본 속도 추정 (약 0.2초)
                        current_idx: start_idx,
                    });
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
