use bevy::prelude::*;
use crate::resources::EventType;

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
    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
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

/// Event triggered when a map event (Open, Search, etc) occurs.
#[derive(Event)]
pub struct MapExecutionEvent {
    pub event_type: EventType,
    pub event_id: i32,
}

/// Event triggered when player talks to an NPC.
#[derive(Event)]
pub struct MapTalkEvent {
    pub npc_id: i32,
    pub text: String,
}

/// System to handle map events by delegating to the current map script.
/// This must be an exclusive system to allow &mut World access for the script.
pub fn handle_map_events_exclusive(world: &mut World) {
    // 1. Collect MapExecutionEvents
    // Events type is currently missing in this environment.
    // Logic disabled temporarily to allow compilation.
    /*
    let mut execution_events = Vec::new();
    world.resource_scope(|_world, mut events: Mut<Events<MapExecutionEvent>>| {
        for event in events.drain() {
            execution_events.push(event);
        }
    });

    // 2. Collect MapTalkEvents
    let mut talk_events = Vec::new();
    world.resource_scope(|_world, mut events: Mut<Events<MapTalkEvent>>| {
        for event in events.drain() {
            talk_events.push(event);
        }
    });

    // 3. Delegate to Script
    if !execution_events.is_empty() || !talk_events.is_empty() {
        world.resource_scope(|world, mut script_res: Mut<CurrentMapScript>| {
            let script = &mut script_res.0;
            
            for event in execution_events {
                script.on_event(world, event.event_type, event.event_id);
            }
            
            for event in talk_events {
                if let Some(response) = script.on_talk(world, event.npc_id, &event.text) {
                    // Handle response (show dialog UI)
                    // For now, print to console
                     if let Some(mut console) = world.get_resource_mut::<crate::ui::ConsoleLog>() {
                        console.add_message(format!("NPC: {}", response));
                    }
                }
            }
        });
    }
    */
}

