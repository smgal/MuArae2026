#![allow(dead_code)]
//! 원작 UConfig.pas 및 SF 추리 데모 확장 타일 속성 시스템
//! 이동 가능 여부, 시야 통과 여부, 조사 가능 여부 등을 단일 규칙으로 결정합니다.

pub const BLOCK_W_PITCH: u32 = 18;

// --- 원작 타일 범위 정의 (UConfig.pas 기반) ---

pub const FLOOR_BASE: u32 = 0;
pub const FLOOR_END: u32 = 13;

pub const STAIRS_BASE: u32 = 14;
pub const STAIRS_END: u32 = 17;

pub const OBJ_DOOR_BASE: u32 = 36;
pub const OBJ_DOOR_WINDOWED_CLOSE: u32 = OBJ_DOOR_BASE; // 36
pub const OBJ_DOOR_WINDOWED_OPEN: u32 = OBJ_DOOR_BASE + 1; // 37
pub const OBJ_DOOR_CLOSE: u32 = OBJ_DOOR_BASE + 2; // 38
pub const OBJ_DOOR_OPEN: u32 = OBJ_DOOR_BASE + 3; // 39
pub const OBJ_DOOR_LOCKED_CLOSE: u32 = OBJ_DOOR_BASE + 4; // 40
pub const OBJ_DOOR_LOCKED_OPEN: u32 = OBJ_DOOR_BASE + 5; // 41
pub const OBJ_DOOR_NAMED_CLOSE: u32 = OBJ_DOOR_BASE + 6; // 42
pub const OBJ_DOOR_NAMED_OPEN: u32 = OBJ_DOOR_BASE + 7; // 43
pub const OBJ_WINDOW: u32 = OBJ_DOOR_BASE + 8; // 44

pub const OBJ_BASE: u32 = 54; // 3 * 18
pub const OBJ_PILLAR: u32 = 75; // OBJ_BASE + 21
pub const OBJ_END: u32 = OBJ_PILLAR;

pub const OBJ_MOVEABLE_BASE: u32 = 144; // 8 * 18
pub const OBJ_MOVEABLE_END: u32 = 148;

// --- SF 추리 데모 신규 1비트 타일 (Row 10: 180..=196) ---

pub const SF_CANISTER_RACK: u32 = 180; // 아르곤 폐 통 보관대
pub const SF_FILLING_CONSOLE: u32 = 181; // 아르곤 충전 콘솔
pub const SF_VERRN_BODY: u32 = 182; // 베른의 정지된 동체
pub const SF_DISSECTION_MIRROR: u32 = 183; // 해부용 반사경
pub const SF_WALL_CLOCK: u32 = 184; // 세슘 벽시계
pub const SF_EXHAUST_VENT: u32 = 185; // 배출 환기구
pub const SF_PIPE_VALVE: u32 = 186; // 기압 배관 밸브
pub const SF_RESONATOR: u32 = 187; // 금박 기억 공명기
pub const SF_RESERVOIR_CORE: u32 = 188; // 아르곤 대형 저장조
pub const SF_CRT_TERMINAL: u32 = 189; // 보안 CRT 단말
pub const SF_AIRLOCK_CLOSE: u32 = 190; // 봉인 격벽 에어락 (닫힘, 그림자 생성)
pub const SF_AIRLOCK_OPEN: u32 = 191; // 열린 격벽 에어락 (이동/시야 통과)
pub const SF_HATCH_CLOSE: u32 = 192; // 지하 해치 (닫힘, 시야 통과)
pub const SF_HATCH_OPEN: u32 = 193; // 지하 해치 (열림, 이동/시야 통과)
pub const SF_PIPE_FLOOR_H: u32 = 194; // 가로 기압 바닥 배관 (이동 가능)
pub const SF_GOLDLEAF_BENCH: u32 = 195; // 금박 작업대 (시야 통과)
pub const SF_PIPE_FLOOR_V: u32 = 196; // 세로 기압 바닥 배관 (이동 가능)

// --- 2400 A.D. 풍 사이버 도시 신규 1비트 타일 (Row 13: 234..=251) ---

