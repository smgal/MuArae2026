use bevy::prelude::*;
use std::fs::File;
use std::io::{Read, Write};
use crate::resources::save_data::{SaveData, CURRENT_SAVE_VERSION, PlayerSaveData, InventorySaveData, ItemSaveData, EventFlagsSaveData};
use crate::resources::{MapData, EventFlags, MapTransition};
use crate::components::{Player, Inventory, TilePosition, Direction};

/// 저장 파일 경로
// TODO: 실제 배포 시에는 OS별 데이터 경로 사용 (directories crate 등)
const SAVE_FILE_PATH: &str = "savegame.json";

/// 게임 저장 시스템
pub fn save_game_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    player_query: Query<(&TilePosition, &Direction, &Inventory), With<Player>>,
    // 플레이어 스탯 등 추가 정보가 있다면 여기서 쿼리
    map_data: Res<MapData>,
    event_flags: Res<EventFlags>,
) {
    if !keyboard_input.just_pressed(KeyCode::F5) {
        return;
    }

    // 플레이어 데이터 수집
    if let Some((tile_pos, dir, inventory)) = player_query.iter().next() {
        let mut save_data = SaveData::default();
        
        // 1. 버전 설정
        save_data.version = CURRENT_SAVE_VERSION;
        
        // 2. 맵 ID 저장
        save_data.map_id = map_data.map_id;
        
        // 3. 플레이어 정보 저장
        save_data.player = PlayerSaveData {
            name: "Player".to_string(), // TODO: 실제 이름 컴포넌트에서 가져오기
            level: 1, // TODO: 실제 레벨
            hp: 100, // TODO: 실제 HP
            max_hp: 100,
            mp: 50,
            max_mp: 50,
            xp: 0,
            tile_x: tile_pos.x,
            tile_y: tile_pos.y,
            direction: PlayerSaveData::direction_from_enum(*dir),
        };
        
        // 4. 인벤토리 저장
        let saved_items: Vec<ItemSaveData> = inventory.items.iter()
            .map(|item| ItemSaveData::from(item))
            .collect();
        
        save_data.inventory = InventorySaveData {
            items: saved_items,
        };
        
        // 5. 이벤트 플래그 저장
        save_data.event_flags = EventFlagsSaveData {
            flags: event_flags.flags.clone(),
        };
        
        // 6. 파일 쓰기
        // JSON 직렬화
        match serde_json::to_string_pretty(&save_data) {
            Ok(json_str) => {
                match File::create(SAVE_FILE_PATH) {
                    Ok(mut file) => {
                        if let Err(e) = file.write_all(json_str.as_bytes()) {
                            eprintln!("[Save] 파일 쓰기 실패: {:?}", e);
                        } else {
                            eprintln!("[Save] 게임 저장 완료: {}", SAVE_FILE_PATH);
                            eprintln!("  > 맵: {}, 위치: ({}, {})", save_data.map_id, save_data.player.tile_x, save_data.player.tile_y);
                        }
                    },
                    Err(e) => eprintln!("[Save] 파일 생성 실패: {:?}", e),
                }
            },
            Err(e) => eprintln!("[Save] JSON 직렬화 실패: {:?}", e),
        }
    } else {
        eprintln!("[Save] 플레이어가 없어 저장할 수 없습니다.");
    }
}

/// 게임 로드 시스템
/// 파일에서 읽어 -> SaveData 파싱 -> MapTransition 예약 -> 로드 후처리
/// 여기서는 Load 요청을 받아 MapTransition에 '로드 모드'로 전환을 요청하는 방식이 적절함.
/// 하지만 현재 MapTransition은 단순 맵 이동만 처리하므로, 
/// 로드 시스템이 직접 리소스를 업데이트하고 맵을 다시 로드하도록 해야 함.
pub fn load_game_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut transition: ResMut<MapTransition>,
    mut event_flags: ResMut<EventFlags>,
    // 플레이어/인벤토리는 맵 로드 후 spawn_player에서 처리되거나, 
    // 여기서 리소스를 설정해두고 spawn_player가 그것을 참조하게 해야 함.
    // 간단하게 구현하기 위해:
    // 1. 파일 읽기
    // 2. MapTransition으로 맵 이동 예약 (target_map_id)
    // 3. MapTransition에 '로드된 플레이어 데이터'를 전달할 방법 필요.
    //    현재 MapTransition은 target_position만 있음.
    //    SaveData 전체를 잠시 보유할 리소스가 필요할 수 있음.
) {
    if !keyboard_input.just_pressed(KeyCode::F6) {
        return;
    }

    match File::open(SAVE_FILE_PATH) {
        Ok(mut file) => {
            let mut json_str = String::new();
            if let Err(e) = file.read_to_string(&mut json_str) {
                eprintln!("[Load] 파일 읽기 실패: {:?}", e);
                return;
            }
            
            match serde_json::from_str::<SaveData>(&json_str) {
                Ok(save_data) => {
                    eprintln!("[Load] 세이브 파일 로드 성공 (v{})", save_data.version);
                    
                    // 버전 체크 (필요 시 마이그레이션)
                    if save_data.version > CURRENT_SAVE_VERSION {
                        eprintln!("[Load] 경고: 상위 버전의 세이브 파일입니다. 일부 데이터가 손실될 수 있습니다.");
                    }
                    
                    // 1. 이벤트 플래그 복원
                    event_flags.flags = save_data.event_flags.flags;
                    
                    // 2. 맵 전환 예약
                    // MapTransition에 로드된 위치 설정
                    transition.schedule(
                        save_data.map_id, 
                        Some((save_data.player.tile_x, save_data.player.tile_y))
                    );
                    
                    // 3. 인벤토리/스탯 복원
                    // 문제: 맵이 로드되고 플레이어가 스폰된 *후*에 인벤토리를 설정해야 함.
                    // 해결책: LoadedGameData 리소스를 만들어서 거기에 저장해두고,
                    // player_spawn 시스템이나 별도의 restore_player_state 시스템이 이를 확인하여 적용.
                    
                    commands.insert_resource(LoadedGameData {
                        player_data: save_data.player,
                        inventory_data: save_data.inventory,
                    });
                    
                    eprintln!("[Load] 게임 로드 예약 완료. 맵 전환 대기 중...");
                },
                Err(e) => eprintln!("[Load] JSON 파싱 실패: {:?}", e),
            }
        },
        Err(e) => eprintln!("[Load] 파일 열기 실패 (파일이 없거나 권한 부족): {:?}", e),
    }
}

/// 로드된 게임 데이터를 임시 저장하는 리소스
#[derive(Resource)]
pub struct LoadedGameData {
    pub player_data: PlayerSaveData,
    pub inventory_data: InventorySaveData,
}

/// 로드된 데이터 적용 시스템 (맵 로드 완료 후 실행)
pub fn restore_loaded_data_system(
    mut commands: Commands,
    loaded_data: Option<Res<LoadedGameData>>,
    mut player_query: Query<(&mut Inventory, &mut Direction), With<Player>>,
) {
    if let Some(data) = loaded_data {
        if let Some((mut inventory, mut dir)) = player_query.iter_mut().next() {
            eprintln!("[Load] 플레이어 상태 복원 중...");
            
            // 인벤토리 복원
            inventory.items = data.inventory_data.items.iter()
                .map(|item_data| item_data.clone().into())
                .collect();
            
            // 방향 복원
            *dir = data.player_data.direction_to_enum();
            
            // 그 외 스탯 복원 (TODO)
            
            // 리소스 제거 (일회용)
            commands.remove_resource::<LoadedGameData>();
            eprintln!("[Load] 복원 완료!");
        }
    }
}
