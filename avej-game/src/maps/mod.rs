use crate::resources::EventType;
use bevy::prelude::*;

/// Map Script Interface
/// A trait that defines the logic for a specific map.
/// Implementations handle events, initialization, and NPC dialogues.
pub trait MapScript: Send + Sync {
    /// Called when the map is loaded.
    /// Use this to play BGM, show initial messages, or register time events.
    fn on_load(&mut self, world: &mut World);

    /// Called when the map is unloaded.
    /// Use for cleanup if necessary.
    fn on_unload(&mut self, world: &mut World) {}

    /// Called when a map event is triggered (e.g., Look, Search, Open, Touch).
    /// event_id: The ID of the event from map data.
    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32);

    /// Called when talking to an NPC.
    /// npc_id: The NpcId component value of the NPC.
    /// question: The keyword or phrase the player is saying (e.g., "hello", "name").
    /// Returns: Some(response_text) if handled, None if default behavior should occur.
    fn on_talk(&mut self, _world: &mut World, _npc_id: i32, _question: &str) -> Option<String> {
        None
    }
}

/// Resource to hold the currently active map script.
#[derive(Resource)]
pub struct CurrentMapScript(pub Box<dyn MapScript>);

impl Default for CurrentMapScript {
    fn default() -> Self {
        // Default empty script to avoid crashes if no map is loaded
        CurrentMapScript(Box::new(EmptyMapScript))
    }
}

/// A default empty map script that does nothing.
struct EmptyMapScript;

impl MapScript for EmptyMapScript {
    fn on_load(&mut self, _world: &mut World) {}
    fn on_event(&mut self, _world: &mut World, _event_type: EventType, _event_id: i32) {}
}

pub mod map01;
pub mod map02;
pub mod map03;

/// Exclusive startup system to load the initial map script (Map 01).
/// This runs after standard startup systems to apply map-specific logic.
pub fn setup_initial_map_exclusive(world: &mut World) {
    // Initialize empty MapData resource first
    world.insert_resource(crate::resources::MapData::default());

    // Create Map01 Script
    let mut script = Box::new(map01::Map01Script);

    // Trigger on_load (will populate MapData)
    script.on_load(world);

    // Store in Resource
    world.insert_resource(CurrentMapScript(script));

    // Log
    if let Some(mut console) = world.get_resource_mut::<crate::ui::ConsoleLog>() {
        console.add_message("System: Initial Map Script (Map01) Loaded.".to_string());
    }
}

/// System to handle map triggers (On, Action, Search, etc) by delegating to the current map script.
/// This must be an exclusive system to allow &mut World access for the script.
pub fn handle_map_triggers_exclusive(world: &mut World) {
    use crate::components::TilePosition;
    use crate::resources::map_data::EventType;

    // 1. Collect triggers
    let mut triggers = Vec::new();
    let mut talk_trigger = None;

    // --- On Trigger ---
    let mut player_pos = None;
    if let Some(mut query) = world
        .query_filtered::<&TilePosition, With<crate::components::Player>>()
        .iter(world)
        .next()
    {
        player_pos = Some((query.x, query.y));
    }

    if let Some((px, py)) = player_pos {
        static mut LAST_POS: Option<(u32, u32)> = None;
        let pos_changed = unsafe { LAST_POS != Some((px, py)) };

        if pos_changed {
            if let Some(map_data) = world.get_resource::<crate::resources::MapData>() {
                for event in &map_data.events {
                    if event.pos.0 == px && event.pos.1 == py && event.event_type == EventType::On {
                        triggers.push((EventType::On, event.id));
                    }
                }
            }
            unsafe {
                LAST_POS = Some((px, py));
            }
        }
    }

    // --- Input Triggers (Action, Search, Read, Open) ---
    let keyboard = world.get_resource::<ButtonInput<KeyCode>>().unwrap();
    let focus_cache = world
        .get_resource::<crate::components::FocusCache>()
        .unwrap();

    // Check if we have a valid focus type (not None)
    if focus_cache.focus_type != crate::components::FocusType::None {
        let mut trigger_type = None;
        let mut auto_toggle_door = false;
        let focus_pos = focus_cache.last_target;

        if keyboard.just_pressed(KeyCode::KeyA)
            || keyboard.just_pressed(KeyCode::Enter)
            || keyboard.just_pressed(KeyCode::Space)
        {
            match focus_cache.focus_type {
                crate::components::FocusType::Action => trigger_type = Some(EventType::Action),
                crate::components::FocusType::Open => {
                    // Pascal logic: if Open event exists, trigger it. Otherwise, auto-toggle door.
                    if focus_cache.event_id.is_some() {
                        trigger_type = Some(EventType::Open);
                    } else {
                        // No Open event registered - auto-toggle door (Pascal default behavior)
                        auto_toggle_door = true;
                    }
                }
                crate::components::FocusType::Talk => {
                    if let Some(npc_id) = focus_cache.npc_id {
                        // Use npc_id from cache directly
                        talk_trigger = Some((npc_id as i32, "GREETING".to_string()));
                    }
                }
                _ => {}
            }
        } else if keyboard.just_pressed(KeyCode::KeyS) {
            if focus_cache.focus_type == crate::components::FocusType::Search {
                trigger_type = Some(EventType::Search);
            }
        } else if keyboard.just_pressed(KeyCode::KeyR) {
            if focus_cache.focus_type == crate::components::FocusType::Look {
                trigger_type = Some(EventType::Read);
            }
        }

        // Handle event triggers
        if let Some(tt) = trigger_type {
            if let Some(eid) = focus_cache.event_id {
                triggers.push((tt, eid));
            }
        }

        // Handle automatic door toggle (Pascal: tile := tile xor $01)
        if auto_toggle_door {
            if let Some((door_x, door_y)) = focus_pos {
                // Get current tile ID
                let current_tile = world
                    .get_resource::<crate::resources::MapData>()
                    .and_then(|md| md.get_tile(door_x, door_y));

                if let Some(tile_id) = current_tile {
                    // Use helper function: updates MapData + Sprite immediately
                    crate::resources::MapData::set_tile_and_update_sprite(
                        world,
                        door_x,
                        door_y,
                        tile_id ^ 1, // XOR 1 to toggle between CLOSE and OPEN
                    );
                }
            }
        }
    }

    // --- Time Triggers ---
    // Extract delta_secs before mutable borrow
    let delta_secs = world.get_resource::<Time>().unwrap().delta_secs();
    let delta_ticks = (delta_secs * 20.0) as u64;

    if let Some(mut time_events) =
        world.get_resource_mut::<crate::resources::time_events::TimeEvents>()
    {
        // Increment ticks based on time delta (approx 20 ticks per second)
        for _ in 0..delta_ticks {
            time_events.increment_tick();
        }

        let processed = time_events.check();
        for eid in processed {
            triggers.push((EventType::Time, eid));
        }
    }

    // 2. Execute triggers
    if !triggers.is_empty() || talk_trigger.is_some() {
        world.resource_scope(|world, mut script_res: Mut<CurrentMapScript>| {
            let script = &mut script_res.0;

            for (etype, eid) in triggers {
                script.on_event(world, etype, eid);
            }

            if let Some((npc_id, text)) = talk_trigger {
                if let Some(response) = script.on_talk(world, npc_id as i32, &text) {
                    if let Some(mut console) = world.get_resource_mut::<crate::ui::ConsoleLog>() {
                        console.add_message(format!("NPC: {}", response));
                    }
                }
            }
        });
    }
}
