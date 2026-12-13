use bevy::prelude::*;

/// 포커스 타겟 컴포넌트
#[derive(Component)]
pub struct FocusTarget {
    pub tile_x: u32,
    pub tile_y: u32,
    pub focus_type: FocusType,
    pub label: String,
}

/// 포커스 타입
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FocusType {
    #[default]
    None,
    Look,   // Read 이벤트 / 관찰 대상
    Search, // Search 이벤트 / 조사 대상
    Talk,   // NPC 대화
    Action, // Action 이벤트
    Open,   // Open 이벤트 (문 열기 등)
}

/// 포커스 하이라이트 마커 (월드 공간 브래킷 + 16px 태그)
#[derive(Component)]
pub struct FocusHighlight;

/// 포커스 캐시 (타겟 변경 감지, 수동 모드 탐색, 후보 순환 상태)
#[derive(Resource, Default)]
pub struct FocusCache {
    pub last_target: Option<(u32, u32)>,
    pub focus_type: FocusType,
    pub event_id: Option<i32>,
    pub npc_id: Option<u32>,
    pub target_name: String,
    /// 사용자가 [Q] 보기 / [S] 찾기 / [W] 대화로 명시적으로 선택한 포커스 모드
    pub manual_mode: Option<FocusType>,
    /// 수동 모드 후보 중 현재 선택 인덱스
    pub cycle_offset: usize,
    /// 현재 수동 모드의 가시 후보 개수 (◀/▶ 활성화 판단용)
    pub candidate_count: usize,
    /// 플레이어 마지막 타일 위치 (이동 시 수동 포커스 해제용)
    pub last_player_tile: Option<(u32, u32)>,
}

impl FocusCache {
    /// 수동 포커스 해제
    pub fn clear_manual(&mut self) {
        self.manual_mode = None;
        self.cycle_offset = 0;
        self.candidate_count = 0;
        self.last_target = None;
    }

    /// 모드 버튼/키([Q]/[S]/[W]) 요청 처리: 같은 모드면 다음 후보로 순환, 다른 모드면 진입
    pub fn request_mode(&mut self, mode: FocusType) {
        if self.manual_mode == Some(mode) {
            self.cycle_offset = self.cycle_offset.wrapping_add(1);
        } else {
            self.manual_mode = Some(mode);
            self.cycle_offset = 0;
        }
        self.last_target = None;
    }

    /// [◀] / [▶] 후보 순환
    pub fn cycle_delta(&mut self, delta: isize) {
        let mode = self.manual_mode.unwrap_or(match self.focus_type {
            FocusType::Look | FocusType::Search | FocusType::Talk => self.focus_type,
            _ => FocusType::Look,
        });
        self.manual_mode = Some(mode);
        if self.candidate_count > 0 {
            let len = self.candidate_count as isize;
            let next = ((self.cycle_offset as isize + delta).rem_euclid(len)) as usize;
            self.cycle_offset = next;
        } else {
            self.cycle_offset = 0;
        }
        self.last_target = None;
    }
}

/// 원본 UConfig.pas LOOKABLE_OBJECT_NAME + SF 데모 타일 표시 이름
pub fn tile_display_name(tile_id: u32) -> &'static str {
    match tile_id {
        36 | 37 => "창문형 문",
        38..=43 => "문",
        44 => "관측 창문",
        54 => "화분",
        55 | 58 | 59 | 60 | 64 => "테이블",
        56 | 66 | 67 | 68 => "의자",
        57 => "보안 캐비닛",
        61 => "책상",
        62 => "침대",
        63 => "CRT 모니터",
        65 => "기록 서가",
        69 => "열린 상자",
        70 => "보관 상자",
        71 | 72 => "나무",
        73 | 74 => "제어 패널",
        75 => "기둥",
        180 => "폐 통 보관대",
        181 => "아르곤 충전 콘솔",
        182 => "베른의 동체",
        183 => "해부용 반사경",
        184 => "세슘 벽시계",
        185 => "배출 환기구",
        186 => "기압 배관 밸브",
        187 => "금박 기억 공명기",
        188 => "아르곤 저장조",
        189 => "보안 단말기",
        190 | 191 => "격벽 에어락",
        192 | 193 => "지하 해치",
        195 => "금박 작업대",
        240 => "보안 철망",
        241 => "승강기 문",
        243 => "거리 정보 키오스크",
        244 => "카운터",
        245 => "신경 시술대",
        246 => "광선 서버 랙",
        248 => "지하 배수 격자",
        249 => "구역 표지등",
        250 | 251 => "보안 검문 게이트",
        _ => "오브젝트",
    }
}
