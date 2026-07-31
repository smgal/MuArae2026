#![allow(dead_code)]
//! 원작 UConfig.pas의 타일 속성 시스템 이식
//! 이동 가능 여부, 시야 통과 여부, 조사 가능 여부 등을 결정합니다.

pub const BLOCK_W_PITCH: u32 = 18; // Unused

// --- 타일 범위 정의 (UConfig.pas 기반) ---

pub const FLOOR_BASE: u32 = 0;
pub const FLOOR_END: u32 = 13;

pub const STAIRS_BASE: u32 = 14;
pub const STAIRS_END: u32 = 17;

pub const OBJ_DOOR_BASE: u32 = 36;
pub const OBJ_DOOR_WINDOWED_CLOSE: u32 = OBJ_DOOR_BASE + 0; // 36
pub const OBJ_DOOR_WINDOWED_OPEN: u32 = OBJ_DOOR_BASE + 1; // 37
pub const OBJ_DOOR_CLOSE: u32 = OBJ_DOOR_BASE + 2; // Unused
pub const OBJ_DOOR_OPEN: u32 = OBJ_DOOR_BASE + 3; // 39
pub const OBJ_DOOR_LOCKED_CLOSE: u32 = OBJ_DOOR_BASE + 4; // Unused
pub const OBJ_DOOR_LOCKED_OPEN: u32 = OBJ_DOOR_BASE + 5; // 41
pub const OBJ_DOOR_NAMED_CLOSE: u32 = OBJ_DOOR_BASE + 6; // Unused
pub const OBJ_DOOR_NAMED_OPEN: u32 = OBJ_DOOR_BASE + 7; // 43
pub const OBJ_WINDOW: u32 = OBJ_DOOR_BASE + 8; // 44 (8, 2 좌표)

pub const OBJ_BASE: u32 = 54; // 3 * 18
pub const OBJ_PILLAR: u32 = 75; // OBJ_BASE + 21
pub const OBJ_END: u32 = OBJ_PILLAR;

pub const OBJ_MOVEABLE_BASE: u32 = 144; // 8 * 18
pub const OBJ_MOVEABLE_END: u32 = 148;

// --- 속성 체크 함수 ---

/// 플레이어가 이동 가능한 타일인지 확인 (MOVEABLE_TILE_SET)
pub fn is_moveable_tile(tile_id: u32) -> bool {
    // [FLOOR_BASE..FLOOR_END]
    if (FLOOR_BASE..=FLOOR_END).contains(&tile_id) {
        return true;
    }
    // [STAIRS_BASE..STAIRS_END]
    if (STAIRS_BASE..=STAIRS_END).contains(&tile_id) {
        return true;
    }
    // 특정 열린 문 타일들
    matches!(
        tile_id,
        OBJ_DOOR_OPEN | OBJ_DOOR_WINDOWED_OPEN | OBJ_DOOR_LOCKED_OPEN | OBJ_DOOR_NAMED_OPEN
    )
}

/// 시야 및 빛이 통과 가능한 타일인지 확인 (TRANSMITABLE_TILE_SET)
/// 창문(OBJ_WINDOW) 등 이동은 불가능하지만 시야는 통과하는 타일 포함.
pub fn is_transmittable_tile(tile_id: u32) -> bool {
    // 이동 가능한 타일은 기본적으로 통과 가능
    if is_moveable_tile(tile_id) {
        return true;
    }

    // 이동은 안 되지만 시야는 통과하는 타일들
    if tile_id == OBJ_WINDOW {
        return true;
    }
    if tile_id == OBJ_DOOR_WINDOWED_CLOSE {
        return true;
    } // 창문형 문 (닫힘)

    // 오브젝트들 (바닥에 놓인 가구 등은 시야를 막지 않음)
    if (OBJ_BASE..=OBJ_END).contains(&tile_id) {
        return true;
    }
    if (OBJ_MOVEABLE_BASE..=OBJ_MOVEABLE_END).contains(&tile_id) {
        return true;
    }

    false
}

/// 그림자를 생성하고 시야를 막는 타일인지 확인.
///
/// 그림자와 가시성 시스템이 서로 다른 타일 규칙을 갖지 않도록 투과성의
/// 정확한 반대 의미로 정의합니다.
pub fn casts_shadow(tile_id: u32) -> bool {
    !is_transmittable_tile(tile_id)
}

/// 자동으로 LOOK 이벤트가 발생하는 오브젝트인지 확인 (LOOKABLE_OBJECT_SET)
#[allow(dead_code)]
pub fn is_lookable_tile(tile_id: u32) -> bool {
    if (OBJ_BASE..=OBJ_END).contains(&tile_id) {
        return true;
    }
    if tile_id == OBJ_DOOR_NAMED_CLOSE {
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_casting_is_the_inverse_of_transmittability() {
        for tile_id in 0..=OBJ_MOVEABLE_END {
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
        ];
        for tile_id in transparent_tiles {
            assert!(is_transmittable_tile(tile_id));
            assert!(!casts_shadow(tile_id));
        }
    }
}
