use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// 타일 ID 타입
#[allow(dead_code)]
pub type TileId = u32;

/// 맵 이벤트 타입
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(dead_code)]
pub enum EventType {
    On,          // 플레이어가 타일에 도착했을 때
    Open,        // 문 열기
    Read,        // 읽기
    ReadQuery,   // 읽기 쿼리
    Search,      // 검색
    SearchQuery, // 검색 쿼리
    Action,      // 액션
    Time,        // 시간 이벤트
}

/// 맵 이벤트
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct MapEvent {
    /// 이벤트 위치 (타일 좌표)
    pub pos: (u32, u32),
    /// 이벤트 타입
    pub event_type: EventType,
    /// 이벤트 ID
    pub id: i32,
    /// 이벤트 플래그
    pub flag: i32,
}

/// NPC 스폰 정보
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct NPCSpawn {
    /// 캐릭터 타입
    pub char_type: i32,
    /// 스폰 위치 (타일 좌표)
    pub pos: (u32, u32),
    /// NPC 이름
    pub name: String,
    /// 선택적 순찰 웨이포인트 목록 (비어 있으면 정지 NPC)
    #[serde(default)]
    pub patrol_waypoints: Vec<(u32, u32)>,
    /// 순찰 한 걸음 간격(초)
    #[serde(default)]
    pub patrol_interval: f32,
    /// 경비 안드로이드 여부
    #[serde(default)]
    pub is_android: bool,
}

/// 대규모 심리스 맵(256×256)에서 구역·건물 내부의 표시 이름 영역
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneRect {
    pub x0: u32,
    pub y0: u32,
    pub x1: u32,
    pub y1: u32,
    pub name: String,
    pub district: String,
}

/// 맵 데이터
#[derive(Debug, Clone, Default, Serialize, Deserialize, Resource)]
pub struct MapData {
    /// 맵 ID
    pub map_id: u32,
    /// 맵 표시 이름 (상단 상태 바 출력용)
    #[serde(default)]
    pub location_name: String,
    /// 플레이어 기본 스폰 좌표 (미지정 시 맵 중앙)
    #[serde(default)]
    pub spawn_pos: Option<(u32, u32)>,
    /// 맵 너비 (타일 수)
    pub width: u32,
    /// 맵 높이 (타일 수)
    pub height: u32,
    /// 타일 배열 [y][x] 순서
    pub tiles: Vec<Vec<TileId>>,
    /// 맵 이벤트 리스트
    pub events: Vec<MapEvent>,
    /// NPC 스폰 리스트
    pub npcs: Vec<NPCSpawn>,
    /// 특정 타일 좌표의 커스텀 포커스 표시 이름
    #[serde(skip)]
    pub tile_labels: std::collections::HashMap<(u32, u32), String>,
    /// 대규모 심리스 맵의 구역·건물별 이름 영역 (뒤에 추가된 세부 건물이 우선)
    #[serde(skip)]
    pub zones: Vec<ZoneRect>,
}

impl MapData {
    /// 새 맵 데이터 생성
    #[allow(dead_code)]
    pub fn new(map_id: u32, width: u32, height: u32) -> Self {
        let tiles = vec![vec![0; width as usize]; height as usize];
        Self {
            map_id,
            location_name: String::new(),
            spawn_pos: None,
            width,
            height,
            tiles,
            events: Vec::new(),
            npcs: Vec::new(),
            tile_labels: std::collections::HashMap::new(),
            zones: Vec::new(),
        }
    }

    /// 특정 좌표가 속한 가장 구체적인 위치 이름 조회 (없으면 맵 기본 `location_name`)
    pub fn location_name_at(&self, x: u32, y: u32) -> &str {
        for z in self.zones.iter().rev() {
            if x >= z.x0 && x <= z.x1 && y >= z.y0 && y <= z.y1 {
                return &z.name;
            }
        }
        &self.location_name
    }

    /// 특정 좌표가 속한 대구역 이름 조회
    pub fn district_at(&self, x: u32, y: u32) -> Option<&str> {
        for z in self.zones.iter().rev() {
            if x >= z.x0 && x <= z.x1 && y >= z.y0 && y <= z.y1 && !z.district.is_empty() {
                return Some(&z.district);
            }
        }
        None
    }

