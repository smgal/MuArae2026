//! 원작의 타일 표시 영역(`ProcessMap`)과 NPC 시선 판정을 이식합니다.
//!
//! 두 계산은 의도가 다릅니다.
//! - `process_map_visibility_system`: 로컬 렌더링 창 안에서 연결된 타일을 찾는 8방향 flood-fill
//! - `npc_line_of_sight_system`: 플레이어와 NPC 사이를 세 개의 Bresenham ray로 검사하는 실제 LOS

use crate::components::{MapEntity, Npc, NpcLineOfSight, Player, TilePosition};
use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
use crate::core::tiles::is_transmittable_tile;
use crate::resources::MapData;
use bevy::prelude::*;

// 시안 4-3 맵 뷰포트(약 647x542px = 약 23x17타일)를 빈틈없이 채우도록
// 로컬 ProcessMap 창을 좌우 -12..=12, 상하 -9..=9 (25x19타일)로 설정한다.
const PROCESS_MAP_MIN_X_OFFSET: i32 = -12;
const PROCESS_MAP_MAX_X_OFFSET: i32 = 12;
const PROCESS_MAP_MIN_Y_OFFSET: i32 = -9;
const PROCESS_MAP_MAX_Y_OFFSET: i32 = 9;
const PROCESS_MAP_WIDTH: usize = (PROCESS_MAP_MAX_X_OFFSET - PROCESS_MAP_MIN_X_OFFSET + 1) as usize;
const PROCESS_MAP_HEIGHT: usize =
    (PROCESS_MAP_MAX_Y_OFFSET - PROCESS_MAP_MIN_Y_OFFSET + 1) as usize;
const PROCESS_MAP_AREA: usize = PROCESS_MAP_WIDTH * PROCESS_MAP_HEIGHT;

const PROCESS_MAP_DIRECTIONS: [(i32, i32); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

/// `ProcessMap` 로컬 창의 방문/표시 상태입니다.
///
/// 창 크기가 항상 15×15이므로 좌표 HashSet 대신 고정 배열을 사용합니다.
struct ProcessMapMask {
    origin: (i32, i32),
    visible: [bool; PROCESS_MAP_AREA],
}

impl ProcessMapMask {
    fn new(start: (i32, i32)) -> Self {
        Self {
            origin: (
                start.0 + PROCESS_MAP_MIN_X_OFFSET,
                start.1 + PROCESS_MAP_MIN_Y_OFFSET,
            ),
            visible: [false; PROCESS_MAP_AREA],
        }
    }

    fn index(&self, position: (i32, i32)) -> Option<usize> {
        let local_x = position.0 - self.origin.0;
        let local_y = position.1 - self.origin.1;
        if local_x < 0
            || local_y < 0
            || local_x >= PROCESS_MAP_WIDTH as i32
            || local_y >= PROCESS_MAP_HEIGHT as i32
        {
            return None;
        }

        Some(local_y as usize * PROCESS_MAP_WIDTH + local_x as usize)
    }

    /// 창 안의 좌표를 표시하고, 처음 표시된 경우에만 `true`를 반환합니다.
    fn insert(&mut self, position: (i32, i32)) -> bool {
        let Some(index) = self.index(position) else {
            return false;
        };
        if self.visible[index] {
            return false;
        }

        self.visible[index] = true;
        true
    }

    fn contains(&self, position: (i32, i32)) -> bool {
        self.index(position)
            .is_some_and(|index| self.visible[index])
    }
}

/// 원작 `ProcessMap` 전파 규칙을 사용하는 15×15 로컬 창에서 보이는 타일 집합을 계산합니다.
///
/// 차단 타일 자체는 보이는 것으로 기록하지만 그 타일 너머로는 확장하지 않습니다.
/// 대각선 모서리 통과도 원작의 8방향 연결 규칙에 맞춰 그대로 허용합니다.
fn process_map_visible_tiles(map: &MapData, start: (i32, i32)) -> ProcessMapMask {
    let mut visible_tiles = ProcessMapMask::new(start);
    let mut stack = Vec::with_capacity(PROCESS_MAP_AREA);
    if is_position_in_map(map, start) && visible_tiles.insert(start) {
        stack.push(start);
    }

    while let Some((x, y)) = stack.pop() {
        let Some(tile_id) = map.get_tile(x as u32, y as u32) else {
            continue;
        };
        if !is_transmittable_tile(tile_id) {
            continue;
        }

        for (dx, dy) in PROCESS_MAP_DIRECTIONS {
            let next = (x + dx, y + dy);
            if is_position_in_map(map, next) && visible_tiles.insert(next) {
                stack.push(next);
            }
        }
    }

    visible_tiles
}

fn is_position_in_map(map: &MapData, position: (i32, i32)) -> bool {
    position.0 >= 0
        && position.1 >= 0
        && position.0 < map.width as i32
        && position.1 < map.height as i32
}

/// 플레이어 주변의 원작식 `ProcessMap` 영역만 맵 타일에 반영합니다.
pub fn process_map_visibility_system(
    player_query: Query<Ref<TilePosition>, With<Player>>,
    mut tile_query: Query<(&TilePosition, &mut Visibility), (With<MapEntity>, Without<Npc>)>,
    map_data_res: Option<Res<MapData>>,
) {
    let Some(map) = map_data_res else { return };
    let Some(player_position) = player_query.iter().next() else {
        return;
    };

    if !map.is_changed() && !player_position.is_changed() {
        return;
    }

    let visible_tiles =
        process_map_visible_tiles(&map, (player_position.x as i32, player_position.y as i32));

    for (tile_position, mut visibility) in &mut tile_query {
        let next = if visible_tiles.contains((tile_position.x as i32, tile_position.y as i32)) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };

        if *visibility != next {
            *visibility = next;
        }
    }
}

