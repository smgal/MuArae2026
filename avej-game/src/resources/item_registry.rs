use bevy::prelude::*;
use std::collections::HashMap;

/// 아이템 정보 (이름, 설명 등)
#[derive(Clone, Debug)]
pub struct ItemInfo {
    pub name: String,
    pub description: String,
}

/// 아이템 레지스트리 (ID -> ItemInfo 매핑)
#[derive(Resource, Default)]
pub struct ItemRegistry {
    pub items: HashMap<u32, ItemInfo>,
}

impl ItemRegistry {
    pub fn register(&mut self, id: u32, name: &str, description: &str) {
        self.items.insert(
            id,
            ItemInfo {
                name: name.to_string(),
                description: description.to_string(),
            },
        );
    }

    pub fn get_name(&self, id: u32) -> String {
        self.items
            .get(&id)
            .map(|info| info.name.clone())
            .unwrap_or_else(|| format!("아이템 {}", id))
    }

    pub fn get_description(&self, id: u32) -> String {
        self.items
            .get(&id)
            .map(|info| info.description.clone())
            .unwrap_or_else(|| "설명이 없습니다.".to_string())
    }
}

/// 기본 아이템 데이터 로드 시스템
pub fn load_item_registry_system(mut item_registry: ResMut<ItemRegistry>) {
    // 테스트용 데이터
    item_registry.register(1, "낡은 열쇠", "오래된 문을 열 수 있을 것 같다.");
    item_registry.register(2, "치유 물약", "체력을 회복시켜준다.");
    item_registry.register(3, "지도", "주변 지형이 그려져 있다.");
    item_registry.register(101, "알 수 없는 조각", "신비한 빛을 내는 조각이다.");
}