    /// 특정 좌표에 등록된 커스텀 포커스 라벨 조회
    pub fn label_for_tile(&self, x: u32, y: u32) -> Option<&str> {
        self.tile_labels.get(&(x, y)).map(|s| s.as_str())
    }

    /// 타일 ID 가져오기
    #[allow(dead_code)]
    pub fn get_tile(&self, x: u32, y: u32) -> Option<TileId> {
        if x < self.width && y < self.height {
            Some(self.tiles[y as usize][x as usize])
        } else {
            None
        }
    }

    /// 타일 ID 설정
    #[allow(dead_code)]
    pub fn set_tile(&mut self, x: u32, y: u32, tile_id: TileId) -> bool {
        if x < self.width && y < self.height {
            self.tiles[y as usize][x as usize] = tile_id;
            true
        } else {
            false
        }
    }

    /// 위치가 맵 범위 내인지 확인
    pub fn is_valid_position(&self, x: u32, y: u32) -> bool {
        x < self.width && y < self.height
    }

    /// Helper: 타일 변경 + 해당 위치의 스프라이트 엔티티 즉시 업데이트
    ///
    /// 단일 타일을 변경할 때 사용. MapData와 렌더링을 즉시 동기화합니다.
    ///
    /// # Example
    /// ```
    /// MapData::set_tile_and_update_sprite(world, door_x, door_y, new_tile_id);
    /// ```
    pub fn set_tile_and_update_sprite(
        world: &mut World,
        x: u32,
        y: u32,
        new_tile_id: TileId,
    ) -> bool {
        // 1. MapData 업데이트
        let success = {
            let mut map_data = world.get_resource_mut::<MapData>().unwrap();
            map_data.set_tile(x, y, new_tile_id)
        };

        if !success {
            return false;
        }

        // 2. 해당 위치의 타일 엔티티 스프라이트 즉시 업데이트
        Self::refresh_tile_sprite_at(world, x, y);

        true
    }

    /// Helper: 특정 위치의 타일 스프라이트만 갱신
    ///
    /// MapData는 이미 변경된 상태에서 렌더링만 업데이트할 때 사용.
    ///
    /// # Example
    /// ```
    /// // 여러 타일을 변경한 후
    /// map_data.set_tile(x1, y1, tile1);
    /// map_data.set_tile(x2, y2, tile2);
    /// // 렌더링 일괄 갱신
    /// MapData::refresh_tile_sprite_at(world, x1, y1);
    /// MapData::refresh_tile_sprite_at(world, x2, y2);
    /// ```
    pub fn refresh_tile_sprite_at(world: &mut World, x: u32, y: u32) {
        use crate::components::{MapEntity, Npc, TilePosition};
        use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
        use crate::resources::screen_color::ScreenColorMask;
        use crate::resources::tile_sheet::TileSheet;

        // 현재 타일 ID 가져오기
        let tile_id = {
            let map_data = world.get_resource::<MapData>().unwrap();
            match map_data.get_tile(x, y) {
                Some(id) => id,
                None => return, // 유효하지 않은 위치
            }
        };

        // 모든 필요한 데이터를 미리 계산 (borrow checker를 위해)
        let (new_sprite, _, should_cast_shadow) = {
            let tile_sheet = world.get_resource::<TileSheet>();
            let screen_color = world.get_resource::<ScreenColorMask>().unwrap().color;
            let images = world.get_resource::<Assets<Image>>().unwrap();

            let new_sprite = if let Some(ts) = tile_sheet.as_ref() {
                if let Some(img) = images.get(&ts.image) {
                    let img_size = img.size_f32();
                    if let Some(rect) = ts.get_tile_rect(tile_id, img_size) {
                        // 텍스처 아틀라스 사용
                        Sprite {
                            image: ts.image.clone(),
                            rect: Some(rect),
                            custom_size: Some(Vec2::new(TILE_WIDTH, TILE_HEIGHT)),
                            color: screen_color,
                            ..default()
                        }
                    } else {
                        // Fallback
                        Self::fallback_color_sprite(tile_id, screen_color)
                    }
                } else {
                    Self::fallback_color_sprite(tile_id, screen_color)
                }
            } else {
                Self::fallback_color_sprite(tile_id, screen_color)
            };

            // 초기 맵 렌더링과 같은 단일 투과성 규칙을 사용한다.
            let should_cast_shadow = crate::core::tiles::casts_shadow(tile_id);

            (new_sprite, screen_color, should_cast_shadow)
        };

        // 타일 종류에 맞는 Z-Index 동기화 (벽=0.2 > 그림자=0.1 > 오브젝트=0.05 > 바닥=0.0)
        let new_z = if tile_id < 18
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

        // 이제 world를 mutable하게 빌려서 쿼리 실행
        let mut query = world.query_filtered::<
            (Entity, &TilePosition, &mut Sprite, &mut Transform),
            (With<MapEntity>, Without<Npc>),
        >();

        // Find the tile entity
        let tile_entity = {
            let mut found_entity = None;
            for (entity, tile_pos, mut sprite, mut transform) in query.iter_mut(world) {
                if tile_pos.x == x && tile_pos.y == y {
                    // 미리 계산한 sprite 및 Z-index로 교체
                    *sprite = new_sprite.clone();
                    transform.translation.z = new_z;
                    found_entity = Some(entity);
                    break;
                }
            }
            found_entity
        };

        // Update ShadowCaster component
        if let Some(entity) = tile_entity {
            if should_cast_shadow {
                // Add ShadowCaster if not present
                // (EntityMut를 얻기 위해 world.entity_mut 재호출 방지 - 위에서 이미 얻었어야 함?
                // 아니, 여기서는 world를 가지고 있으므로 안전하게 처리 가능)

                let mut entity_mut = world.entity_mut(entity);
                if !entity_mut.contains::<crate::systems::shadow::ShadowCaster>() {
                    entity_mut.insert(crate::systems::shadow::ShadowCaster {
                        shadow_entity: None,
                    });
                }
            } else {
                // Remove ShadowCaster if present, AND despawn the shadow mesh entity
                // 1. 먼저 컴포넌트를 가져와서 shadow_entity ID 확인
                let shadow_entity_to_despawn = if let Some(caster) =
                    world.get::<crate::systems::shadow::ShadowCaster>(entity)
                {
                    caster.shadow_entity
                } else {
                    None
                };

                // 2. 그림자 엔티티 삭제
                if let Some(shadow_id) = shadow_entity_to_despawn {
                    world.despawn(shadow_id);
                }

                // 3. 컴포넌트 제거
                world
                    .entity_mut(entity)
                    .remove::<crate::systems::shadow::ShadowCaster>();
            }
        }
    }

