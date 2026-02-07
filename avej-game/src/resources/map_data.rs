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
}

/// 맵 데이터
#[derive(Debug, Clone, Default, Serialize, Deserialize, Resource)]
pub struct MapData {
    /// 맵 ID
    pub map_id: u32,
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
}

impl MapData {
    /// 새 맵 데이터 생성
    #[allow(dead_code)]
    pub fn new(map_id: u32, width: u32, height: u32) -> Self {
        let tiles = vec![vec![0; width as usize]; height as usize];
        Self {
            map_id,
            width,
            height,
            tiles,
            events: Vec::new(),
            npcs: Vec::new(),
        }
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
}
