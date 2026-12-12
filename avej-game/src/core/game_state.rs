use bevy::prelude::*;

/// 게임 및 메인 UI 상태 머신 (docs/ui-spec-main-screen.md)
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    /// 기본 탐험 및 상호작용 상태
    #[default]
    Exploring,
    /// NPC 키워드 대화 모드 (우측 컨텍스트 독 = 대화 입력)
    Dialogue,
    /// 책/메모 열람 모드 (우측 컨텍스트 독 = 책·메모)
    BookReader,
    /// [I] 가방(인벤토리 & 능력치) 모달 열림
    InventoryModal,
    /// [F1] 도움말 모달 열림
    HelpModal,
}
