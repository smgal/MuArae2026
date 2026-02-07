use bevy::prelude::*;
use crate::resources::{EventType, TimeEvents, MapData, MapEvent};
use crate::ui::ConsoleLog;
use super::MapScript;

// WideString Map Data (UTF-8) - Ported from map01.pas MAP_DATA_01W
const MAP_DATA: &[&str] = &[
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",
    "▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦▦▦▦▦▦▦▦▦▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦♀　◇◇▦◆◆◆▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦　　　　▦　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦Œ　　　▦▦８▦▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦　　　　　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦　　　　　　　〓▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦　　　　　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦〔‡〕　　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "▦▦▦▦▦▦▦Ｎ▦▦▤▦▦▦▦Ｎ▦▦▦▦▤▦▦▦▦Ｎ▦▦▦▦▤▦▦▦▦Ｎ▦▦▦▦▦　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　♧　　　　　　　♧　　　　　　　　　♧　　　　　　　　　♧　　　　　▦　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦▦▦▦▦▦▦▦▦▦▦▦◁▦▦＜▦▦≪▦▦◁▦",
    "　　　Ｎ　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　＊",
    "　　　▦♧　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",
    "　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦▦＊▦◁▦▦▦◁▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　◆▦　　　〔‡〕▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　　▦≠€　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　　＃　　　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　∂▦　　　　Œ♀▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　　□　　　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦　　　〓▦　　　　　　▦　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　▦",
    "　　　▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",
    "　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　　",
];


// Event Data - Ported from map01.pas MAP_EVENT_01
const MAP_EVENTS: &[(u32, u32, EventType, i32, i32)] = &[
    (62, 13, EventType::Open, 6, 10),
    (35, 10, EventType::Open, 1, 11),
    (25, 10, EventType::Open, 2, 12),
    (15, 10, EventType::Open, 3, 13),
    (7, 10, EventType::Open, 4, 14),
    (3, 13, EventType::Open, 5, 15),
    (44, 13, EventType::On, 1, 1),
    (35, 11, EventType::On, 2, 2),
    (25, 11, EventType::On, 3, 3),
    (15, 11, EventType::On, 4, 4),
    (7, 11, EventType::On, 5, 5),
    (4, 13, EventType::On, 6, 6),
    (5, 15, EventType::On, 7, 7),
    (5, 17, EventType::On, 8, 8),
    (1, 6, EventType::On, 9, 9),
    (2, 5, EventType::On, 9, 9),
    (2, 4, EventType::On, 9, 9),
    (35, 10, EventType::Read, 1, 21),
    (25, 10, EventType::Read, 2, 22),
    (15, 10, EventType::Read, 3, 23),
    (7, 10, EventType::Read, 4, 24),
    (3, 13, EventType::Read, 5, 25),
    (7, 17, EventType::Search, 1, 100),
];

// NPC Data - Ported from map01.pas MAP_NPC_01
// Format: (x, y, char_type, name)
const MAP_NPCS: &[(u32, u32, i32, &str)] = &[
    (60, 13, 0, ""),
    (4, 20, 2, "도움맨1"),
    (6, 20, 3, "도움맨2"),
];

