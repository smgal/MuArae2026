use crate::resources::map_data::MapData;
use bevy::prelude::*;
use serde_json;
use std::fs;

/// 맵 로딩 에러 타입
#[derive(Debug)]
#[allow(dead_code)]
pub enum MapLoadError {
    FileNotFound(String),
    InvalidJson(String),
    InvalidData(String),
    IoError(std::io::Error),
}

impl From<std::io::Error> for MapLoadError {
    fn from(err: std::io::Error) -> Self {
        MapLoadError::IoError(err)
    }
}

impl From<serde_json::Error> for MapLoadError {
    fn from(err: serde_json::Error) -> Self {
        MapLoadError::InvalidJson(err.to_string())
    }
}

/// 맵 ID로 맵 파일 경로 생성
#[allow(dead_code)]
fn get_map_path(map_id: u32) -> String {
    format!("assets/maps/map{:02}.json", map_id)
}

/// 맵 데이터 로드
#[allow(dead_code)]
pub fn load_map(map_id: u32) -> Result<MapData, MapLoadError> {
    let path = get_map_path(map_id);

    // 파일 읽기
    let contents = fs::read_to_string(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            MapLoadError::FileNotFound(path.clone())
        } else {
            MapLoadError::IoError(e)
        }
    })?;

    // JSON 파싱
    let map_data: MapData = serde_json::from_str(&contents)?;

    // 데이터 검증
    validate_map_data(&map_data)?;

    Ok(map_data)
}

/// 맵 데이터 검증
#[allow(dead_code)]
fn validate_map_data(map_data: &MapData) -> Result<(), MapLoadError> {
    // 높이 검증
    if map_data.height != map_data.tiles.len() as u32 {
        return Err(MapLoadError::InvalidData(format!(
            "맵 높이 불일치: {} != {}",
            map_data.height,
            map_data.tiles.len()
        )));
    }

    // 각 행의 너비 검증
    for (y, row) in map_data.tiles.iter().enumerate() {
        if row.len() != map_data.width as usize {
            return Err(MapLoadError::InvalidData(format!(
                "맵 너비 불일치 (행 {}): {} != {}",
                y,
                map_data.width,
                row.len()
            )));
        }
    }

    // 이벤트 위치 검증
    for event in &map_data.events {
        if !map_data.is_valid_position(event.pos.0, event.pos.1) {
            return Err(MapLoadError::InvalidData(format!(
                "이벤트 위치가 맵 범위를 벗어남: ({}, {})",
                event.pos.0, event.pos.1
            )));
        }
    }

    // NPC 위치 검증
    for npc in &map_data.npcs {
        if !map_data.is_valid_position(npc.pos.0, npc.pos.1) {
            return Err(MapLoadError::InvalidData(format!(
                "NPC 위치가 맵 범위를 벗어남: ({}, {})",
                npc.pos.0, npc.pos.1
            )));
        }
    }

    Ok(())
}

/// 맵 로딩 시스템 (Bevy 시스템)
#[allow(dead_code)]
pub fn load_map_system(_commands: Commands, _asset_server: Res<AssetServer>) {
    // 향후 AssetServer를 사용한 비동기 로딩으로 변경 예정
    // 현재는 동기 로딩으로 구현
}
