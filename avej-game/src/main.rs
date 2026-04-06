use bevy::prelude::*;

mod components;
mod core;
pub mod maps;
mod resources;
mod systems;
mod ui;
mod utils;

use core::GamePlugin;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: core::WINDOW_TITLE.into(),
                        resolution: (core::WINDOW_WIDTH, core::WINDOW_HEIGHT).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest())
                .set(AssetPlugin {
                    meta_check: bevy::asset::AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .add_plugins(GamePlugin)
        .run();
}
