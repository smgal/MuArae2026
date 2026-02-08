//! 핵심 게임 플러그인 및 상태

use bevy::prelude::*;

pub mod config;
pub mod constants;
pub mod game_state;
pub mod theme;
pub mod tiles;

pub use config::*;

use crate::resources::time_events::TimeEvents;
use crate::resources::{ActiveEvents, EventFlags, ScreenColorMask};
use crate::systems::{
    camera::camera_follow_player_system, map_renderer::setup_map_system,
    map_renderer::update_map_tiles_system, npc_sprite::update_npc_sprite_system,
    player_movement::player_input_system, player_sprite::update_player_sprite_system,
    tile_sheet_loader::load_tile_sheet,
};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ScreenColorMask::default())
            .insert_resource(EventFlags::default())
            .insert_resource(ActiveEvents::default())
            .insert_resource(TimeEvents::default())
            .insert_resource(crate::resources::ItemRegistry::default())
            .insert_resource(Time::<Fixed>::from_hz(config::TARGET_FPS as f64))
            .insert_resource(crate::resources::MapTransition::default())
            .insert_resource(crate::components::FocusCache::default())
            .insert_resource(crate::maps::CurrentMapScript::default())
            .add_systems(
                Startup,
                (
                    load_tile_sheet,
                    crate::resources::item_registry::load_item_registry_system,
                    crate::ui::setup_ui_layout_system,
                    crate::maps::setup_initial_map_exclusive,
                    setup_map_system,
                )
                    .chain(),
            )
            .add_systems(FixedUpdate, player_input_system)
            .add_systems(
                Update,
                (
                    camera_follow_player_system,
                    update_player_sprite_system,
                    update_npc_sprite_system,
                ),
            )
            .add_systems(
                Update,
                (
                    crate::systems::inventory::inventory_system,
                    crate::ui::inventory::inventory_ui_system,
                    crate::systems::save_load_system::restore_loaded_data_system,
                    crate::systems::save_load_system::save_game_system,
                    crate::systems::save_load_system::load_game_system,
                    crate::systems::npc_sprite::update_npc_sprite_system,
                    crate::systems::shadow::shadow_casting_system,
                    crate::systems::visibility::visibility_system,
                    crate::systems::tile_animation::tile_animation_system,
                    crate::systems::focus_system::focus_detection_system,
                    crate::systems::focus_highlight::focus_highlight_system,
                    update_map_tiles_system, // Update tile sprites when MapData changes
                ),
            )
            .add_systems(PostUpdate, crate::ui::update_camera_viewport)
            .add_systems(
                Update,
                (
                    crate::systems::collision::player_collision_system,
                    crate::systems::player_sprite::update_player_sprite_system,
                ),
            )
            .add_systems(
                Update,
                (
                    crate::ui::console::console_update_system,
                    crate::ui::console::test_log_system,
                    crate::ui::console::console_scroll_system,
                    crate::ui::console::console_auto_scroll_system,
                    crate::ui::console::action_log_update_system, // ActionLog 시스템 추가
                    crate::ui::console::action_log_scroll_system,
                    crate::ui::console::action_log_auto_scroll_system,
                ),
            )
            .add_systems(
                Update,
                (
                    crate::ui::status::status_update_system,
                    crate::ui::input::input_ui_system,
                    crate::systems::input_system::handle_esc_exit,
                ),
            )
            // Handle triggers in PreUpdate to ensure map data updates happen BEFORE rendering/shadow systems
            .add_systems(PreUpdate, crate::maps::handle_map_triggers_exclusive);

        app.insert_resource(crate::systems::inventory::InventoryActionQueue::default())
            .insert_resource(crate::ui::input::UiActionQueue::default()) // UI 액션 큐 추가
            .insert_resource(crate::ui::console::ConsoleLog::new())
            .insert_resource(crate::ui::console::ActionLog::default()); // ActionLog 추가
    }
}
