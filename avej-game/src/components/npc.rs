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

/// NPC 순찰/이동 상태 컴포넌트 (움직이는 안드로이드·보행 시민용)
#[derive(Component, Debug, Clone)]
pub struct NpcPatrol {
    /// 순찰 웨이포인트 타일 좌표 목록 (순환)
    pub waypoints: Vec<(u32, u32)>,
    /// 현재 목표 웨이포인트 인덱스
    pub current_target: usize,
    /// 한 타일 이동 간격(초)
    pub step_interval: f32,
    /// 누적 타이머
    pub elapsed: f32,
    /// 전자교란(EMP) 등으로 일시 정지된 남은 시간(초)
    pub stunned_secs: f32,
    /// 경비 안드로이드 여부 (교란 가능 대상)
    pub is_android: bool,
}

/// FACE_TABLE: char_type 0..20 → 아틀라스 열/행 계산용 face 인덱스
/// Row 5 = face 0..17, ..., Row 11 = face 108..125, Row 12 = face 126..143
pub const FACE_TABLE: [u32; 20] = [
    0, 3, 6, 9, 13, 18, 22, 26, // 0..7: 원작 캐릭터
    108, // 8: 정비공 마라 (tiles 198..200)
    111, // 9: 보안관 도란 (tiles 201..203)
    114, // 10: 0호기 기록자 솔 (tiles 204..206)
    117, // 11: 서기관 엘렌 (tiles 207..209)
    120, // 12: 은빛 안경 해결사 유리 (tiles 210..212)
    123, // 13: 순찰 안드로이드 MK-IV (tiles 213..215)
    126, // 14: 행정관 / 의뢰인 차 실장·한 계장 (tiles 216..218)
    129, // 15: 술집 주인 / 지하 정비반장 (tiles 219..221)
    132, // 16: 암시장 외과의 / 신경 연구원 (tiles 222..224)
    135, // 17: 밀수 상인 / 정보상 / 환영술사 (tiles 225..227)
    138, // 18: 선우 세화 / 시민 여성 / 연화 (tiles 228..230)
    141, // 19: 중장갑 경호 안드로이드 (tiles 231..233)
];

/// ANIME_TABLE: char_type별 애니메이션 문자열 ('A'=0, 'B'=1, 'C'=2, 'D'=3)
pub const ANIME_TABLE: [&[u8]; 20] = [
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
    b"AAAABAAACC", // 12: 유리 (안경 반사 + 눈/입 + 손목 칼날)
    b"ABCB",       // 13: 순찰 안드로이드 MK-IV (상단 순찰등 좌우 회전 + 스캐너)
    b"AAAABAAAC",  // 14: 행정관 / 차 실장·한 계장 (눈/입 + 단말 확인)
    b"AAABBAACA",  // 15: 술집 주인 / 정비반장 (의수 올리기 + 눈 깜박임)
    b"AAAABACC",   // 16: 암시장 외과의 / 연구원 (눈/입 + 진단기 조작)
    b"AAAABACC",   // 17: 페도라 정보상 / 상인 (눈/입 + 손짓)
    b"AAAABAAAC",  // 18: 세화 / 은지 (눈 깜박임 + 입 + 두 손 모으기)
    b"ABCB",       // 19: 중장갑 경호체 (집게 개폐 + 경보 포탑 점멸)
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
