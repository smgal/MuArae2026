use bevy::prelude::*;
use std::collections::HashMap;

/// SF 추리 데모 아이템 ID 상수
pub mod demo_items {
    pub const CASE_DOSSIER: u32 = 10;
    pub const BAROMETER: u32 = 11;
    pub const PRISM_MIRROR: u32 = 12;
    pub const TUNING_ROD: u32 = 13;
    pub const VERRN_JOURNAL: u32 = 14;
    pub const FILLING_LEDGER: u32 = 15;
    pub const ARCHIVE_KEYCARD: u32 = 16;
    pub const AUTH_MEMO_04K: u32 = 17;
    pub const VALVE_WRENCH: u32 = 18;
    pub const GOLDLEAF_FRAGMENT: u32 = 19;
    pub const SNAPSHOT_CORE: u32 = 20;
    // 확장판(숙소동 · 심층 수사) 신규 아이템
    pub const VERRN_ROOM_KEY: u32 = 21;
    pub const VERRN_SEALED_LETTER: u32 = 22;
    pub const ELLEN_DIARY: u32 = 23;
    pub const BRASS_FLANGE_SCRAP: u32 = 24;
}

/// 아이템 정보 (이름, 분류, 설명, 책/도구 여부)
#[derive(Clone, Debug)]
pub struct ItemInfo {
    pub name: String,
    pub category: String,
    pub description: String,
    pub is_readable_book: bool,
    pub is_tool: bool,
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
        self.register_ext(id, name, category, description, is_readable_book, false);
    }

    pub fn register_ext(
        &mut self,
        id: u32,
        name: &str,
        category: &str,
        description: &str,
        is_readable_book: bool,
        is_tool: bool,
    ) {
        self.items.insert(
            id,
            ItemInfo {
                name: name.to_string(),
                category: category.to_string(),
                description: description.to_string(),
                is_readable_book,
                is_tool,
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

    pub fn is_tool(&self, id: u32) -> bool {
        self.items
            .get(&id)
            .map(|info| info.is_tool)
            .unwrap_or(false)
    }
}

/// 기본 아이템 + SF 추리 데모 아이템 로드 시스템
pub fn load_item_registry_system(mut item_registry: ResMut<ItemRegistry>) {
    populate_default_items(&mut item_registry);
}

/// 아이템 레지스트리에 기본 + 데모 아이템 전체 등록
pub fn populate_default_items(item_registry: &mut ItemRegistry) {
    // 레거시 호환 아이템 (1..4, 101)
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

    // === SF 추리 데모 『잔압 04: 숨의 감속』 아이템 (10..20) ===
    use demo_items::*;
    item_registry.register_ext(
        CASE_DOSSIER,
        "사건 기록 수첩",
        "수첩 (실시간 갱신)",
        "감찰관 카일의 추리 수첩. 손에 들고 [A]를 누르면 밝혀낸 진실과 용의자 메모를 열람할 수 있다.",
        true,
        false,
    );
    item_registry.register_ext(
        BAROMETER,
        "청동 기압계",
        "조사 장비",
        "압력 차(차압)와 미세 기류를 계측한다. 오브젝트·NPC 앞에서 [A]로 측정하거나 빈 공간에서 [A]로 기류 방향을 탐지한다.",
        false,
        true,
    );
    item_registry.register_ext(
        PRISM_MIRROR,
        "프리즘 거울",
        "조사 장비",
        "금박 각인·어두운 틈·자가 해부 반사경을 관찰하는 광학 프리즘. 대상 앞이나 빈 공간에서 [A]로 반사 점검한다.",
        false,
        true,
    );
    item_registry.register_ext(
        TUNING_ROD,
        "진동 청진봉",
        "조사 장비",
        "벽·잠긴 문·배관에 대고 [A]를 누르면 그림자 너머에서 들리는 진동과 기계음을 청취할 수 있다.",
        false,
        true,
    );
    item_registry.register_ext(
        VERRN_JOURNAL,
        "베른의 해부 일지",
        "기록물 (4페이지)",
        "베른 박사가 남긴 금박 두뇌 해부 일지. 손에 들고 [A]로 열람하거나 대화 중 증거로 제시할 수 있다.",
        true,
        false,
    );
    item_registry.register_ext(
        FILLING_LEDGER,
        "충전소 압력 장부",
        "증거 문서 (3페이지)",
        "제4구역 아르곤 폐 통 충전 시각과 일련번호가 적힌 공식 장부. 알리바이 대조의 핵심 증거다.",
        true,
        false,
    );
    item_registry.register_ext(
        ARCHIVE_KEYCARD,
        "보관실 키카드",
        "열쇠 / 증거",
        "서기관 엘렌이 몰래 보관하던 기록 보관실 보안 캐비닛 키카드. 잠긴 캐비닛 앞에서 [A]로 사용한다.",
        false,
        true,
    );
    item_registry.register_ext(
        AUTH_MEMO_04K,
        "04-K 승인서",
        "증거 문서 (2페이지)",
        "엘렌의 서명이 찍힌 기밀 승인서. '개체 04-K의 03:39 포크 기동'이라는 낯선 문구가 적혀 있다.",
        true,
        false,
    );
    item_registry.register_ext(
        VALVE_WRENCH,
        "밸브 렌치",
        "공구 / 열쇠",
        "마라에게 넘겨받은 고압 배관용 육각 렌치. 지하 저압 코어로 내려가는 봉인 해치와 밸브를 열 수 있다.",
        false,
        true,
    );
    item_registry.register_ext(
        GOLDLEAF_FRAGMENT,
        "금박 기억 편린",
        "기록물 (3페이지)",
        "지하 공명기에서 추출한 고밀도 금박 기억 로그. 단색 아카이브와 평형 프로토콜의 전말이 담겨 있다.",
        true,
        false,
    );
    item_registry.register_ext(
        SNAPSHOT_CORE,
        "금박 스냅샷 코어",
        "핵심 장치",
        "베른이 0호기 솔에게 맡겨 둔 의식 압축 코어. 지하 공명 단말에서 구역 전체의 의식을 이주시키는 데 쓰인다.",
        false,
        true,
    );
    item_registry.register_ext(
        VERRN_ROOM_KEY,
        "베른의 숙소 열쇠",
        "열쇠",
        "해부용 반사경 받침대 속에 숨겨져 있던 작은 황동 열쇠. 남쪽 거주 숙소동의 베른 개인실을 열 수 있다.",
        false,
        true,
    );
    item_registry.register_ext(
        VERRN_SEALED_LETTER,
        "베른의 봉인 편지",
        "개인 기록 (3페이지)",
        "베른의 개인실 서랍에서 발견한 봉인 편지. '03:40에 눈을 뜰 너에게'라고 적혀 있다.",
        true,
        false,
    );
    item_registry.register_ext(
        ELLEN_DIARY,
        "엘렌의 메모 수첩",
        "증거 문서 (2페이지)",
        "엘렌의 개인실에서 발견한 작은 수첩. 한밤중 도란의 기묘한 행동과 03:35의 진실이 적혀 있다.",
        true,
        false,
    );
    item_registry.register_ext(
        BRASS_FLANGE_SCRAP,
        "황동 플랜지 조각",
        "물리 증거",
        "마라의 개인실 작업대에서 발견한 역압 밸브 절삭 시제품. 베른의 #07 폐 통 규격과 일치한다.",
        false,
        false,
    );
}