pub const CITY_ROAD: u32 = 234; // 아스팔트 도로 (이동 가능)
pub const CITY_SIDEWALK: u32 = 235; // 도시 보도 블록 (이동 가능)
pub const CITY_SLIDEWALK_H: u32 = 236; // 가로 자동 이동 보도 (이동 가능)
pub const CITY_SLIDEWALK_V: u32 = 237; // 세로 자동 이동 보도 (이동 가능)
pub const CITY_GLASS_WALL: u32 = 238; // 고층 빌딩 유리 외벽 (그림자 생성)
pub const CITY_NEON_WALL: u32 = 239; // 상업 구역 네온 간판 벽 (그림자 생성)
pub const CITY_FENCE: u32 = 240; // 보안 철망 펜스 (시야 투과, 이동 불가)
pub const CITY_ELEVATOR_DOOR: u32 = 241; // 승강기 문 (그림자 생성, 조작 가능)
pub const CITY_ELEVATOR_FLOOR: u32 = 242; // 승강기 / 로비 바닥 (이동 가능)
pub const CITY_KIOSK: u32 = 243; // 거리 정보 키오스크 / 공중 회선 부스 (시야 투과)
pub const CITY_COUNTER: u32 = 244; // 술집 카운터 / 상점 진열대 (시야 투과)
pub const CITY_CLINIC_BED: u32 = 245; // 신경 시술 의자 / 접선 침대 (시야 투과)
pub const CITY_SERVER_RACK: u32 = 246; // 대형 광선 서버 랙 (시야 투과)
pub const CITY_SUBWAY_TRACK: u32 = 247; // 지하철 선로 바닥 (이동 가능)
pub const CITY_SEWER_GRATE: u32 = 248; // 하수 배수 격자 / 맨홀 (이동 가능)
pub const CITY_LAMPPOST: u32 = 249; // 가로등 / 구역 표지 기둥 (시야 투과)
pub const CITY_GATE_OPEN: u32 = 250; // 보안 검문 게이트 열림 (이동 가능)
pub const CITY_GATE_CLOSE: u32 = 251; // 보안 검문 게이트 닫힘 (시야 투과, 이동 불가)

// --- 속성 체크 함수 ---

/// 문/에어락처럼 열기/닫기 가능한 타일인지 확인
pub fn is_door_tile(tile_id: u32) -> bool {
    (OBJ_DOOR_BASE..=OBJ_DOOR_NAMED_OPEN).contains(&tile_id)
        || matches!(
            tile_id,
            SF_AIRLOCK_CLOSE | SF_AIRLOCK_OPEN | CITY_GATE_OPEN | CITY_GATE_CLOSE
        )
}

/// 신규 SF/도시 오브젝트(관찰/조사 가능, 시야 투과)인지 확인
pub fn is_sf_object_tile(tile_id: u32) -> bool {
    (SF_CANISTER_RACK..=SF_CRT_TERMINAL).contains(&tile_id)
        || matches!(
            tile_id,
            SF_HATCH_CLOSE
                | SF_HATCH_OPEN
                | SF_GOLDLEAF_BENCH
                | CITY_KIOSK
                | CITY_COUNTER
                | CITY_CLINIC_BED
                | CITY_SERVER_RACK
                | CITY_LAMPPOST
        )
}

/// 플레이어가 이동 가능한 타일인지 확인 (MOVEABLE_TILE_SET)
pub fn is_moveable_tile(tile_id: u32) -> bool {
    if (FLOOR_BASE..=FLOOR_END).contains(&tile_id) {
        return true;
    }
    if (STAIRS_BASE..=STAIRS_END).contains(&tile_id) {
        return true;
    }
    matches!(
        tile_id,
        OBJ_DOOR_OPEN
            | OBJ_DOOR_WINDOWED_OPEN
            | OBJ_DOOR_LOCKED_OPEN
            | OBJ_DOOR_NAMED_OPEN
            | SF_AIRLOCK_OPEN
            | SF_HATCH_OPEN
            | SF_PIPE_FLOOR_H
            | SF_PIPE_FLOOR_V
            | CITY_ROAD
            | CITY_SIDEWALK
            | CITY_SLIDEWALK_H
            | CITY_SLIDEWALK_V
            | CITY_ELEVATOR_FLOOR
            | CITY_SUBWAY_TRACK
            | CITY_SEWER_GRATE
            | CITY_GATE_OPEN
    )
}