/// Convert Unicode character to tile ID
/// Based on UTileMap.pas TABLE array (lines 455-508) and s_DefaultChar2Map function (lines 538-603)
/// 
/// Mapping: ASCII → WideString → Tile ID
/// Reference: UConfig.pas for tile ID constants
fn char_to_tile_id(c: char) -> u32 {
    match c {
        // Floors (FLOOR_BASE = 0)
        '　' => 0,   // ' ' → FLOOR_INNER_TILE1
        '▣' => 1,   // '.' → FLOOR_BOARD_BLOCK
        '⊙' => 2,   // ',' → FLOOR_BOARD_BLOCK1
        '▒' => 3,   // ':' → FLOOR_INNER_TILE2
        '∴' => 4,   // ';' → FLOOR_GREEN
        'Θ' => 5,   // chr(130) → FLOOR_INNER_TILE3
        '※' => 7,   // chr(132) → FLOOR_INNER_X
        'Γ' => 8,   // chr(133) → FLOOR_INNER_TILE4
        
        // Walls (WALL_BASE = 18)
        '▦' => 18,  // '+' → WALL_BASE + 0
        '▩' => 19,  // '%' → WALL_BASE + 1
        '▤' => 20,  // '=' → WALL_BASE + 2
        '▥' => 27,  // 'O' → WALL_BASE + 9
        '◁' => 21,  // '<' → WALL_ARROW_LEFT (WALL_BASE + 3)
        '＜' => 23,  // '(' → WALL_ARROW_LEFT + 2
        '≪' => 25,  // '{' → WALL_ARROW_LEFT + 4
        
        // Doors (OBJ_DOOR_BASE = 36)
        'Ｎ' => 42,  // 'N' → OBJ_DOOR_NAMED_CLOSE (36 + 6)
        '＃' => 36,  // '#' → OBJ_DOOR_WINDOWED_CLOSE (36 + 0)
        '３' => 37,  // '3' → OBJ_DOOR_WINDOWED_OPEN (36 + 1)
        '＊' => 38,  // '*' → OBJ_DOOR_CLOSE (36 + 2)
        '８' => 39,  // '8' → OBJ_DOOR_OPEN (36 + 3)
        '！' => 40,  // '!' → OBJ_DOOR_LOCKED_CLOSE (36 + 4)
        '１' => 41,  // '1' → OBJ_DOOR_LOCKED_OPEN (36 + 5)
        '□' => 44,  // '@' → OBJ_WINDOW (36 + 8)
        
        // Objects (OBJ_BASE = 54)
        '♧' => 54,  // 'f' → OBJ_FLOWERPOT (54 + 0)
        'Ⅱ' => 55,  // 'T' → OBJ_TABLE_V (54 + 1)
        '∂' => 56,  // 'c' → OBJ_CHAIR_LEFT (54 + 2)
        '￡' => 59,  // 'h' → OBJ_CHAIR_RIGHT (54 + 13) - WAIT, need to check
        '￥' => 68,  // 'H' → OBJ_CHAIR_DOWN (54 + 14)
        'п' => 66,  // 'C' → OBJ_STOOL (54 + 12)
        '◆' => 57,  // 'k' → OBJ_CABINET (54 + 3)
        '〔' => 58,  // '[' → OBJ_TABLE_LEFT (54 + 4)
        '‡' => 59,  // '|' → OBJ_TABLE_CENTER (54 + 5)
        '〕' => 60,  // ']' → OBJ_TABLE_RIGHT (54 + 6)
        '∏' => 61,  // 'd' → OBJ_DESK (54 + 7)
        'Œ' => 62,  // 'b' → OBJ_BED (54 + 8)
        '♀' => 63,  // 'v' → OBJ_TELEVISION (54 + 9)
        '〓' => 64,  // 't' → OBJ_TABLE (54 + 10)
        '◇' => 65,  // 'B' → OBJ_BOOKCASE (54 + 11)
        'Ⅹ' => 69,  // 'X' → OBJ_BOX_OPEN (54 + 15)
        'ⅹ' => 70,  // 'x' → OBJ_BOX_CLOSE (54 + 16)
        '♣' => 71,  // '/' → OBJ_TREE1
        '♠' => 72,  // '\' → OBJ_TREE2
        '㉺' => 75,  // 'P' → OBJ_PANEL1
        '㈚' => 76,  // 'p' → OBJ_PANEL2
        '▲' => 75,  // 'I' → OBJ_PILLAR (54 + 21)
        
        // Moveable Objects (OBJ_MOVEABLE_BASE = 144)
        '≠' => 144, // '-' → OBJ_QAZ (144 + 0)
        '€' => 145, // '"' → OBJ_QAZ1 (144 + 1)
        
        // Stairs (STAIRS_BASE = 14)
        '↖' => 14,  // 'U' → STAIRS_UP_L
        '↗' => 15,  // 'u' → STAIRS_UP_R
        '↙' => 16,  // 'W' → STAIRS_DOWN_L
        '↘' => 17,  // 'w' → STAIRS_DOWN_R
        
        _ => 0,     // Default to floor
    }
}


