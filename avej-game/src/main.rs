use bevy::prelude::*;
use bevy::window::WindowResizeConstraints;

mod components;
mod core;
pub mod maps;
mod resources;
mod systems;
mod ui;
mod utils;

use core::GamePlugin;

fn resolve_asset_path() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if std::env::var_os("CARGO_MANIFEST_DIR").is_none() {
            if let Ok(cwd) = std::env::current_dir() {
                let candidate = cwd.join("assets");
                if candidate.is_dir() {
                    return candidate.to_string_lossy().into_owned();
                }
                let sub = cwd.join("avej-game").join("assets");
                if sub.is_dir() {
                    return sub.to_string_lossy().into_owned();
                }
            }
        }
    }
    "assets".to_string()
}

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: core::WINDOW_TITLE.into(),
                        resolution: (core::WINDOW_WIDTH, core::WINDOW_HEIGHT).into(),
                        resize_constraints: WindowResizeConstraints {
                            min_width: core::WINDOW_MIN_WIDTH,
                            min_height: core::WINDOW_MIN_HEIGHT,
                            ..default()
                        },
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest())
                .set(AssetPlugin {
                    file_path: resolve_asset_path(),
                    meta_check: bevy::asset::AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .add_plugins(GamePlugin)
        .run();
}