/// Bevy 월드 좌표를 원작 맵의 좌상단 기준 픽셀 좌표로 바꿉니다.
fn transform_to_map_pixel(transform: &Transform, map_height: u32) -> IVec2 {
    IVec2::new(
        transform.translation.x.round() as i32,
        (map_height as f32 * TILE_HEIGHT - transform.translation.y).round() as i32,
    )
}

/// 두 타일 좌표 사이에 시선이 도달하는지 검사한다 (포커스 시스템의 벽 너머 투시 방지용).
/// 인접 1타일 이내 대상은 원작과 동일하게 항상 도달 가능으로 판정한다.
pub fn is_tile_visible_from(map: &MapData, from: (u32, u32), to: (u32, u32)) -> bool {
    let start = IVec2::new(
        from.0 as i32 * TILE_WIDTH as i32 + TILE_WIDTH as i32 / 2,
        from.1 as i32 * TILE_HEIGHT as i32 + TILE_HEIGHT as i32 / 2,
    );
    let end = IVec2::new(
        to.0 as i32 * TILE_WIDTH as i32 + TILE_WIDTH as i32 / 2,
        to.1 as i32 * TILE_HEIGHT as i32 + TILE_HEIGHT as i32 / 2,
    );
    is_my_eyes_reached(map, start, end)
}

/// 원작 `IsMyEyesReached` 방식으로 두 맵 픽셀 사이의 투과 여부를 검사합니다.
///
/// 시작 타일 이후 Bresenham 선분이 새 타일로 진입할 때마다 확인하며, 맵 밖 또는
/// 비투과 타일을 만나면 즉시 도달하지 못한 것으로 판정합니다.
fn is_my_eyes_reached(map: &MapData, start: IVec2, end: IVec2) -> bool {
    let tile_width = TILE_WIDTH as i32;
    let tile_height = TILE_HEIGHT as i32;

    // 원작은 한 타일 이내의 대상은 타일 투과성 검사 없이 항상 보이는 것으로 처리한다.
    if (start.x - end.x).abs() <= tile_width && (start.y - end.y).abs() <= tile_height {
        return true;
    }

    let (mut x1, mut y1) = (start.x, start.y);
    let (mut x2, mut y2) = (end.x, end.y);
    if x1 > x2 {
        std::mem::swap(&mut x1, &mut x2);
        std::mem::swap(&mut y1, &mut y2);
    }

    let dx = x2 - x1;
    let mut dy = y2 - y1;
    let y_direction = if dy < 0 { -1 } else { 1 };
    let x_direction = if dx < 0 { -1 } else { 1 };

    if dx >= dy * y_direction {
        if y_direction < 0 {
            dy = -dy;
        }

        let mut decision = 2 * dy - dx;
        let increment_right = 2 * dy;
        let increment_up_right = 2 * (dy - dx);
        let (mut x, mut y) = (x1, y1);
        // Pascal의 signed `div`와 같은 0 방향 절단을 사용한다.
        let mut previous_tile = (x / tile_width, y / tile_height);

        while x < x2 {
            x += 1;
            if decision <= 0 {
                decision += increment_right;
            } else {
                decision += increment_up_right;
                y += y_direction;
            }

            let tile = (x / tile_width, y / tile_height);
            if tile != previous_tile {
                if !is_transmittable_map_tile(map, tile) {
                    return false;
                }
                previous_tile = tile;
            }
        }
    } else {
        if y_direction < 0 {
            dy = -dy;
        }

        let mut decision = 2 * dx - dy;
        let increment_right = 2 * dx;
        let increment_up_right = 2 * (dx - dy);
        let (mut x, mut y) = (x1, y1);
        let mut previous_tile = (x / tile_width, y / tile_height);

        while y * y_direction < y2 * y_direction {
            y += y_direction;
            if decision <= 0 {
                decision += increment_right;
            } else {
                decision += increment_up_right;
                x += x_direction;
            }

            let tile = (x / tile_width, y / tile_height);
            if tile != previous_tile {
                if !is_transmittable_map_tile(map, tile) {
                    return false;
                }
                previous_tile = tile;
            }
        }
    }

    true
}

