//! NPC 컴포넌트 정의
//! 원본: TMapNPCDesc (charType, pos, name), TNonPlayer
//! 확장: char_type 8..11 (SF 추리 데모 신규 1비트 캐릭터: 마라/도란/솔/엘렌)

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
    /// 캐릭터 타입 (스프라이트 face 인덱스 결정, 원본 charType 0..7 + 데모 8..11)
    pub char_type: i32,
}

/// NPC 대화용 ID (원본 personalId, 0-based 배열 인덱스)
#[derive(Component, Debug, Clone, Copy)]
pub struct NpcId(pub u32);

/// NPC 타일 위치
#[derive(Component, Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct NpcTilePosition {
    pub x: u32,
    pub y: u32,
}

/// NPC 스프라이트 애니메이션 상태
#[derive(Component)]
pub struct NpcSpriteAnimation {
    /// 애니메이션 시퀀스 내 오프셋 (개체별로 다른 시작 위상)
    pub phase: u32,
}

/// FACE_TABLE: char_type 0..11 → 아틀라스 열/행 계산용 face 인덱스
/// Row 5 = face 0..17, ..., Row 11 = face 108..125 (tiles 198..209)
pub const FACE_TABLE: [u32; 12] = [
    0, 3, 6, 9, 13, 18, 22, 26,  // 0..7: 원작 캐릭터
    108, // 8: 정비공 마라 (tiles 198..200)
    111, // 9: 보안관 도란 (tiles 201..203)
    114, // 10: 0호기 기록자 솔 (tiles 204..206)
    117, // 11: 서기관 엘렌 (tiles 207..209)
];

/// ANIME_TABLE: char_type별 애니메이션 문자열 ('A'=0, 'B'=1, 'C'=2, 'D'=3)
pub const ANIME_TABLE: [&[u8]; 12] = [
    b"AAAABAAAAC", // 0
    b"AAAAAABAC",  // 1
    b"BBBAAAC",    // 2
    b"BBDBABCA",   // 3
    b"CCBCCA",     // 4
    b"AAAAAABBCD", // 5
    b"AAAAAABCCD", // 6
    b"AAAAABCBC",  // 7
    b"AAAABBAC",   // 8: 마라 (렌치 들기)
    b"AAAABBCCBB", // 9: 도란 (바이저 좌우 스캔)
    b"AABBCCBB",   // 10: 솔 (금박 공명 펄스)
    b"AAAAAABAC",  // 11: 엘렌 (기록 확인)
];

/// 문자 'A'~'D'를 addPattern 0~3으로 변환
#[inline]
fn char_to_add_pattern(c: u8) -> u8 {
    c.wrapping_sub(b'A').min(3)
}

/// char_type과 시간 틱으로 현재 addPattern 반환
#[inline]
pub fn add_pattern_from_anime_table(char_type: i32, time_plus_phase: u32) -> u8 {
    if !(0..FACE_TABLE.len() as i32).contains(&char_type) {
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

/// char_type으로 face 인덱스 반환
#[inline]
pub fn face_index_from_char_type(char_type: i32) -> u32 {
    if (0..FACE_TABLE.len() as i32).contains(&char_type) {
        FACE_TABLE[char_type as usize]
    } else {
        0
    }
}
