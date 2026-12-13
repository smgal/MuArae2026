use crate::components::{Direction, Item};
use crate::core::game_state::ActiveCampaign;
use crate::resources::CityState;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// 저장 데이터 버전 (호환성 체크용)
pub const CURRENT_SAVE_VERSION: u32 = 2;

/// 전체 게임 저장 데이터
#[derive(Resource, Debug, Serialize, Deserialize, Clone)]
#[serde(default)] // 필드가 누락되면 Default trait 사용 (하위 호환성)
pub struct SaveData {
    /// 저장 데이터 버전
    pub version: u32,
    /// 저장된 캠페인 (본편 도시 / 추리 데모)
    pub campaign: ActiveCampaign,
    /// 현재 맵 ID
    pub map_id: u32,
    /// 저장 당시 위치명 (타이틀 '이어 하기' 미리보기용)
    pub location_name: String,
    /// 플레이어 데이터
    pub player: PlayerSaveData,
    /// 인벤토리 데이터
    pub inventory: InventorySaveData,
    /// 현재 손에 든 물건 인덱스
    pub equipped_index: Option<usize>,
    /// 이벤트 플래그 데이터
    pub event_flags: EventFlagsSaveData,
    /// 발견한 대화 키워드 목록
    pub discovered_keywords: Vec<String>,
    /// 본편 도시 상태 (크레딧, 시각, 백탑 접근 층 등)
    pub city_state: CityState,
    /// 맵 변경 사항 (향후 확장)
    pub map_changes: MapChangesSaveData,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: CURRENT_SAVE_VERSION,
            campaign: ActiveCampaign::MainCity,
            map_id: 100,
            location_name: "백야항 대도로".to_string(),
            player: PlayerSaveData::default(),
            inventory: InventorySaveData::default(),
            equipped_index: None,
            event_flags: EventFlagsSaveData::default(),
            discovered_keywords: Vec::new(),
            city_state: CityState::default(),
            map_changes: MapChangesSaveData::default(),
        }
    }
}

/// 타이틀 화면 '이어 하기' 표시용 요약 정보
#[derive(Debug, Clone)]
pub struct SavePreview {
    pub campaign: ActiveCampaign,
    pub location_name: String,
    pub clock_text: String,
    pub credits: u32,
}

impl SaveData {
    pub fn to_preview(&self) -> SavePreview {
        let clock_text = match self.campaign {
            ActiveCampaign::MainCity => self.city_state.formatted_clock(),
            ActiveCampaign::DemoResidualPressure => "데모".to_string(),
        };
        SavePreview {
            campaign: self.campaign,
            location_name: if self.location_name.is_empty() {
                format!("맵 #{}", self.map_id)
            } else {
                self.location_name.clone()
            },
            clock_text,
            credits: self.city_state.credits,
        }
    }
}

/// 세션 내 메모리 세이브 캐시 (WASM 및 빠른 타이틀 미리보기용)
#[derive(Resource, Default, Clone)]
pub struct SessionSaveCache {
    pub latest: Option<SaveData>,
}

/// 플레이어 저장 데이터
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct PlayerSaveData {
    pub name: String,
    pub level: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub mp: i32,
    pub max_mp: i32,
    pub xp: i32,
    pub gold: i32,
    pub tile_x: u32,
    pub tile_y: u32,
    pub direction: usize, // 0:Down, 1:Up, 2:Left, 3:Right
}

impl PlayerSaveData {
    pub fn direction_from_enum(dir: Direction) -> usize {
        match dir {
            Direction::Down => 0,
            Direction::Up => 1,
            Direction::Left => 2,
            Direction::Right => 3,
        }
    }

    pub fn direction_to_enum(&self) -> Direction {
        match self.direction {
            0 => Direction::Down,
            1 => Direction::Up,
            2 => Direction::Left,
            3 => Direction::Right,
            _ => Direction::Down,
        }
    }
}

/// 인벤토리 저장 데이터
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct InventorySaveData {
    pub items: Vec<ItemSaveData>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct ItemSaveData {
    pub item_id: u32,
    pub aux1: u32,
    pub aux2: u32,
}

impl From<&Item> for ItemSaveData {
    fn from(item: &Item) -> Self {
        Self {
            item_id: item.item_id,
            aux1: item.aux1,
            aux2: item.aux2,
        }
    }
}

impl From<ItemSaveData> for Item {
    fn from(val: ItemSaveData) -> Self {
        Item {
            item_id: val.item_id,
            aux1: val.aux1,
            aux2: val.aux2,
        }
    }
}

/// 이벤트 플래그 저장 데이터
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct EventFlagsSaveData {
    pub flags: std::collections::HashMap<i32, bool>,
}

/// 맵 변경 사항 저장 데이터 (예: 열린 문, 제거된 오브젝트 등)
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct MapChangesSaveData {
    // 맵 ID -> 타일 변경 사항 목록 (위치 index -> 타일 ID)
    pub changed_tiles: std::collections::HashMap<u32, std::collections::HashMap<usize, u32>>,
}
