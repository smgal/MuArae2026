//! NPC 컴포넌트 정의
//! 원본: TMapNPCDesc (charType, pos, name), TNonPlayer

use bevy::prelude::*;

/// 플레이어에서 NPC의 중심/양측으로 보낸 세 시선 중 도달한 ray 수입니다.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NpcLineOfSight {
    pub rays_reached: u8,
}

/// NPC 마커 컴포넌트
#[derive(Component, Debug, Clone)]
#[require(NpcLineOfSight)]
#[allow(dead_code)]
pub struct Npc {
    /// NPC 이름 (대화/표시용)
    pub name: String,
    /// 캐릭터 타입 (스프라이트 face 인덱스 결정, 원본 charType)
    pub char_type: i32,
}

/// NPC 대화용 ID (원본 personalId, 1-based. TalkData 맵별 분기용)
#[derive(Component, Debug, Clone, Copy)]
pub struct NpcId(pub u32);

/// NPC 타일 위치 (플레이어와 동일한 TilePosition 사용 가능하나, NPC 전용으로 구분)
#[derive(Component, Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct NpcTilePosition {
    pub x: u32,
    pub y: u32,
}

/// NPC 스프라이트 애니메이션 상태
/// 원본: addPattern = s_ApplyFaceAnime(refTime, m_ani_pattern, m_ani_pattern_inc)
/// 시간 기반으로 ANIME_TABLE에서 인덱스만 사용 (패턴 값은 테이블에서 매 프레임 계산)
#[derive(Component)]
pub struct NpcSpriteAnimation {
    /// 애니메이션 시퀀스 내 오프셋 (원본 m_ani_pattern_inc에 해당, 개체별로 다른 시작 위상)
    pub phase: u32,
}

/// 원본 FACE_TABLE: char_type 0..7 → 아틀라스 열/행 계산용 face 인덱스
pub const FACE_TABLE: [u32; 8] = [0, 3, 6, 9, 13, 18, 22, 26];

/// 원본 ANIME_TABLE (UPlayer.pas). char_type(face)별 애니메이션 문자열.
/// 'A'=0, 'B'=1, 'C'=2, 'D'=3 → addPattern. 인덱스는 (refTime+count) mod length (1-based는 제거하고 0-based로 저장)
pub const ANIME_TABLE: [&[u8]; 8] = [
    b"AAAABAAAAC", // 0: len 10
    b"AAAAAABAC",  // 1: len 9
    b"BBBAAAC",    // 2: len 7
    b"BBDBABCA",   // 3: len 8
    b"CCBCCA",     // 4: len 6
    b"AAAAAABBCD", // 5: len 10
    b"AAAAAABCCD", // 6: len 10
    b"AAAAABCBC",  // 7: len 9
];

/// 문자 'A'~'D'를 addPattern 0~3으로 변환
#[inline]
fn char_to_add_pattern(c: u8) -> u8 {
    c.wrapping_sub(b'A').min(3)
}

/// char_type과 시간 틱(원본 refTime+count에 해당)으로 현재 addPattern 반환 (원본 s_ApplyFaceAnime)
#[inline]
pub fn add_pattern_from_anime_table(char_type: i32, time_plus_phase: u32) -> u8 {
    if !(0..8).contains(&char_type) {
        return 0;
    }
    let seq = ANIME_TABLE[char_type as usize];
    let len = seq.len() as u32;
    if len == 0 {
        return 0;
    }
    let idx = (time_plus_phase % len) as usize;
    char_to_add_pattern(seq[idx])
}

/// char_type으로 face 인덱스 반환 (원본 s_GetFaceIndex)
#[inline]
pub fn face_index_from_char_type(char_type: i32) -> u32 {
    if (0..8).contains(&char_type) {
        FACE_TABLE[char_type as usize]
    } else {
        0
    }
}
