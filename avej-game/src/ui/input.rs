use crate::resources::ScreenColorMask;
use crate::ui::context_dock::ContextTab;
use bevy::prelude::*;

/// 단일 디스패치 UI 액션 타입 (키보드 + 마우스 공통)
#[derive(Component, Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ButtonAction {
    // 포커스 모드 및 주 실행
    Look,
    Search,
    Talk,
    Action,
    CycleFocusPrev,
    CycleFocusNext,
    ClearFocus,

    // 손에 든 물건
    CycleEquippedNext,
    SelectEquipped(Option<usize>),

    // 우측 스마트 컨텍스트 독
    SwitchContextTab(ContextTab),
    DialogueKeyword(String),
    DialoguePresentEquipped,
    DialogueClose,
    BookPrevPage,
    BookNextPage,
    BookClose,
    RestartDemo,

    // 전역 유틸리티 & 모달
    ToggleInventory,
    CycleTheme,
    ToggleHelp,
    QuickSave,
    QuickLoad,
    ToggleMap,
    MapToggleMode,
    MapClose,
    ReturnToTitle,
    InventorySelect(usize),
    InventoryEquipSelected,
    CloseModal,
}

/// UI 버튼 클릭으로 발생한 액션 큐
#[derive(Resource, Default)]
pub struct UiActionQueue {
    pub actions: Vec<ButtonAction>,
}

/// 클릭 가능한 UI 버튼 컴포넌트
#[derive(Component)]
pub struct InputButton {
    pub action: ButtonAction,
    /// 역상(강조) 주 버튼 여부 (호버/기본 배경 계산용)
    pub is_primary: bool,
    /// 선택(장착) 강조 상태 여부 (호버 해제 시 선택 배경 유지용)
    pub is_selected: bool,
}

impl InputButton {
    pub fn standard(action: ButtonAction) -> Self {
        Self {
            action,
            is_primary: false,
            is_selected: false,
        }
    }

    pub fn selected(action: ButtonAction) -> Self {
        Self {
            action,
            is_primary: false,
            is_selected: true,
        }
    }

    pub fn primary(action: ButtonAction) -> Self {
        Self {
            action,
            is_primary: true,
            is_selected: false,
        }
    }
}

/// 입력 UI 시스템 (버튼 클릭 감지 및 테마 기반 호버 피드백)
#[allow(clippy::type_complexity)]
pub fn input_ui_system(
    mut interaction_query: Query<
        (&Interaction, &InputButton, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
    mut action_queue: ResMut<UiActionQueue>,
    screen_color: Res<ScreenColorMask>,
    mobile: Res<crate::ui::mobile::MobileLayout>,
    touches: Res<Touches>,
) {
    let pal = &screen_color.palette;
    for (interaction, button, mut bg_color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *bg_color = BackgroundColor(if button.is_primary {
                    pal.border_bright
                } else {
                    pal.panel_bg_alt
                });
                // Mobile touch gestures are individually routed by touch ID so a
                // movement finger cannot steal a second finger's action.
                if !mobile.active || (touches.iter().next().is_none()
                    && !touches.any_just_pressed()
                    && !touches.any_just_released()
                    && !touches.any_just_canceled())
                {
                    action_queue.actions.push(button.action.clone());
                }
            }
            Interaction::Hovered => {
                *bg_color = BackgroundColor(if button.is_primary {
                    pal.border_bright
                } else {
                    pal.panel_bg_alt
                });
            }
            Interaction::None => {
                *bg_color = BackgroundColor(if button.is_primary {
                    pal.primary
                } else if button.is_selected {
                    pal.primary.with_alpha(0.18)
                } else {
                    pal.void_bg
                });
            }
        }
    }
}
