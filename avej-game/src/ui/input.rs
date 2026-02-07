use bevy::prelude::*;
use crate::components::InputDirection;

/// 입력 버튼 액션 타입
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonAction {
    Look,
    Talk,
    Search,
    Inventory,
    System,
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
    mut console_log: ResMut<crate::ui::ConsoleLog>,
    mut time_events: ResMut<crate::resources::time_events::TimeEvents>, // Just to show interaction
) {
    for (interaction, button, mut bg_color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *bg_color = BackgroundColor(Color::srgb(0.3, 0.3, 0.3));
                console_log.add_message(format!("Button Pressed: {:?}", button.action));
                
                // Trigger action logic here
                // For now, just log.
                // Look/Search/Talk logic is currently bound to keys in other systems.
                // We could dispatch events here to share logic.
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