/// 시야 및 빛이 통과 가능한 타일인지 확인 (TRANSMITABLE_TILE_SET)
/// 창문(OBJ_WINDOW) 및 바닥 가구/기기는 이동은 불가능하지만 시야는 통과한다.
/// 기둥(OBJ_PILLAR)이나 닫힌 에어락(SF_AIRLOCK_CLOSE)은 그림자를 생성한다.
pub fn is_transmittable_tile(tile_id: u32) -> bool {
    if is_moveable_tile(tile_id) {
        return true;
    }

    if matches!(
        tile_id,
        OBJ_WINDOW | OBJ_DOOR_WINDOWED_CLOSE | CITY_FENCE | CITY_GATE_CLOSE
    ) {
        return true;
    }

    // 오브젝트들 (바닥에 놓인 가구 등은 시야를 막지 않음; 단 75번 기둥은 시야를 가릴 수 있도록 예외 없이 원작 유지)
    if (OBJ_BASE..=OBJ_END).contains(&tile_id) {
        return true;
    }
    if (OBJ_MOVEABLE_BASE..=OBJ_MOVEABLE_END).contains(&tile_id) {
        return true;
    }
    // SF/도시 기기·작업대·해치 (단 SF_AIRLOCK_CLOSE=190, CITY_ELEVATOR_DOOR=241 은 불투명 격벽이므로 그림자 생성!)
    if is_sf_object_tile(tile_id) {
        return true;
    }

    false
}

/// 그림자를 생성하고 시야를 막는 타일인지 확인.
/// 그림자와 가시성 시스템이 서로 다른 타일 규칙을 갖지 않도록 투과성의 정확한 반대 의미로 정의한다.
pub fn casts_shadow(tile_id: u32) -> bool {
    !is_transmittable_tile(tile_id)
}

/// 자동으로 LOOK/관찰 대상이 되는 오브젝트인지 확인
pub fn is_lookable_tile(tile_id: u32) -> bool {
    if (OBJ_BASE..=OBJ_END).contains(&tile_id) {
        return true;
    }
    if matches!(
        tile_id,
        OBJ_DOOR_NAMED_CLOSE | SF_AIRLOCK_CLOSE | CITY_ELEVATOR_DOOR | CITY_GATE_CLOSE
    ) {
        return true;
    }
    if is_sf_object_tile(tile_id) {
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_casting_is_the_inverse_of_transmittability() {
        for tile_id in 0..=CITY_GATE_CLOSE {
            assert_eq!(
                casts_shadow(tile_id),
                !is_transmittable_tile(tile_id),
                "tile {tile_id} must use one consistent vision/shadow rule"
            );
        }
    }

    #[test]
    fn representative_walls_doors_and_windows_have_expected_shadow_behavior() {
        let opaque_tiles = [
            18,
            35,
            OBJ_DOOR_CLOSE,
            OBJ_DOOR_LOCKED_CLOSE,
            OBJ_DOOR_NAMED_CLOSE,
            SF_AIRLOCK_CLOSE,
        ];
        for tile_id in opaque_tiles {
            assert!(!is_transmittable_tile(tile_id));
            assert!(casts_shadow(tile_id));
        }

        let transparent_tiles = [
            OBJ_DOOR_WINDOWED_CLOSE,
            OBJ_DOOR_WINDOWED_OPEN,
            OBJ_DOOR_OPEN,
            OBJ_DOOR_LOCKED_OPEN,
            OBJ_DOOR_NAMED_OPEN,
            OBJ_WINDOW,
            SF_AIRLOCK_OPEN,
            SF_HATCH_CLOSE,
            SF_HATCH_OPEN,
            SF_VERRN_BODY,
            SF_DISSECTION_MIRROR,
            SF_PIPE_FLOOR_H,
            SF_PIPE_FLOOR_V,
        ];
        for tile_id in transparent_tiles {
            assert!(is_transmittable_tile(tile_id));
            assert!(!casts_shadow(tile_id));
        }
    }

    #[test]
    fn sf_airlock_and_hatch_moveability_rules() {
        assert!(!is_moveable_tile(SF_AIRLOCK_CLOSE));
        assert!(is_moveable_tile(SF_AIRLOCK_OPEN));
        assert!(!is_moveable_tile(SF_HATCH_CLOSE));
        assert!(is_moveable_tile(SF_HATCH_OPEN));
        assert!(is_moveable_tile(SF_PIPE_FLOOR_H));
        assert!(is_moveable_tile(SF_PIPE_FLOOR_V));
        assert!(!is_moveable_tile(SF_VERRN_BODY));
    }
}