fn is_transmittable_map_tile(map: &MapData, tile: (i32, i32)) -> bool {
    if tile.0 < 0 || tile.1 < 0 || tile.0 >= map.width as i32 || tile.1 >= map.height as i32 {
        return false;
    }

    map.get_tile(tile.0 as u32, tile.1 as u32)
        .is_some_and(is_transmittable_tile)
}

/// NPC 중심과 시선 방향에 수직인 양측 지점으로 세 개의 ray 종점을 만듭니다.
fn npc_ray_targets(viewer: IVec2, npc_center: IVec2) -> [IVec2; 3] {
    let direction = (npc_center - viewer).as_vec2();
    let perpendicular = if direction.length_squared() > f32::EPSILON {
        Vec2::new(-direction.y, direction.x).normalize()
    } else {
        Vec2::X
    };
    let half_extent = Vec2::new(TILE_WIDTH * 0.5 * 0.9, TILE_HEIGHT * 0.5 * 0.9);
    let lateral_offset = perpendicular * half_extent;
    let center = npc_center.as_vec2();
    let left = center + lateral_offset;
    let right = center - lateral_offset;

    [
        npc_center,
        IVec2::new(left.x.round() as i32, left.y.round() as i32),
        IVec2::new(right.x.round() as i32, right.y.round() as i32),
    ]
}

fn npc_rays_reached(map: &MapData, viewer: IVec2, npc_center: IVec2) -> u8 {
    npc_ray_targets(viewer, npc_center)
        .into_iter()
        .filter(|target| is_my_eyes_reached(map, viewer, *target))
        .count() as u8
}

