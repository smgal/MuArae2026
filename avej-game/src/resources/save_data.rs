use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use crate::components::{Inventory, Item, Player, Direction, TilePosition, MapEntity};

/// 저장 데이터 버전 (호환성 체크용)
pub const CURRENT_SAVE_VERSION: u32 = 1;

/// 전체 게임 저장 데이터
#[derive(Resource, Debug, Serialize, Deserialize, Clone)]
#[serde(default)] // 필드가 누락되면 Default trait 사용 (하위 호환성)
pub struct SaveData {
    /// 저장 데이터 버전
    pub version: u32,
    /// 현재 맵 ID
    pub map_id: u32,
    /// 플레이어 데이터
    pub player: PlayerSaveData,
    /// 인벤토리 데이터
    pub inventory: InventorySaveData,
    /// 이벤트 플래그 데이터
    pub event_flags: EventFlagsSaveData,
    /// 맵 변경 사항 (향후 확장)
    pub map_changes: MapChangesSaveData,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: CURRENT_SAVE_VERSION,
            map_id: 1, // 기본 맵
            player: PlayerSaveData::default(),
            inventory: InventorySaveData::default(),
            event_flags: EventFlagsSaveData::default(),
            map_changes: MapChangesSaveData::default(),
        }
    }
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

impl Into<Item> for ItemSaveData {
    fn into(self) -> Item {
        Item {
            item_id: self.item_id,
            aux1: self.aux1,
            aux2: self.aux2,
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
