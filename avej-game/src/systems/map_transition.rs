use crate::components::{MapEntity, Player, TilePosition};
use crate::resources::map_data::MapData;
use crate::resources::MapTransition;
use bevy::prelude::*;

/// 맵 전환 처리 시스템
#[allow(dead_code)]
pub fn map_transition_system(
    mut commands: Commands,
    mut transition: ResMut<MapTransition>,
    map_entities: Query<Entity, With<MapEntity>>,
    mut player_query: Query<(&mut Transform, &mut TilePosition), With<Player>>,
    current_map_data: Option<ResMut<MapData>>, // MapData might not exist initially? No, setup_map_system adds it.
    tile_sheet: Option<Res<crate::resources::tile_sheet::TileSheet>>, // Needed for rendering (passed to render_map_tiles)
    images: Res<Assets<Image>>,
    screen_color: Res<crate::resources::screen_color::ScreenColorMask>,
) {
    if let Some(target_map_id) = transition.target_map_id {
        eprintln!("[MapTransition] 전환 시작: 맵 ID {}", target_map_id);

        // 1. 기존 맵 엔티티 제거
        for entity in map_entities.iter() {
            commands.entity(entity).despawn();
        }

        // 2. 새 맵 데이터 로드
        match crate::systems::map_loader::load_map(target_map_id) {
            Ok(new_map_data) => {
                // 3. MapData 리소스 업데이트
                if let Some(mut map) = current_map_data {
                    *map = new_map_data.clone();
                } else {
                    commands.insert_resource(new_map_data.clone());
                }

                // 4. 새 맵 렌더링
                crate::systems::map_renderer::render_map_tiles_around(
                    &mut commands,
                    &new_map_data,
                    tile_sheet.as_deref(),
                    &images,
                    screen_color.color,
                    transition.target_position.or(new_map_data.spawn_pos),
                );

                // 5. NPC 스폰
                crate::systems::map_renderer::spawn_npcs(&mut commands, &new_map_data);

                // 6. 플레이어 위치 조정
                if let Some((mut transform, mut tile_pos)) = player_query.iter_mut().next() {
                    let (tx, ty) = if let Some(target_pos) = transition.target_position {
                        target_pos
                    } else {
                        // 기본 위치 (맵 파일에 정의된 시작점 또는 중앙)
                        (new_map_data.width / 2, new_map_data.height / 2)
                    };

                    use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
                    let world_x = tx as f32 * TILE_WIDTH + TILE_WIDTH / 2.0;
                    let world_y =
                        (new_map_data.height - ty - 1) as f32 * TILE_HEIGHT + TILE_HEIGHT / 2.0;

                    transform.translation.x = world_x;
                    transform.translation.y = world_y;
                    tile_pos.x = tx;
                    tile_pos.y = ty;

                    eprintln!("[MapTransition] 플레이어 이동: ({}, {})", tx, ty);
                } else {
                    // 플레이어가 없으면 새로 생성 (spawn_player reuse)
                    crate::systems::map_renderer::spawn_player(&mut commands, &new_map_data);
                }

                eprintln!("[MapTransition] 전환 완료");
            }
            Err(e) => {
                eprintln!("[MapTransition] 맵 로드 실패: {:?}", e);
            }
        }

        // 전환 완료 후 리셋
        transition.target_map_id = None;
        transition.target_position = None;
    }
}

/// 포탈(계단) 감지 시스템
#[allow(dead_code)]
pub fn check_portal_system(
    mut transition: ResMut<crate::resources::MapTransition>,
    player_query: Query<
        &crate::components::TilePosition,
        (
            With<crate::components::Player>,
            Changed<crate::components::TilePosition>,
        ),
    >,
    map_data: Res<crate::resources::map_data::MapData>,
) {
    // 이미 전환 중이면 체크하지 않음
    if transition.target_map_id.is_some() {
        return;
    }

    if let Some(player_pos) = player_query.iter().next() {
        // 현재 위치의 On 이벤트 확인
        for event in &map_data.events {
            // 이벤트 타입이 On이고 위치가 일치하는지 확인
            if event.event_type == crate::resources::map_data::EventType::On
                && event.pos.0 == player_pos.x
                && event.pos.1 == player_pos.y
            {
                // 테스트용 로직: ID=7이면 맵 전환 (타일 (5, 15))
                if event.id == 7 {
                    let next_map_id = if map_data.map_id == 1 { 2 } else { 1 };

                    // 맵 전환 예약 Test
                    // 맵 1 (6, 14) <-> 맵 2 (5, 15)
                    let target_pos = if next_map_id == 1 {
                        Some((6, 14)) // 맵 01 스폰 위치로 복귀
                    } else {
                        Some((5, 15)) // 맵 02
                    };

                    transition.schedule(next_map_id, target_pos);
                    eprintln!(
                        "[System] 포탈 작동! 맵 {} -> {} 이동 스케줄링됨.",
                        map_data.map_id, next_map_id
                    );
                }
            }
        }
    }
}
