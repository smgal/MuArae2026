// use crate::components::InputDirection; // Unused
use bevy::prelude::*;

/// 입력 버튼 액션 타입
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonAction {
    Look,
    Talk,
    Search,
    Action,
    Inventory,
    System,
}

/// UI 버튼 클릭으로 발생한 액션 큐
#[derive(Resource, Default)]
pub struct UiActionQueue {
    pub actions: Vec<ButtonAction>,
}

/// 입력 UI 버튼 컴포넌트
#[derive(Component)]
pub struct InputButton {
    pub action: ButtonAction,
}

/// 입력 UI 시스템 (버튼 클릭 처리)
pub fn input_ui_system(
    mut interaction_query: Query<
        (&Interaction, &InputButton, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
    mut action_queue: ResMut<UiActionQueue>,
) {
    for (interaction, button, mut bg_color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *bg_color = BackgroundColor(Color::srgb(0.3, 0.3, 0.3));
                // 큐에 액션 추가
                action_queue.actions.push(button.action);
            }
            Interaction::Hovered => {
                *bg_color = BackgroundColor(Color::srgb(0.25, 0.25, 0.25));
            }
            Interaction::None => {
                *bg_color = BackgroundColor(Color::srgb(0.15, 0.15, 0.15));
            }
        }
    }
}
