use bevy::prelude::*;

mod core;
mod systems;
mod components;
mod resources;
mod utils;
mod ui;
pub mod maps;

use core::GamePlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {

            primary_window: Some(Window {
                title: core::WINDOW_TITLE.into(),
                resolution: (core::WINDOW_WIDTH, core::WINDOW_HEIGHT).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(GamePlugin)
        .run();
}