/// 플레이어에서 각 NPC의 중심과 양측으로 세 ray를 쏴 NPC 가시성을 갱신합니다.
pub fn npc_line_of_sight_system(
    player_query: Query<Ref<Transform>, (With<Player>, Without<Npc>)>,
    mut npc_query: Query<
        (Ref<Transform>, &mut Visibility, &mut NpcLineOfSight),
        (With<Npc>, Without<Player>),
    >,
    map_data_res: Option<Res<MapData>>,
) {
    let Some(map) = map_data_res else { return };
    let Some(player_transform) = player_query.iter().next() else {
        return;
    };

    let update_all = map.is_changed() || player_transform.is_changed();
    let player_pixel = transform_to_map_pixel(&player_transform, map.height);

    for (npc_transform, mut visibility, mut line_of_sight) in &mut npc_query {
        if !update_all && !npc_transform.is_changed() {
            continue;
        }

        let npc_center = transform_to_map_pixel(&npc_transform, map.height);
        // 256×256 대도시 최적화: 뷰포트 반경(약 16타일) 바깥 NPC는 Bresenham 레이 생략 후 숨김 처리
        let max_dx = (TILE_WIDTH as i32) * 16;
        let max_dy = (TILE_HEIGHT as i32) * 14;
        let rays_reached = if (npc_center.x - player_pixel.x).abs() > max_dx
            || (npc_center.y - player_pixel.y).abs() > max_dy
        {
            0
        } else {
            npc_rays_reached(&map, player_pixel, npc_center)
        };

        let next_visibility = if rays_reached == 0 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if *visibility != next_visibility {
            *visibility = next_visibility;
        }

        if line_of_sight.rays_reached != rays_reached {
            line_of_sight.rays_reached = rays_reached;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::tiles::OBJ_DOOR_WINDOWED_CLOSE;
    use crate::systems::collision::{player_collision_system, tile_to_world};

    fn tile_center(x: i32, y: i32) -> IVec2 {
        IVec2::new(
            x * TILE_WIDTH as i32 + TILE_WIDTH as i32 / 2,
            y * TILE_HEIGHT as i32 + TILE_HEIGHT as i32 / 2,
        )
    }

    #[test]
    fn bresenham_is_blocked_by_an_isolated_wall() {
        let mut map = MapData::new(0, 3, 1);
        assert!(map.set_tile(1, 0, 18));

        assert!(!is_my_eyes_reached(
            &map,
            tile_center(0, 0),
            tile_center(2, 0),
        ));
    }

    #[test]
    fn bresenham_passes_through_a_windowed_closed_door() {
        let mut map = MapData::new(0, 3, 1);
        assert!(map.set_tile(1, 0, OBJ_DOOR_WINDOWED_CLOSE));

        assert!(is_my_eyes_reached(
            &map,
            tile_center(0, 0),
            tile_center(2, 0),
        ));
    }

    #[test]
    fn adjacent_target_uses_the_original_unconditional_reach_rule() {
        let mut map = MapData::new(0, 2, 2);
        assert!(map.set_tile(1, 1, 18));

        assert!(is_my_eyes_reached(
            &map,
            tile_center(0, 0),
            tile_center(1, 1),
        ));
    }

    #[test]
    fn npc_visibility_counts_all_three_rays() {
        let mut map = MapData::new(0, 5, 5);
        let viewer = tile_center(0, 2);
        let npc = tile_center(4, 2);

        assert_eq!(npc_rays_reached(&map, viewer, npc), 3);

        for y in 0..map.height {
            assert!(map.set_tile(2, y, 18));
        }
        assert_eq!(npc_rays_reached(&map, viewer, npc), 0);
    }

    #[test]
    fn process_map_keeps_original_detour_and_diagonal_connections() {
        let mut detour_map = MapData::new(0, 5, 5);
        assert!(detour_map.set_tile(2, 2, 18));
        let detour_visible = process_map_visible_tiles(&detour_map, (1, 2));
        assert!(
            detour_visible.contains((2, 2)),
            "차단 타일 자체는 보여야 함"
        );
        assert!(
            detour_visible.contains((3, 2)),
            "ProcessMap은 단독 벽을 우회해 반대편에 도달해야 함"
        );

        let mut diagonal_map = MapData::new(0, 3, 3);
        assert!(diagonal_map.set_tile(1, 0, 18));
        assert!(diagonal_map.set_tile(0, 1, 18));
        let diagonal_visible = process_map_visible_tiles(&diagonal_map, (0, 0));
        assert!(
            diagonal_visible.contains((1, 1)),
            "원작 호환을 위해 막힌 모서리 사이의 대각선 연결을 유지해야 함"
        );
    }

    #[test]
    fn process_map_cannot_detour_outside_the_local_window() {
        let mut map = MapData::new(0, 35, 35);
        let start = (15, 15);

        for y in (start.1 + PROCESS_MAP_MIN_Y_OFFSET)..=(start.1 + PROCESS_MAP_MAX_Y_OFFSET) {
            assert!(map.set_tile(16, y as u32, 18));
        }

        let visible = process_map_visible_tiles(&map, start);
        assert!(visible.contains((16, 15)), "경계 벽 자체는 보여야 함");
        assert!(
            !visible.contains((17, 15)),
            "로컬 창 밖으로 나갔다가 벽 뒤로 재진입하면 안 됨"
        );
        assert!(
            !visible.contains((15, start.1 + PROCESS_MAP_MIN_Y_OFFSET - 1)),
            "로컬 창 밖 타일은 표시하지 않음"
        );
        assert!(
            !visible.contains((15, start.1 + PROCESS_MAP_MAX_Y_OFFSET + 1)),
            "로컬 창 밖 타일은 표시하지 않음"
        );
    }

    #[test]
    fn process_map_covers_the_extra_left_viewport_column() {
        let map = MapData::new(0, 35, 35);
        let start = (15, 15);
        let visible = process_map_visible_tiles(&map, start);

        assert!(
            visible.contains((start.0 + PROCESS_MAP_MIN_X_OFFSET, start.1)),
            "시안 4-3 뷰포트 왼쪽 경계 타일까지 표시해야 함"
        );
        assert!(visible.contains((start.0 + PROCESS_MAP_MAX_X_OFFSET, start.1)));
        assert!(!visible.contains((start.0 + PROCESS_MAP_MIN_X_OFFSET - 1, start.1)));
        assert!(!visible.contains((start.0 + PROCESS_MAP_MAX_X_OFFSET + 1, start.1)));
    }

    #[test]
    fn unchanged_player_tile_does_not_recompute_the_process_map() {
        let map = MapData::new(0, 3, 3);
        let player_world = tile_to_world(1, 1, map.height);
        let mut app = App::new();
        app.insert_resource(map).add_systems(
            Update,
            (player_collision_system, process_map_visibility_system).chain(),
        );

        app.world_mut().spawn((
            Player {
                name: "test player".to_string(),
                movement_accumulator: Vec2::ZERO,
            },
            TilePosition { x: 1, y: 1 },
            Transform::from_xyz(player_world.x, player_world.y, 1.0),
        ));
        let tile = app
            .world_mut()
            .spawn((
                MapEntity,
                TilePosition { x: 0, y: 0 },
                Visibility::Inherited,
            ))
            .id();

        app.update();
        *app.world_mut()
            .get_mut::<Visibility>(tile)
            .expect("test tile visibility") = Visibility::Hidden;

        app.update();

        assert_eq!(
            app.world().get::<Visibility>(tile),
            Some(&Visibility::Hidden),
            "동일 타일 재대입으로 변경 감지를 오염시키면 ProcessMap이 다시 실행됨"
        );
    }
}
