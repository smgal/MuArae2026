use bevy::prelude::*;
use std::process;

#[allow(dead_code)]
pub fn handle_esc_exit(keyboard_input: Res<ButtonInput<KeyCode>>) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        info!("ESC Key pressed. Exiting game.");
        process::exit(0);
    }
}
