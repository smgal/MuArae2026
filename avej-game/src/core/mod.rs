//! 핵심 게임 플러그인 및 상태

use bevy::prelude::*;

pub mod constants;
pub mod config;
pub mod game_state;


pub use config::*;


use crate::resources::{EventFlags, ActiveEvents, ScreenColorMask};
use crate::resources::time_events::TimeEvents;
use crate::systems::{
    camera::camera_follow_player_system,
    event_manager::{process_on_event_system, process_open_event_system, check_time_event_system},
    map_renderer::setup_map_system,
    npc_sprite::update_npc_sprite_system,
    player_movement::player_input_system,
    player_sprite::update_player_sprite_system,
    tile_sheet_loader::load_tile_sheet,
};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            .insert_resource(ScreenColorMask::default())
            .insert_resource(EventFlags::default())
            .insert_resource(ActiveEvents::default())
            .insert_resource(TimeEvents::default())
            .insert_resource(crate::resources::ItemRegistry::default())
            .insert_resource(crate::resources::MapTransition::default())
            .insert_resource(crate::components::FocusCache::default())
            .insert_resource(crate::maps::CurrentMapScript::default())
            // Event registration disabled due to Bevy version compatibility
            // .add_event::<crate::maps::MapExecutionEvent>()
            // .add_event::<crate::maps::MapTalkEvent>()
            .add_systems(Startup, (
                load_tile_sheet, 
                crate::resources::item_registry::load_item_registry_system,
                crate::ui::setup_ui_layout_system,
                crate::maps::setup_initial_map_exclusive,
                setup_map_system,
            ).chain())
            .add_systems(FixedUpdate, player_input_system)
            .add_systems(
                Update,
                (

                    camera_follow_player_system,
                    update_player_sprite_system,
                    update_npc_sprite_system,
                    process_on_event_system,
                    process_open_event_system,
                    check_time_event_system,
                ),
            )
            .add_systems(
                Update,
                (
                    crate::systems::inventory::inventory_system,
                    crate::ui::inventory::inventory_ui_system,
                    crate::ui::update_camera_viewport,
                    // crate::systems::map_transition::map_transition_system, // TODO: Update to use map scripts
                    crate::systems::save_load_system::restore_loaded_data_system,
                    crate::systems::save_load_system::save_game_system,
                    crate::systems::save_load_system::load_game_system,
                    crate::systems::npc_sprite::update_npc_sprite_system,
                    crate::systems::shadow::shadow_casting_system,
                    crate::systems::visibility::visibility_system,
                    crate::systems::tile_animation::tile_animation_system,
                    crate::systems::focus_system::focus_detection_system,
                    crate::systems::focus_highlight::focus_highlight_system,
                )
            )
            .add_systems(
                Update,
                (
                    crate::systems::event_manager::process_on_event_system,
                    crate::systems::event_manager::process_open_event_system,
                    crate::systems::event_manager::process_read_event_system,
                    crate::systems::event_manager::process_search_event_system,
                    crate::systems::event_manager::check_time_event_system,
                    // crate::systems::movement::movement_system, // Missing or unused

                    crate::systems::collision::player_collision_system,
                    crate::systems::player_sprite::update_player_sprite_system,
                )
            )
            .add_systems(
                Update,
                (
                    // crate::systems::debug::debug_system, // Missing
                    crate::systems::action_system::action_key_system,
                    crate::ui::console::console_update_system,
                    crate::ui::console::test_log_system,
                    crate::ui::status::status_update_system,
                    crate::ui::input::input_ui_system,
                )
            )
            .add_systems(Update, crate::maps::handle_map_events_exclusive);
            
        app.insert_resource(crate::systems::inventory::InventoryActionQueue::default())
           .insert_resource(crate::ui::ConsoleLog::new());
    }
}