    /// Helper: 여러 타일을 변경한 후 모든 스프라이트 일괄 갱신
    ///
    /// n개의 타일을 set_tile()로 변경한 후, 한 번에 렌더링을 갱신할 때 사용.
    /// 성능 최적화를 위해 변경된 타일들만 업데이트합니다.
    ///
    /// # Example
    /// ```
    /// // 여러 타일 변경
    /// map_data.set_tile(x1, y1, tile1);
    /// map_data.set_tile(x2, y2, tile2);
    /// map_data.set_tile(x3, y3, tile3);
    /// // 일괄 갱신
    /// MapData::refresh_tile_sprites(world, &[(x1, y1), (x2, y2), (x3, y3)]);
    /// ```
    #[allow(dead_code)]
    pub fn refresh_tile_sprites(world: &mut World, positions: &[(u32, u32)]) {
        for &(x, y) in positions {
            Self::refresh_tile_sprite_at(world, x, y);
        }
    }

    /// Fallback color sprite (private helper)
    fn fallback_color_sprite(tile_id: TileId, color_mask: Color) -> Sprite {
        // 간단한 색상 매핑 (타일 ID에 따라)
        let base_color = if tile_id < 18 {
            Color::srgb(0.3, 0.3, 0.3) // Floor
        } else if tile_id < 36 {
            Color::srgb(0.5, 0.5, 0.5) // Wall
        } else {
            Color::srgb(0.7, 0.7, 0.7) // Objects
        };

        // Bevy 0.18.0: Convert to srgba for component access
        let base_srgba = base_color.to_srgba();
        let mask_srgba = color_mask.to_srgba();

        let color = Color::srgb(
            base_srgba.red * mask_srgba.red,
            base_srgba.green * mask_srgba.green,
            base_srgba.blue * mask_srgba.blue,
        );

        use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
        Sprite {
            color,
            custom_size: Some(Vec2::new(TILE_WIDTH, TILE_HEIGHT)),
            ..default()
        }
    }
}
