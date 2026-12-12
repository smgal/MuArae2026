use bevy::prelude::*;
use std::collections::HashMap;

/// 아이템 정보 (이름, 분류, 설명 등)
#[derive(Clone, Debug)]
pub struct ItemInfo {
    pub name: String,
    pub category: String,
    pub description: String,
    pub is_readable_book: bool,
}

/// 아이템 레지스트리 (ID -> ItemInfo 매핑)
#[derive(Resource, Default)]
pub struct ItemRegistry {
    pub items: HashMap<u32, ItemInfo>,
}

impl ItemRegistry {
    #[allow(dead_code)]
    pub fn register(&mut self, id: u32, name: &str, description: &str) {
        self.register_full(id, name, "일반", description, false);
    }

    pub fn register_full(
        &mut self,
        id: u32,
        name: &str,
        category: &str,
        description: &str,
        is_readable_book: bool,
    ) {
        self.items.insert(
            id,
            ItemInfo {
                name: name.to_string(),
                category: category.to_string(),
                description: description.to_string(),
                is_readable_book,
            },
        );
    }

    pub fn get_info(&self, id: u32) -> Option<&ItemInfo> {
        self.items.get(&id)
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

    pub fn is_book(&self, id: u32) -> bool {
        self.items
            .get(&id)
            .map(|info| info.is_readable_book)
            .unwrap_or(false)
    }
}

/// 기본 아이템 데이터 로드 시스템
pub fn load_item_registry_system(mut item_registry: ResMut<ItemRegistry>) {
    item_registry.register_full(
        1,
        "의문의 열쇠",
        "열쇠",
        "누군가 떨어뜨린 낡은 열쇠. 어딘가의 문을 열 수 있을 것 같다.",
        false,
    );
    item_registry.register_full(
        2,
        "내 방 열쇠",
        "열쇠",
        "4층 원룸 내 방의 잠긴 문을 열 수 있는 열쇠다.",
        false,
    );
    item_registry.register_full(
        3,
        "오르츠의 일기",
        "책 (3페이지)",
        "자신의 기억이 사라지기 전에 기록해 둔 낡은 일기장. 손에 들고 [A]로 읽을 수 있다.",
        true,
    );
    item_registry.register_full(
        4,
        "TV 리모컨",
        "장비",
        "텔레비전 근처에서 [A]를 누르면 전원을 조작할 수 있다.",
        false,
    );
    item_registry.register_full(
        101,
        "알 수 없는 조각",
        "단서",
        "신비한 단색 빛을 내는 작은 조각이다.",
        false,
    );
}
