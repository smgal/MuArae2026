//! 핵심 게임 플러그인 및 상태 (시안 4-3 UI + GameState + 4종 단색 CRT 테마)

use bevy::prelude::*;

pub mod config;
pub mod constants;
pub mod game_state;
pub mod theme;
pub mod tiles;

pub use config::*;

use crate::core::game_state::{ActiveCampaign, GameState, PendingLaunch};
use crate::resources::save_data::SessionSaveCache;
use crate::resources::time_events::TimeEvents;
use crate::resources::{
    ActiveEvents, BookReaderState, CityState, DialogueState, EquippedItem, EventFlags,
    MysteryState, ScreenColorMask,
};
use crate::systems::{
    camera::camera_follow_player_system, map_renderer::setup_map_system,
    map_renderer::update_map_tiles_system, player_movement::player_input_system,
    tile_sheet_loader::load_tile_sheet,
};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .insert_resource(ActiveCampaign::default())
            .insert_resource(PendingLaunch::default())
            .insert_resource(CityState::default())
            .insert_resource(SessionSaveCache::default())
            .insert_resource(crate::ui::title::TitleScreenState::default())
            .insert_resource(ScreenColorMask::default())
            .insert_resource(EventFlags::default())
            .insert_resource(ActiveEvents::default())
            .insert_resource(TimeEvents::default())
            .insert_resource(crate::resources::ItemRegistry::default())
            .insert_resource(DialogueState::default())
            .insert_resource(BookReaderState::default())
            .insert_resource(EquippedItem::default())
            .insert_resource(MysteryState::default())
            .insert_resource(crate::systems::telemetry_fx::TelemetryPulseQueue::default())
            .insert_resource(Time::<Fixed>::from_hz(config::TARGET_FPS as f64))
            .insert_resource(crate::resources::MapTransition::default())
            .insert_resource(crate::resources::MapOverrideCache::default())
            .insert_resource(crate::systems::map_editor::MapEditorState::default())
            .insert_resource(crate::components::FocusCache::default())
            .insert_resource(crate::maps::LastTriggerTile::default())
            .insert_resource(crate::maps::CurrentMapScript::default())
            .insert_resource(crate::systems::inventory::InventoryActionQueue::default())
            .insert_resource(crate::ui::input::UiActionQueue::default())
            .init_resource::<crate::ui::mobile::MobileLayout>()
            .init_resource::<crate::ui::mobile::MobileInput>()
            .insert_resource(crate::ui::console::ConsoleLog::new())
            .insert_resource(crate::ui::console::ActionLog::default())
            .insert_resource(crate::ui::console::UnifiedLog::default())
            .insert_resource(crate::ui::context_dock::ContextDockState::default())
            .insert_resource(crate::ui::inventory::InventoryModalState::default())
            .insert_resource(crate::ui::map_overlay::MapOverlayState::default())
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
            // 이동은 Exploring 상태에서만 허용 (대화·책·모달 중 입력 차단)
            .add_systems(
                FixedUpdate,
                player_input_system.run_if(in_state(GameState::Exploring)),
            )
            .add_systems(Update, camera_follow_player_system)
            .add_systems(
                Update,
                (
                    crate::ui::title::title_screen_system,
                    crate::ui::title::title_patrol_animation_system,
                    crate::ui::layout::sync_gameplay_ui_visibility_system,
                    crate::ui::mobile::update_layout,
                    crate::systems::save_load_system::save_load_hotkey_system,
                    crate::systems::inventory::inventory_system,
                    crate::systems::tile_animation::tile_animation_system,
                    crate::systems::focus_system::focus_detection_system,
                    crate::systems::focus_highlight::focus_highlight_system,
                    crate::systems::telemetry_fx::telemetry_pulse_system,
                    update_map_tiles_system,
                ),
            )
            .add_systems(
                Update,
                crate::systems::npc_patrol::npc_patrol_system.run_if(in_state(GameState::Exploring)),
            )
            .add_systems(PostUpdate, crate::ui::update_camera_viewport)
            .add_systems(
                Update,
                (
                    crate::systems::collision::player_collision_system,
                    crate::systems::map_editor::map_editor_exclusive_system,
                    crate::systems::map_renderer::sync_tile_window_system,
                    crate::systems::visibility::process_map_visibility_system,
                    crate::systems::visibility::npc_line_of_sight_system,
                    crate::systems::npc_sprite::update_npc_sprite_system,
                    crate::systems::shadow::shadow_casting_system,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                crate::systems::player_sprite::update_player_sprite_system,
            )
            // 통합 서사 로그 & 스마트 컨텍스트 독 & 시안 4-3 UI 시스템 체인
            .add_systems(
                Update,
                (
                    crate::ui::console::sync_unified_log_system,
                    crate::ui::console::console_update_system,
                    crate::ui::console::console_scroll_system,
                    crate::ui::console::console_auto_scroll_system,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    crate::ui::layout::ui_theme_sync_system,
                    crate::ui::status::status_update_system,
                    crate::ui::status::focus_dock_update_system,
                    crate::ui::context_dock::sync_context_tab_on_state_system,
                    crate::ui::context_dock::context_dock_render_system,
                    crate::ui::inventory::inventory_ui_system,
                    crate::ui::help::help_ui_system,
                    crate::ui::map_overlay::map_overlay_system,
                    crate::ui::input::input_ui_system,
                ),
            )
            // PreUpdate에서 통합 트리거 및 상태 전이 처리
            .add_systems(PreUpdate, (
                crate::ui::mobile::handle_touch_input.after(bevy::input::InputSystems),
                crate::maps::handle_map_triggers_exclusive,
            ).chain());
    }
}