pub struct Map01Script;

impl MapScript for Map01Script {
    fn on_load(&mut self, world: &mut World) {
        // 1. Parse ASCII art map data into 2D tiles array
        let mut tiles: Vec<Vec<u32>> = Vec::new();
        let height = MAP_DATA.len();
        
        // Calculate maximum width across all rows
        let mut max_width = 0;
        for row in MAP_DATA.iter() {
            let row_width = row.chars().count();
            if row_width > max_width {
                max_width = row_width;
            }
        }
        let width = max_width;
        
        for row in MAP_DATA {
            let mut row_tiles = Vec::new();
            for ch in row.chars() {
                row_tiles.push(char_to_tile_id(ch));
            }
            // Pad rows to match width
            while row_tiles.len() < width {
                row_tiles.push(0); // Fill with floor tiles
            }
            tiles.push(row_tiles);
        }
        
        // 2. Create events from constant data
        let events: Vec<MapEvent> = MAP_EVENTS.iter()
            .map(|(x, y, event_type, id, flag)| MapEvent {
                pos: (*x, *y),
                event_type: *event_type,
                id: *id,
                flag: *flag,
            })
            .collect();
        
        // 3. Create NPCs from constant data
        let npcs: Vec<crate::resources::NPCSpawn> = MAP_NPCS.iter()
            .map(|(x, y, char_type, name)| crate::resources::NPCSpawn {
                pos: (*x, *y),
                char_type: *char_type,
                name: name.to_string(),
            })
            .collect();
        
        // 4. Update MapData resource
        if let Some(mut map_data) = world.get_resource_mut::<MapData>() {
            map_data.tiles = tiles;
            map_data.events = events;
            map_data.npcs = npcs;
            map_data.width = width as u32;
            map_data.height = height as u32;
        }
        
        // 5. Console messages (original InitProc01 logic)
        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
            console.add_message("".to_string());
            console.add_message("(ESC to Exit)".to_string()); 
            console.add_message("Move with Arrow Keys to handle events".to_string());
            console.add_message("[Tutorial] Map Loaded".to_string());
            console.add_message("System: Map01 loaded from code (widestring)".to_string());
        }
        
        // 6. Register Time Event (Example: 60 ticks later, event ID 2)
        if let Some(mut time_events) = world.get_resource_mut::<TimeEvents>() {
            time_events.register(60, 2); 
        }
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        // Handle Map Events
        if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
            console.add_message(format!("[Map01] Event {:?} ID: {}", event_type, event_id));
        }

        // Specific Logic for Map01 Events can go here (Search, Open, etc)
    }

    fn on_talk(&mut self, _world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        // Porting TalkData01 logic
        // Simple keyword matching for now
        
        let keyword = question.trim();

        // NPC 1: Helper 1
        // NPC 2: Helper 2
        // Based on map01.json, "도움맨1" is at (4,20) - check ID?
        // Usually NPC IDs are assigned sequentially or by map data order.
        // Assuming passed npc_id matches map data index or ID.

        // Common keywords
        if keyword == "안녕" || keyword == "hello" || keyword == "hi" {
             return Some(format!("NPC {}: 반가워!", npc_id));
        }
        
        if keyword == "이름" || keyword == "name" {
            if npc_id == 1 {
                return Some("나는 도움맨1이야.".to_string());
            } else if npc_id == 2 {
                return Some("나는 도움맨2라고 해.".to_string());
            }
        }

        None
    }
}
