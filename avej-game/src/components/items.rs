#![allow(dead_code)]
use bevy::prelude::*;

/// 맵에 종속된 엔티티 (전환 시 삭제됨)
#[derive(Component)]
pub struct MapEntity;

/// 아이템 정보 구조체
/// 게임 내 아이템의 기본 데이터 (ID 및 보조 속성)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub item_id: u32,
    pub aux1: u32, // 수량 또는 상태값 1
    pub aux2: u32, // 수량 또는 상태값 2
}

impl Item {
    pub fn new(item_id: u32, aux1: u32, aux2: u32) -> Self {
        Self {
            item_id,
            aux1,
            aux2,
        }
    }
}

/// 인벤토리 컴포넌트
/// 플레이어나 NPC 등이 소유한 아이템 목록
#[derive(Component, Debug, Default)]
pub struct Inventory {
    pub items: Vec<Item>,
}

impl Inventory {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// 아이템 추가
    pub fn add_item(&mut self, item: Item) {
        self.items.push(item);
    }

    /// 아이템 제거 (인덱스 기준)
    pub fn remove_item(&mut self, index: usize) -> Option<Item> {
        if index < self.items.len() {
            Some(self.items.remove(index))
        } else {
            None
        }
    }

    /// 특정 ID의 아이템이 있는지 확인 matching only ID
    pub fn has_item(&self, item_id: u32) -> bool {
        self.items.iter().any(|item| item.item_id == item_id)
    }

    /// 특정 ID의 아이템을 찾아 제거 (첫 번째 발견된 것만)
    pub fn remove_item_by_id(&mut self, item_id: u32) -> Option<Item> {
        if let Some(index) = self.items.iter().position(|item| item.item_id == item_id) {
            Some(self.items.remove(index))
        } else {
            None
        }
    }
}
