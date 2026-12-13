//! 사용자 인게임 맵 편집기(`[F9]`)의 타일 수정 내역 영속 저장 및 자동 로드
//!
//! 수정된 타일만 희소 패치(JSON)로 `avej-game/assets/maps/overrides/map_<id>.json`에 저장하며,
//! 게임 시작 및 맵 전환 시 `script.on_load()` 직후 자동으로 덮어써서 반영된다.

use crate::resources::MapData;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TileOverrideEntry {
    pub x: u32,
    pub y: u32,
    pub tile_id: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MapOverrideFile {
    pub map_id: u32,
    pub tile_overrides: Vec<TileOverrideEntry>,
}

/// 세션 중 편집·로드된 맵별 타일 오버라이드 캐시
#[derive(Resource, Default, Debug, Clone)]
pub struct MapOverrideCache {
    pub by_map: HashMap<u32, BTreeMap<(u32, u32), u32>>,
}

/// 실행 작업 디렉터리(`avej-game/` 또는 레포 루트)에 무관하게 일관된 오버라이드 경로 반환
pub fn resolve_override_path(map_id: u32) -> PathBuf {
    let base = if Path::new("assets/maps").exists() {
        PathBuf::from("assets/maps/overrides")
    } else if Path::new("avej-game/assets/maps").exists() {
        PathBuf::from("avej-game/assets/maps/overrides")
    } else {
        PathBuf::from("assets/maps/overrides")
    };
    base.join(format!("map_{}.json", map_id))
}

/// 디스크에서 특정 맵의 오버라이드 파일 읽기
#[cfg(not(target_arch = "wasm32"))]
pub fn load_map_override_file(map_id: u32) -> Option<MapOverrideFile> {
    let path = resolve_override_path(map_id);
    let content = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<MapOverrideFile>(&content).ok()
}

#[cfg(target_arch = "wasm32")]
pub fn load_map_override_file(_map_id: u32) -> Option<MapOverrideFile> {
    None
}

/// 맵별 오버라이드를 디스크에 저장하고 저장된 경로 반환
#[cfg(not(target_arch = "wasm32"))]
pub fn save_map_override_file(
    map_id: u32,
    overrides: &BTreeMap<(u32, u32), u32>,
) -> Result<PathBuf, String> {
    let path = resolve_override_path(map_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let payload = MapOverrideFile {
        map_id,
        tile_overrides: overrides
            .iter()
            .map(|(&(x, y), &tile_id)| TileOverrideEntry { x, y, tile_id })
            .collect(),
    };
    let json = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path)
}

#[cfg(target_arch = "wasm32")]
pub fn save_map_override_file(
    _map_id: u32,
    _overrides: &BTreeMap<(u32, u32), u32>,
) -> Result<PathBuf, String> {
    Err("WASM 환경에서는 디스크 파일 저장이 지원되지 않습니다.".to_string())
}

/// 맵 로드 직후 디스크 + 세션 캐시에 저장된 타일 오버라이드를 `MapData`에 적용
pub fn apply_overrides_to_world(world: &mut World) -> usize {
    let map_id = world.resource::<MapData>().map_id;

    // 1. 세션 캐시에 없으면 디스크에서 1회 로드해 캐시에 적재
    let mut entries: BTreeMap<(u32, u32), u32> = {
        let mut cache = world.get_resource_or_insert_with(MapOverrideCache::default);
        if let Some(existing) = cache.by_map.get(&map_id) {
            existing.clone()
        } else if let Some(file) = load_map_override_file(map_id) {
            let mut map = BTreeMap::new();
            for e in file.tile_overrides {
                map.insert((e.x, e.y), e.tile_id);
            }
            cache.by_map.insert(map_id, map.clone());
            map
        } else {
            BTreeMap::new()
        }
    };

    if entries.is_empty() {
        return 0;
    }

    let mut applied = 0usize;
    if let Some(mut md) = world.get_resource_mut::<MapData>() {
        for ((x, y), tile_id) in entries.drain_filter_compat() {
            if md.set_tile(x, y, tile_id) {
                applied += 1;
            }
        }
    }
    applied
}

trait DrainCompat {
    fn drain_filter_compat(&mut self) -> Vec<((u32, u32), u32)>;
}

impl DrainCompat for BTreeMap<(u32, u32), u32> {
    fn drain_filter_compat(&mut self) -> Vec<((u32, u32), u32)> {
        self.iter().map(|(&k, &v)| (k, v)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn override_json_roundtrip_and_apply_works() {
        let mut map = BTreeMap::new();
        map.insert((10, 20), 235);
        map.insert((11, 20), 38);

        let file = MapOverrideFile {
            map_id: 100,
            tile_overrides: map
                .iter()
                .map(|(&(x, y), &tile_id)| TileOverrideEntry { x, y, tile_id })
                .collect(),
        };
        let json = serde_json::to_string(&file).expect("serialize override");
        let parsed: MapOverrideFile = serde_json::from_str(&json).expect("deserialize override");
        assert_eq!(parsed.map_id, 100);
        assert_eq!(parsed.tile_overrides.len(), 2);

        let mut world = World::new();
        let md = MapData::new(100, 32, 32);
        world.insert_resource(md);
        let mut cache = MapOverrideCache::default();
        cache.by_map.insert(100, map);
        world.insert_resource(cache);

        let count = apply_overrides_to_world(&mut world);
        assert_eq!(count, 2);
        assert_eq!(world.resource::<MapData>().get_tile(10, 20), Some(235));
        assert_eq!(world.resource::<MapData>().get_tile(11, 20), Some(38));
    }
}
