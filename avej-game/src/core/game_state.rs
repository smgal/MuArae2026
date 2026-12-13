use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// 게임 및 메인 UI 상태 머신 (docs/ui-spec-main-screen.md + 2400 A.D. 타이틀 스크린)
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    /// 시작 타이틀 화면 (2400 A.D. 풍 단색 CRT 타이틀 & 메인 메뉴)
    #[default]
    TitleScreen,
    /// 기본 탐험 및 상호작용 상태
    Exploring,
    /// NPC 키워드 대화 모드 (우측 컨텍스트 독 = 키워드 대화)
    Dialogue,
    /// 책/메모 열람 모드 (우측 컨텍스트 독 = 책·메모)
    BookReader,
    /// [I] 가방(인벤토리 & 능력치) 모달 열림
    InventoryModal,
    /// [F1] 도움말 모달 열림
    HelpModal,
}

/// 현재 실행 중인 캠페인/모드
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ActiveCampaign {
    /// 본편: 2400 A.D. 풍 거대 도시 '백야항'
    #[default]
    MainCity,
    /// 단편 추리 데모: 「잔압 04: 숨의 감속」
    DemoResidualPressure,
}

/// 타이틀 메뉴 또는 인게임에서 요청하는 캠페인 전환 명령
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum LaunchRequest {
    StartNewCity,
    ContinueSaved,
    StartDemo,
    ReturnToTitle,
    QuickSave,
}

/// PreUpdate에서 Exclusive 시스템이 소비할 전환 요청 큐
#[derive(Resource, Default)]
pub struct PendingLaunch {
    pub request: Option<LaunchRequest>,
}
