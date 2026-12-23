//! 게임 저장/불러오기 시스템 (네이티브 파일 + 세션 캐시 지원)

use crate::components::{Direction, Inventory, Player, PlayerParameter, TilePosition};
use crate::core::game_state::{ActiveCampaign, GameState, LaunchRequest, PendingLaunch};
use crate::resources::save_data::{
    EventFlagsSaveData, InventorySaveData, ItemSaveData, PlayerSaveData, SaveData, SavePreview,
    SessionSaveCache, CURRENT_SAVE_VERSION,
};
use crate::resources::{CityState, DialogueState, EquippedItem, EventFlags, MapData};
use bevy::prelude::*;

/// 네이티브 저장 파일 경로
#[cfg(not(target_arch = "wasm32"))]
const SAVE_FILE_PATH: &str = "savegame.json";

/// 현재 월드 상태를 `SaveData`로 스냅샷 생성
pub fn capture_save_from_world(world: &mut World) -> Option<SaveData> {
    let campaign = *world.resource::<ActiveCampaign>();
    let map_data = world.resource::<MapData>().clone();
    let event_flags = world.resource::<EventFlags>().flags.clone();
    let equipped_index = world.resource::<EquippedItem>().index;
    let discovered_keywords = world.resource::<DialogueState>().discovered_keywords.clone();
    let mut city_state = world.resource::<CityState>().clone();

    let mut pq = world.query::<(&Player, &TilePosition, &Direction, &Inventory, &PlayerParameter)>();
    let (player, tile_pos, dir, inventory, params) = pq.iter(world).next()?;
    if let Some(d) = map_data.district_at(tile_pos.x, tile_pos.y) {
        city_state.current_district = d.to_string();
    }

    let saved_items: Vec<ItemSaveData> = inventory.items.iter().map(ItemSaveData::from).collect();

    Some(SaveData {
        version: CURRENT_SAVE_VERSION,
        campaign,
        map_id: map_data.map_id,
        location_name: map_data.location_name_at(tile_pos.x, tile_pos.y).to_string(),
        player: PlayerSaveData {
            name: player.name.clone(),
            level: 1,
            hp: params.hp,
            max_hp: 100,
            mp: params.mp,
            max_mp: 50,
            xp: 0,
            gold: params.gold,
            tile_x: tile_pos.x,
            tile_y: tile_pos.y,
            direction: PlayerSaveData::direction_from_enum(*dir),
        },
        inventory: InventorySaveData { items: saved_items },
        equipped_index,
        event_flags: EventFlagsSaveData { flags: event_flags },
        discovered_keywords,
        city_state,
        map_changes: Default::default(),
    })
}

/// 저장 데이터를 디스크(네이티브) 및 세션 캐시에 저장
pub fn persist_save_data(world: &mut World, data: SaveData) -> Result<String, String> {
    let loc = data.location_name.clone();
    world.resource_mut::<SessionSaveCache>().latest = Some(data.clone());

    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::fs::File;
        use std::io::Write;
        let json_str = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
        let mut file = File::create(SAVE_FILE_PATH).map_err(|e| e.to_string())?;
        file.write_all(json_str.as_bytes())
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_arch = "wasm32")]
    {
        let json = serde_json::to_string(&data).map_err(|e| e.to_string())?;
        let storage = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
            .ok_or_else(|| "브라우저 저장소를 사용할 수 없습니다 (현재 세션에는 기록됨).".to_string())?;
        storage.set_item("muarae2026.save.v1", &json)
            .map_err(|_| "브라우저 저장 공간에 기록하지 못했습니다.".to_string())?;
    }

    Ok(loc)
}

/// 저장 데이터를 세션 캐시 또는 디스크(네이티브)에서 읽기
pub fn load_persisted_save(cache: Option<&SessionSaveCache>) -> Option<SaveData> {
    if let Some(cached) = cache.and_then(|c| c.latest.clone()) {
        return Some(cached);
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::fs::File;
        use std::io::Read;
        if let Ok(mut file) = File::open(SAVE_FILE_PATH) {
            let mut json_str = String::new();
            if file.read_to_string(&mut json_str).is_ok() {
                if let Ok(save_data) = serde_json::from_str::<SaveData>(&json_str) {
                    return Some(save_data);
                }
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    if let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten()) {
        if let Ok(Some(json)) = storage.get_item("muarae2026.save.v1") {
            if let Ok(data) = serde_json::from_str::<SaveData>(&json) { return Some(data); }
        }
    }

    None
}

/// 타이틀 '이어 하기' 버튼용 저장 미리보기 조회
pub fn load_save_preview(cache: Option<&SessionSaveCache>) -> Option<SavePreview> {
    load_persisted_save(cache).map(|s| s.to_preview())
}

/// `[F5]` 빠른 저장 / `[F6]` 빠른 불러오기 키 감지 시스템
pub fn save_load_hotkey_system(
    state: Res<State<GameState>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut pending: ResMut<PendingLaunch>,
) {
    if *state.get() == GameState::TitleScreen {
        return;
    }
    if keyboard.just_pressed(KeyCode::F5) {
        pending.request = Some(LaunchRequest::QuickSave);
    } else if keyboard.just_pressed(KeyCode::F6) {
        pending.request = Some(LaunchRequest::ContinueSaved);
    }
}
