//! Map 100: 128×128 유기적 심리스 대도시 『백야항』 (2400 A.D. Surface Map 스타일)
//!
//! - 획일적인 정사각 격자를 완전히 폐기하고, 2400 A.D. 원작 표면 지도처럼
//!   십자형(선우 백탑·유리장터), U자형(제3 주거동·그랜드 호스텔), L자형(하층 여관·진료소·기업 오피스),
//!   T자형(도시 감찰청), 길쭉한 연립 상가(21×7), 비대칭 복합 공장(21×16), 소형 점포/주택/초소 등
//!   크기와 형태가 모두 다른 28종의 고유 건축물을 광장·안마당·대공원·항구 부두와 함께 배치한다.
//! - 남서쪽 백야항 부두에는 어두운 항만 수면(`　`)과 바다로 뻗은 3개의 부두 선착장을,
//!   남동쪽에는 곡선 산책로와 분수·카페가 어우러진 대규모 백야 대공원을,
//!   북서쪽에는 이중 검문 울타리와 기념 광장으로 둘러싸인 정부 요새 구역을 구성한다.

use crate::core::tiles::{is_moveable_tile, CITY_GATE_OPEN};
use crate::maps::city::builder::CityCanvas;
use crate::maps::city::common::*;
use crate::maps::city::handcrafted;
use crate::maps::MapScript;
use crate::resources::item_registry::city_items;
use crate::resources::{CityState, EventType, MapData};
use bevy::prelude::*;

pub const CITY_WIDTH: u32 = 128;
pub const CITY_HEIGHT: u32 = 128;

/// Map 100 ↔ 상층부(2F~10F) / 지하(B1~B2) 공유 좌표 상수 (단일 진실 원천)
pub mod coords {
    /// 게임 시작 위치: 빈민가 술집 '녹슨 닻' 정문 바로 남쪽 거리 (중앙 십자로에서 12칸!)
    pub const START_SPAWN: (u32, u32) = (50, 80);

    /// SW 하 박사의 불법 시술소 생체 스캔 단말
    pub const DR_HA_BIO_TERMINAL: (u32, u32) = (51, 84);

    /// SW 빈민가 폐기 하수 펌프장(43, 94) -> 지하 폐쇄선 B1 (Map 109)
    pub const SLUM_SEWER_GRATE: (u32, u32) = (49, 99);
    pub const SLUM_SEWER_RETURN: (u32, u32) = (49, 98);

    /// SE U자형 제3 주거동 1F(70, 70) -> 2F/3F (Map 103) & 지하 보일러 해치 -> B1 (Map 109)
    pub const RES_STAIR_UP: (u32, u32) = (89, 75);
    pub const RES_STAIR_RETURN: (u32, u32) = (88, 75);
    pub const RES_BOILER_HATCH: (u32, u32) = (89, 80);
    pub const RES_BOILER_RETURN: (u32, u32) = (88, 80);

    /// NE U자형 그랜드 호스텔 1F(98, 45) -> 5F 차 실장 스위트룸 (Map 104)
    pub const HOSTEL_ELEVATOR: (u32, u32) = (108, 46);
    pub const HOSTEL_ELEVATOR_RETURN: (u32, u32) = (108, 47);

    /// NE 요새형 중앙 정보보관소 1F(70, 24) -> 4F 냉각 서고 (Map 105)
    pub const ARCHIVE_ELEVATOR: (u32, u32) = (79, 25);
    pub const ARCHIVE_STAIR_UP: (u32, u32) = (89, 25);
    pub const ARCHIVE_RETURN: (u32, u32) = (88, 25);

    /// NW 정부 구역 비밀 환기 맨홀 <-> 지하 폐쇄선 B1 (Map 109)
    pub const GOV_SECRET_MANHOLE: (u32, u32) = (55, 55);
    pub const GOV_SECRET_RETURN: (u32, u32) = (54, 55);

    /// NW T자형 도시 감찰청 1F(10, 38) -> 2F 수사기록실 / 3F 한 계장 (Map 106)
    pub const AUDIT_STAIR_UP: (u32, u32) = (23, 39);
    pub const AUDIT_STAIR_RETURN: (u32, u32) = (22, 39);

    /// NW 십자형 선우 백탑 1F(34, 34) -> 2F~10F (Map 112..=120)
    pub const SPIRE_ELEVATOR_L: (u32, u32) = (42, 35);
    pub const SPIRE_ELEVATOR_R: (u32, u32) = (43, 35);
    pub const SPIRE_ELEVATOR_RETURN: (u32, u32) = (42, 36);
    pub const SPIRE_STAIR_UP: (u32, u32) = (49, 36);
    pub const SPIRE_STAIR_RETURN: (u32, u32) = (48, 36);

    /// NW 정부 구역 보안 검문 게이트 (남쪽 2칸 + 동쪽 2칸)
    pub const GOV_GATES: [(u32, u32); 4] = [(44, 58), (45, 58), (58, 42), (58, 43)];
}

/// Map 100 핵심 NPC 인덱스 (on_talk 분기와 1:1 보장)
mod npc_ids {
    pub const PARK_BARKEEP: i32 = 0;
    pub const YURI_SLUM: i32 = 1;
    pub const DR_HA: i32 = 2;
    pub const DOHOON: i32 = 3;
    pub const DOCK_WORKER: i32 = 4;
    pub const SCRAP_TECH: i32 = 5;
    pub const CARETAKER_JUNG: i32 = 6;
    pub const RES_TENANT: i32 = 7;
    pub const PARK_CITIZEN: i32 = 8;
    pub const OLD_CHOI: i32 = 9;
    pub const JAEHYUK: i32 = 10;
    pub const MINSU_BROKER: i32 = 11;
    pub const SHOP_CLERK: i32 = 12;
    pub const HOSTEL_CONCIERGE: i32 = 13;
    pub const ARCHIVE_CLERK: i32 = 14;
    pub const SPIRE_RECEPTION: i32 = 15;
    pub const AUDIT_DROID: i32 = 16;
    pub const ARCHIVE_DROID: i32 = 17;
    pub const PLAZA_DROID: i32 = 18;
    pub const DOCK_DROID: i32 = 19;
    pub const RES_DROID: i32 = 20;
    pub const COMM_DROID: i32 = 21;
    pub const GOV_DROID_1: i32 = 22;
    pub const GOV_DROID_2: i32 = 23;
    // 24..=27: 구역 외곽 순찰기, 28..: 거리·부두·공원 시민
}

#[derive(Clone, Copy)]
enum DistrictKind {
    Slum,
    Residential,
    Commercial,
    Government,
}

impl DistrictKind {
    fn title(self) -> &'static str {
        match self {
            DistrictKind::Slum => "빈민 거주 구역",
            DistrictKind::Residential => "일반 거주 구역",
            DistrictKind::Commercial => "상업 구역",
            DistrictKind::Government => "정부 구역",
        }
    }

    fn terminal_base(self) -> i32 {
        match self {
            DistrictKind::Slum => 1000,
            DistrictKind::Residential => 1020,
            DistrictKind::Commercial => 1040,
            DistrictKind::Government => 1060,
        }
    }
}

pub struct CityOverworldMap;

/// 128×128 유기적 심리스 대도시 『백야항』 빌드
pub fn build_city_overworld_canvas(gov_gate_open: bool) -> CityCanvas {
    let mut c = CityCanvas::new(100, CITY_WIDTH, CITY_HEIGHT, '・');

    // 1. 외곽 방벽 (2칸 두께) & 4개 구역 기본 Zone
    c.stroke_rect(0, 0, 127, 127, '▦');
    c.stroke_rect(1, 1, 126, 126, '▦');
    // 도시 외곽 모서리 깎아내기 (단조로운 사각 테두리 탈피 — 2400 A.D. 감성)
    c.fill_rect(0, 0, 4, 4, '　');
    c.fill_rect(123, 0, 127, 4, '　');
    c.fill_rect(123, 123, 127, 127, '　');
    c.hline(4, 5, 4, '▦');
    c.vline(4, 2, 4, '▦');
    c.hline(2, 4, 4, '▦');
    c.vline(123, 2, 4, '▦');
    c.hline(123, 125, 4, '▦');
    c.vline(123, 123, 125, '▦');
    c.hline(123, 125, 123, '▦');

    c.add_zone(2, 68, 60, 125, "빈민 거주 구역 — 백야항 부두 하층가", "빈민 거주 구역");
    c.add_zone(68, 68, 125, 125, "일반 거주 구역 — 백야 주거 지구", "일반 거주 구역");
    c.add_zone(68, 2, 125, 60, "상업 구역 — 광선 상가 대로", "상업 구역");
    c.add_zone(2, 2, 58, 58, "정부 구역 — 백색 행정 요새구", "정부 구역");
    c.add_zone(59, 59, 68, 68, "백야항 — 중앙 십자로 광장", "중앙 대로");

    // 2. 중앙 고속 십자 대로 + 구역별 유기적 보조 도로
    build_organic_road_network(&mut c);

    // 3. SW 항만 수면(`　`) & 3개의 돌출 부두 선착장 + 화물 야적장
    build_sw_harbor_and_piers(&mut c);

    // 4. SE 대규모 유기적 백야 대공원 & 남동 커뮤니티 광장
    build_se_central_park_and_plaza(&mut c);

    // 5. NW 정부 구역 이중 검문 울타리 + 선우 백탑 기념 광장 + NE 상업 분수 광장
    build_plazas_and_citadel_perimeter(&mut c, gov_gate_open);

    // 6. 4개 구역 28종 고유 건축물 정밀 배치 & 내부 인터랙티브 이벤트 자동/수동 배선
    let mut read_seq = [1000i32, 1020, 1040, 1060];
    let mut search_seq: i32 = 2000;
    let mut action_seq: i32 = 3000;

    place_sw_buildings(&mut c, &mut read_seq, &mut search_seq, &mut action_seq);
    place_se_buildings(&mut c, &mut read_seq, &mut search_seq, &mut action_seq);
    place_ne_buildings(&mut c, &mut read_seq, &mut search_seq, &mut action_seq);
    place_nw_buildings(&mut c, &mut read_seq, &mut search_seq, &mut action_seq);

    // 7. 핵심 스토리 NPC 24명 + 외곽 순찰기 4기 + 거리/부두/공원 시민 10명 배치
    populate_all_city_npcs(&mut c);

    c
}

/// 중앙 십자 고속 슬라이드워크(≫/∧) + 구역별 비대칭 보조 도로
fn build_organic_road_network(c: &mut CityCanvas) {
    // 중앙 남북 간선도로 (x = 61..=66)
    c.fill_rect(61, 2, 66, 125, '・');
    c.vline(63, 2, 125, '＝');
    c.vline(64, 2, 125, '＝');
    c.vline(62, 4, 123, '∧');
    c.vline(65, 4, 123, '∧');

    // 중앙 동서 간선도로 (y = 61..=66)
    c.fill_rect(2, 61, 125, 66, '・');
    c.hline(2, 125, 63, '＝');
    c.hline(2, 125, 64, '＝');
    c.hline(4, 123, 62, '≫');
    c.hline(4, 123, 65, '≫');

    // 구역별 보조 차선 (단조로운 등간격 격자 대신 실제 동선에만 유기적 연결!)
    // SW 부두 진입로
    c.hline(9, 60, 80, '＝');
    c.hline(9, 60, 92, '＝');
    c.vline(23, 68, 92, '＝');
    c.vline(43, 68, 92, '＝');
    // SE 주거·공원 순환로
    c.hline(67, 124, 84, '＝');
    c.hline(67, 124, 114, '＝');
    c.vline(93, 68, 84, '＝');
    c.vline(108, 84, 123, '＝');
    // NE 상업 광선로
    c.hline(67, 124, 40, '＝');
    c.hline(67, 124, 21, '＝');
    c.vline(94, 4, 60, '＝');
    // NW 행정 요새 대로
    c.vline(29, 5, 57, '＝');
    c.hline(5, 57, 18, '＝');
    c.hline(5, 57, 32, '＝');
    c.hline(5, 57, 53, '＝');

    // 중앙 십자로 광장 (59..=68, 59..=68)
    c.fill_rect(59, 59, 68, 68, '回');
    for &(kx, ky) in &[(59, 59), (68, 59), (59, 68), (68, 68)] {
        c.set(kx, ky, '☎');
        c.add_event_labeled(kx, ky, EventType::Read, 1, 0, "백야항 중앙 구역 안내 단말");
    }

    // 빈민가 시작점 안내판 (술집 정문 옆, 순찰로 회피)
    c.set(57, 79, '☎');
    c.add_event_labeled(57, 79, EventType::Read, 2, 0, "빈민가 부두 구역 안내판");

    // 대로변 가로등 (문·교차로·순찰로 완전 회피)
    for &y in &[12, 28, 48, 76, 98, 118] {
        c.set(61, y, '燈');
        c.set(66, y, '燈');
    }
    for &x in &[16, 36, 52, 76, 96, 116] {
        c.set(x, 61, '燈');
        c.set(x, 66, '燈');
    }
}

/// SW 남서 항만 수면(`　`) + 방파제 + 바다로 뻗은 3개의 돌출 부두 선착장
fn build_sw_harbor_and_piers(c: &mut CityCanvas) {
    // 어두운 항만 수면 (전체 지도 F10에서 뚜렷한 해안선 실루엣 형성!)
    c.fill_rect(0, 114, 59, 127, '　');
    c.fill_rect(0, 86, 7, 127, '　');
    c.fill_rect(0, 108, 9, 127, '　');

    // 해안 방파제 벽 & 난간(`井`: 시야 투과, 바다 추락 방지!)
    c.hline(2, 8, 85, '井');
    c.vline(8, 86, 108, '井');
    c.vline(9, 108, 113, '井');
    c.hline(9, 59, 113, '井');
    c.vline(59, 113, 126, '▦');

    // 제1 부두 (서부 하역 선착장: 난간 13..=18, 통행 데크 14..=17, y=113..=124)
    c.fill_rect(13, 114, 18, 125, '井');
    c.fill_rect(14, 113, 17, 124, '回');
    c.set(14, 123, '燈');
    c.set(17, 118, 'ⅹ');
    c.set(17, 119, 'Ⅹ');
    c.add_event_labeled(17, 119, EventType::Search, 2090, 0, "제1 부두 밀수 화물 상자");
    c.add_zone(13, 113, 18, 125, "백야항 — 제1 하역 부두", "빈민 거주 구역");

    // 제2 부두 (중앙 화물 선착장: 난간 27..=32, 통행 데크 28..=31, y=113..=125)
    c.fill_rect(27, 114, 32, 126, '井');
    c.fill_rect(28, 113, 31, 125, '回');
    c.set(28, 120, 'ⅹ');
    c.set(31, 122, '燈');
    c.set(29, 124, '■');
    c.add_event_labeled(29, 124, EventType::Read, 1004, 0, "제2 부두 선박 입항 단말");
    c.add_zone(27, 113, 32, 126, "백야항 — 제2 중앙 화물 부두", "빈민 거주 구역");

    // 제3 부두 (동부 세관·어선 선착장: 난간 44..=49, 통행 데크 45..=48, y=113..=123)
    c.fill_rect(44, 114, 49, 124, '井');
    c.fill_rect(45, 113, 48, 123, '回');
    c.set(45, 122, '燈');
    c.set(48, 119, 'п');
    c.set(48, 122, 'Ⅹ');
    c.add_event_labeled(48, 122, EventType::Search, 2091, 0, "제3 부두 비상 정비 상자");
    c.add_zone(44, 113, 49, 124, "백야항 — 제3 세관 선착장", "빈민 거주 구역");

    // 구 부두 야외 컨테이너 하역 마당 (x=35..=40, y=96..=108 — 순찰로 x=33, x=42 완전 회피!)
    c.fill_rect(35, 96, 40, 108, '回');
    c.set(36, 98, 'ⅹ');
    c.set(37, 98, 'Ⅹ');
    c.add_event_labeled(37, 98, EventType::Search, 2092, 0, "부두 야적장 화물 컨테이너");
    c.set(39, 102, 'ⅹ');
    c.set(39, 103, 'ⅹ');
    c.set(36, 106, 'п');
    c.set(39, 106, '燈');
    c.add_zone(34, 95, 41, 109, "구 부두 — 야외 컨테이너 야적장", "빈민 거주 구역");
}

/// SE 남동 대규모 유기적 백야 대공원 (`70..=105, 86..=112`) + 남동 커뮤니티 광장
fn build_se_central_park_and_plaza(c: &mut CityCanvas) {
    // 계단식 유기적 잔디 윤곽 (사각형이 아닌 자연스러운 굴곡!)
    c.fill_rect(72, 87, 103, 111, '▒');
    c.fill_rect(70, 91, 105, 107, '▒');
    c.fill_rect(76, 86, 98, 112, '▒');

    // 공원을 가로지르는 십자·대각선 산책로 (`・`)
    c.fill_rect(86, 86, 88, 112, '・');
    c.fill_rect(70, 99, 105, 101, '・');
    // 호수/분수 외곽 원형 순환 산책로
    c.stroke_rect(81, 94, 93, 106, '・');

    // 중앙 백야 분수 광장 (84..=90, 97..=103)
    c.fill_rect(84, 97, 90, 103, '回');
    c.set(87, 100, '☆');
    c.add_event_labeled(87, 100, EventType::Read, 33, 0, "백야 대공원 중앙 분수 기념 명판");

    // 산책로 변 벤치 & 수목 (자연스러운 비대칭 클러스터)
    for &(tx, ty, ch) in &[
        (73, 89, '♣'),
        (75, 92, '♠'),
        (78, 88, '♣'),
        (72, 95, '♣'),
        (74, 104, '♠'),
        (77, 108, '♣'),
        (73, 109, '♣'),
        (82, 89, '♠'),
        (83, 91, 'п'),
        (91, 89, '♣'),
        (93, 92, '♠'),
        (96, 104, '♣'),
        (99, 107, '♠'),
        (102, 105, '♣'),
        (92, 109, '♣'),
        (96, 110, '♠'),
        (82, 109, 'п'),
        (84, 98, '燈'),
        (90, 98, '燈'),
        (84, 102, '燈'),
        (90, 102, '燈'),
        (79, 98, 'п'),
        (95, 102, 'п'),
    ] {
        c.set(tx, ty, ch);
    }

    c.add_zone(70, 86, 105, 112, "일반 거주 구역 — 백야 중앙 대공원", "일반 거주 구역");

    // 남동 커뮤니티 광장 (90..=106, 116..=123)
    c.fill_rect(90, 116, 106, 123, '回');
    c.set(98, 119, '☆');
    c.add_event_labeled(98, 119, EventType::Action, 3090, 0, "주거 지구 설립 기념비");
    c.set(92, 117, '♣');
    c.set(104, 117, '♣');
    c.set(92, 122, 'п');
    c.set(104, 122, 'п');
    c.set(98, 122, '☎');
    c.add_event_labeled(98, 122, EventType::Read, 1024, 0, "주거 지구 커뮤니티 안내 단말");
    c.add_zone(90, 116, 106, 123, "일반 거주 구역 — 남동 커뮤니티 광장", "일반 거주 구역");
}

/// NW 정부 구역 이중 검문 울타리 + 백탑 기념 광장 + NE 상업 분수 광장
fn build_plazas_and_citadel_perimeter(c: &mut CityCanvas, gov_gate_open: bool) {
    // ── NW 정부 구역 보안 철망 울타리(`井`) & 검문 게이트(`檢`/`通`) & 비밀 맨홀(`網`) ──
    c.hline(2, 58, 58, '井');
    c.vline(58, 2, 58, '井');
    let gate_ch = if gov_gate_open { '通' } else { '檢' };
    for &(gx, gy) in &coords::GOV_GATES {
        c.set(gx, gy, gate_ch);
        if !gov_gate_open {
            c.add_event_labeled(gx, gy, EventType::Open, 50, 0, "정부 구역 보안 검문 게이트");
        }
    }
    c.set(coords::GOV_SECRET_MANHOLE.0, coords::GOV_SECRET_MANHOLE.1, '網');
    c.add_event_labeled(
        coords::GOV_SECRET_MANHOLE.0,
        coords::GOV_SECRET_MANHOLE.1,
        EventType::Action,
        51,
        0,
        "정부 구역 환기 맨홀 (↓ 지하 폐쇄선)",
    );

    // ── NW 선우 백탑 북측 의전 기념 광장 (34..=53, 19..=30) ──
    c.fill_rect(34, 19, 53, 30, '回');
    c.set(44, 24, '☆');
    c.add_event_labeled(44, 24, EventType::Action, 3091, 0, "백야항 창건 중앙 오벨리스크");
    for &(px, py, ch) in &[
        (36, 20, '▲'),
        (51, 20, '▲'),
        (36, 28, '▲'),
        (51, 28, '▲'),
        (39, 22, '♠'),
        (48, 22, '♠'),
        (39, 27, '♠'),
        (48, 27, '♠'),
        (42, 20, '燈'),
        (46, 20, '燈'),
    ] {
        c.set(px, py, ch);
    }
    c.add_zone(34, 19, 53, 30, "정부 구역 — 백야 의전 기념 광장", "정부 구역");

    // ── NW 선우 백탑 대리석 기단 앞마당 (32..=56, 33..=51) ──
    c.fill_rect(32, 33, 56, 51, '回');

    // ── NE 기업 오피스 남측 네온 반사 광장 (100..=118, 24..=30) ──
    c.fill_rect(100, 24, 118, 30, '回');
    c.set(109, 27, '☆');
    c.add_event_labeled(109, 27, EventType::Read, 1044, 0, "상업 지구 광선 조형물 안내");
    c.set(102, 25, '♣');
    c.set(116, 25, '♣');
    c.set(102, 29, '燈');
    c.set(116, 29, '燈');
    c.set(106, 29, 'п');
    c.set(112, 29, 'п');
    c.add_zone(100, 24, 118, 30, "상업 구역 — 광선 반사 광장", "상업 구역");
}

/// 비랜드마크/보조 건물 내부의 단말(`■`/`☎`), 보관함(`◆`/`◇`/`Ⅹ`), 장치(`⊕`/`★`)에
/// 자동으로 풍부한 동네 이벤트를 배선한다 (이미 이벤트가 등록된 좌표는 덮어쓰지 않음).
#[allow(clippy::too_many_arguments)]
fn wire_building_events(
    c: &mut CityCanvas,
    bx: u32,
    by: u32,
    blueprint: &[&str],
    district: DistrictKind,
    zone_name: &str,
    read_seq: &mut [i32; 4],
    search_seq: &mut i32,
    action_seq: &mut i32,
) {
    let h = blueprint.len() as u32;
    let w = blueprint[0].chars().count() as u32;
    c.stamp(bx, by, blueprint);
    c.add_zone(bx, by, bx + w - 1, by + h - 1, zone_name, district.title());

    let d_idx = match district {
        DistrictKind::Slum => 0,
        DistrictKind::Residential => 1,
        DistrictKind::Commercial => 2,
        DistrictKind::Government => 3,
    };

    let mut reads_here = 0;
    let mut searches_here = 0;
    let mut actions_here = 0;

    for (ry, row) in blueprint.iter().enumerate() {
        for (rx, ch) in row.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            let wx = bx + rx as u32;
            let wy = by + ry as u32;
            if c.events.iter().any(|e| e.pos == (wx, wy)) {
                continue;
            }
            // 도달 가능한 인접 바닥 확인
            let has_adj_floor = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                let nx = wx as i32 + dx;
                let ny = wy as i32 + dy;
                nx >= 0
                    && ny >= 0
                    && nx < CITY_WIDTH as i32
                    && ny < CITY_HEIGHT as i32
                    && is_moveable_tile(c.get(nx as u32, ny as u32))
            });
            if !has_adj_floor {
                continue;
            }

            match ch {
                '■' | '☎' if reads_here < 2 => {
                    let id = read_seq[d_idx];
                    read_seq[d_idx] += 1;
                    if read_seq[d_idx] >= district.terminal_base() + 20 {
                        read_seq[d_idx] = district.terminal_base();
                    }
                    c.add_event_labeled(wx, wy, EventType::Read, id, 0, format!("{zone_name} — 구역 단말"));
                    reads_here += 1;
                }
                '◆' | '◇' | 'Ⅹ' if searches_here < 2 => {
                    let id = *search_seq;
                    *search_seq += 1;
                    c.add_event_labeled(wx, wy, EventType::Search, id, 0, format!("{zone_name} — 보관함/서랍"));
                    searches_here += 1;
                }
                '⊕' | '★' if actions_here < 1 => {
                    let id = *action_seq;
                    *action_seq += 1;
                    c.add_event_labeled(wx, wy, EventType::Action, id, 0, format!("{zone_name} — 현장 장치"));
                    actions_here += 1;
                }
                _ => {}
            }
        }
    }
}

/// SW 빈민 거주 구역 10개 고유 건축물 배치
fn place_sw_buildings(
    c: &mut CityCanvas,
    read_seq: &mut [i32; 4],
    search_seq: &mut i32,
    action_seq: &mut i32,
) {
    // SW-1. 술집 '녹슨 닻' 1F (13×9) at (44, 70)
    c.stamp(44, 70, handcrafted::BLDG_SLUM_BAR);
    c.add_zone(44, 70, 56, 78, "빈민가 · 술집 '녹슨 닻'", "빈민 거주 구역");
    c.add_event_labeled(45, 71, EventType::Read, 10, 0, "녹슨 닻 주사선 단말기");
    c.add_event_labeled(47, 71, EventType::Search, 11, 0, "녹슨 닻 구인·수배 게시판");
    c.add_event_labeled(51, 77, EventType::Read, 10, 0, "녹슨 닻 홀 단말기");

    // SW-2. L자형 하층 여관 '회색 갈매기' 1F (15×11) at (26, 69)
    c.stamp(26, 69, handcrafted::BLDG_SLUM_INN);
    c.add_zone(26, 69, 40, 79, "빈민가 · 하층 여관 '회색 갈매기'", "빈민 거주 구역");
    c.add_event_labeled(37, 70, EventType::Search, 12, 0, "104호 연화의 낡은 책상");
    c.add_event_labeled(38, 70, EventType::Search, 13, 0, "104호 금 간 거울");
    wire_building_events(
        c,
        26,
        69,
        handcrafted::BLDG_SLUM_INN,
        DistrictKind::Slum,
        "빈민가 · 하층 여관 '회색 갈매기'",
        read_seq,
        search_seq,
        action_seq,
    );

    // SW-3. 하 박사의 불법 시술소 1F (11×8) at (46, 83)
    c.stamp(46, 83, handcrafted::BLDG_DR_HA_CLINIC);
    c.add_zone(46, 83, 56, 90, "빈민가 · 하 박사의 불법 시술소", "빈민 거주 구역");
    c.add_event_labeled(47, 84, EventType::Read, 14, 0, "군용 광학 시술 의자");
    c.add_event_labeled(
        coords::DR_HA_BIO_TERMINAL.0,
        coords::DR_HA_BIO_TERMINAL.1,
        EventType::Action,
        15,
        0,
        "생체 신경 스캔 단말",
    );

    // SW-4. 골목 전당포 & 쪽방 (9×8) at (34, 83)
    wire_building_events(
        c,
        34,
        83,
        handcrafted::BLDG_SLUM_PAWN,
        DistrictKind::Slum,
        "빈민가 · 골목 전당포",
        read_seq,
        search_seq,
        action_seq,
    );

    // SW-5. 초소형 국수/노점 키오스크 (7×6) at (24, 84)
    wire_building_events(
        c,
        24,
        84,
        handcrafted::BLDG_TINY_NOODLE,
        DistrictKind::Slum,
        "빈민가 · 부두 심야 국수집",
        read_seq,
        search_seq,
        action_seq,
    );

    // SW-6. 비대칭 복합 구 부두 중공업 공장 (21×16) at (11, 93)
    c.stamp(11, 93, handcrafted::BLDG_DOCK_FACTORY_COMPLEX);
    c.add_zone(11, 93, 31, 108, "빈민가 · 구 부두 중공업 공장", "빈민 거주 구역");
    c.add_event_labeled(24, 94, EventType::Read, 16, 0, "공장장실 전력 로그 단말");
    wire_building_events(
        c,
        11,
        93,
        handcrafted::BLDG_DOCK_FACTORY_COMPLEX,
        DistrictKind::Slum,
        "빈민가 · 구 부두 중공업 공장",
        read_seq,
        search_seq,
        action_seq,
    );

    // SW-7. 폐기 하수 펌프장 (13×9) at (43, 94)
    c.stamp(43, 94, handcrafted::BLDG_SEWER_PUMP);
    c.add_zone(43, 94, 55, 102, "빈민가 · 폐기 하수 펌프장", "빈민 거주 구역");
    c.add_event_labeled(
        coords::SLUM_SEWER_GRATE.0,
        coords::SLUM_SEWER_GRATE.1,
        EventType::Action,
        20,
        0,
        "지하 폐쇄선 배수 격자 (↓ B1)",
    );
    wire_building_events(
        c,
        43,
        94,
        handcrafted::BLDG_SEWER_PUMP,
        DistrictKind::Slum,
        "빈민가 · 폐기 하수 펌프장",
        read_seq,
        search_seq,
        action_seq,
    );

    // SW-8. 부두 세관 초소 (8×6) at (47, 105)
    wire_building_events(
        c,
        47,
        105,
        handcrafted::BLDG_DOCK_CUSTOMS,
        DistrictKind::Slum,
        "백야항 · 부두 세관 초소",
        read_seq,
        search_seq,
        action_seq,
    );

    // SW-9. 서부 해안 판자촌 연립 (11×9) at (11, 70)
    wire_building_events(
        c,
        11,
        70,
        handcrafted::BLDG_SLUM_SHANTY,
        DistrictKind::Slum,
        "빈민가 · 서부 해안 판자촌",
        read_seq,
        search_seq,
        action_seq,
    );

    // SW-10. 암시장 부품 정비소 (11×8) at (11, 82)
    wire_building_events(
        c,
        11,
        82,
        handcrafted::BLDG_SCRAP_WORKSHOP,
        DistrictKind::Slum,
        "빈민가 · 암시장 부품 정비소",
        read_seq,
        search_seq,
        action_seq,
    );
}

/// SE 일반 거주 구역 8개 고유 건축물 배치
fn place_se_buildings(
    c: &mut CityCanvas,
    read_seq: &mut [i32; 4],
    search_seq: &mut i32,
    action_seq: &mut i32,
) {
    // SE-1. U자형 제3 주거동 1F (21×13) at (70, 70)
    c.stamp(70, 70, handcrafted::BLDG_RES_BLDG3_U);
    c.add_zone(70, 70, 90, 82, "일반 거주 구역 · 제3 주거동 1F", "일반 거주 구역");
    c.add_event_labeled(76, 72, EventType::Read, 30, 0, "제3 주거동 출입부 단말");
    c.add_event_labeled(
        coords::RES_STAIR_UP.0,
        coords::RES_STAIR_UP.1,
        EventType::On,
        31,
        0,
        "제3 주거동 2F·3F 계단 (↑)",
    );
    c.add_event_labeled(
        coords::RES_BOILER_HATCH.0,
        coords::RES_BOILER_HATCH.1,
        EventType::Action,
        32,
        0,
        "지하 보일러실 해치 (↓ 지하 폐쇄선)",
    );
    wire_building_events(
        c,
        70,
        70,
        handcrafted::BLDG_RES_BLDG3_U,
        DistrictKind::Residential,
        "일반 거주 구역 · 제3 주거동 1F",
        read_seq,
        search_seq,
        action_seq,
    );

    // SE-2. L자형 구역 보건 진료소 & 주민 도서실 (17×12) at (95, 70)
    wire_building_events(
        c,
        95,
        70,
        handcrafted::BLDG_RES_CLINIC_LIB_L,
        DistrictKind::Residential,
        "주거 구역 · 보건 진료소·도서실",
        read_seq,
        search_seq,
        action_seq,
    );

    // SE-3. 제4 주거동 1F (13×11) at (110, 84)
    wire_building_events(
        c,
        110,
        84,
        handcrafted::BLDG_RES_BLDG4,
        DistrictKind::Residential,
        "일반 거주 구역 · 제4 주거동 1F",
        read_seq,
        search_seq,
        action_seq,
    );

    // SE-4. 대공원 북동쪽 작은 카페 키오스크 (7×6) at (97, 89)
    wire_building_events(
        c,
        97,
        89,
        handcrafted::BLDG_PARK_CAFE,
        DistrictKind::Residential,
        "백야 대공원 · 유리 온실 카페",
        read_seq,
        search_seq,
        action_seq,
    );

    // SE-5. 단독 개인 주택들 (크기·위치 다양화)
    wire_building_events(
        c,
        115,
        71,
        handcrafted::BLDG_COZY_HOUSE_A,
        DistrictKind::Residential,
        "주거 구역 · 동부 연립 주택 1호",
        read_seq,
        search_seq,
        action_seq,
    );
    wire_building_events(
        c,
        111,
        98,
        handcrafted::BLDG_COZY_HOUSE_B,
        DistrictKind::Residential,
        "주거 구역 · 정원 단독 주택",
        read_seq,
        search_seq,
        action_seq,
    );
    wire_building_events(
        c,
        113,
        110,
        handcrafted::BLDG_COZY_HOUSE_A,
        DistrictKind::Residential,
        "주거 구역 · 남동 골목 주택",
        read_seq,
        search_seq,
        action_seq,
    );

    // SE-7. 남부 급수·배전 관리동 (15×8) at (71, 115)
    wire_building_events(
        c,
        71,
        115,
        handcrafted::BLDG_SE_UTILITY,
        DistrictKind::Residential,
        "주거 구역 · 남부 급수·배전 관리동",
        read_seq,
        search_seq,
        action_seq,
    );
}

/// NE 상업 구역 6개 고유 건축물 배치
fn place_ne_buildings(
    c: &mut CityCanvas,
    read_seq: &mut [i32; 4],
    search_seq: &mut i32,
    action_seq: &mut i32,
) {
    // NE-1. 계단식 십자형 유리장터 아케이드 1F (21×15) at (70, 43)
    c.stamp(70, 43, handcrafted::BLDG_ARCADE_CROSS);
    c.add_zone(70, 43, 90, 57, "상업 구역 · 유리장터 아케이드 1F", "상업 구역");
    c.add_event_labeled(80, 50, EventType::Read, 40, 0, "유리장터 아케이드 중앙 안내기");
    c.add_event_labeled(76, 44, EventType::Search, 41, 0, "최 영감의 구식 전자 부품 선반");
    wire_building_events(
        c,
        70,
        43,
        handcrafted::BLDG_ARCADE_CROSS,
        DistrictKind::Commercial,
        "상업 구역 · 유리장터 아케이드 1F",
        read_seq,
        search_seq,
        action_seq,
    );

    // NE-2. U자형 그랜드 호스텔 1F (21×13) at (98, 45)
    c.stamp(98, 45, handcrafted::BLDG_GRAND_HOSTEL_U);
    c.add_zone(98, 45, 118, 57, "상업 구역 · 그랜드 호스텔 1F 로비", "상업 구역");
    c.add_event_labeled(
        coords::HOSTEL_ELEVATOR.0,
        coords::HOSTEL_ELEVATOR.1,
        EventType::Action,
        42,
        0,
        "5F VIP 스위트룸 직통 승강기 (↑)",
    );
    wire_building_events(
        c,
        98,
        45,
        handcrafted::BLDG_GRAND_HOSTEL_U,
        DistrictKind::Commercial,
        "상업 구역 · 그랜드 호스텔 1F 로비",
        read_seq,
        search_seq,
        action_seq,
    );

    // NE-3. 요새형 중앙 정보보관소 1F (21×13) at (70, 24)
    c.stamp(70, 24, handcrafted::BLDG_ARCHIVE_FORTRESS);
    c.add_zone(70, 24, 90, 36, "상업 구역 · 중앙 정보보관소 1F", "상업 구역");
    c.add_event_labeled(76, 34, EventType::Read, 45, 0, "정보보관소 압류 목록 단말");
    c.add_event_labeled(
        coords::ARCHIVE_ELEVATOR.0,
        coords::ARCHIVE_ELEVATOR.1,
        EventType::Action,
        46,
        0,
        "4F 냉각 서고 승강기 (↑)",
    );
    c.add_event_labeled(
        coords::ARCHIVE_STAIR_UP.0,
        coords::ARCHIVE_STAIR_UP.1,
        EventType::On,
        46,
        0,
        "4F 냉각 서고 비상 계단 (↑)",
    );
    wire_building_events(
        c,
        70,
        24,
        handcrafted::BLDG_ARCHIVE_FORTRESS,
        DistrictKind::Commercial,
        "상업 구역 · 중앙 정보보관소 1F",
        read_seq,
        search_seq,
        action_seq,
    );

    // NE-4. 길쭉한 네온 상가 연립 Strip-Mall (21×7) at (98, 32)
    wire_building_events(
        c,
        98,
        32,
        handcrafted::BLDG_NEON_STRIP_MALL,
        DistrictKind::Commercial,
        "상업 구역 · 네온 상가 연립",
        read_seq,
        search_seq,
        action_seq,
    );

    // NE-5. L자형 기업 오피스 타워 1F (17×12) at (102, 11)
    wire_building_events(
        c,
        102,
        11,
        handcrafted::BLDG_CORP_TOWER_L,
        DistrictKind::Commercial,
        "상업 구역 · 광선 기업 오피스",
        read_seq,
        search_seq,
        action_seq,
    );

    // NE-6. 북부 자동 물류 창고 (15×9) at (72, 9)
    wire_building_events(
        c,
        72,
        9,
        handcrafted::BLDG_NE_WAREHOUSE,
        DistrictKind::Commercial,
        "상업 구역 · 북부 자동 물류 창고",
        read_seq,
        search_seq,
        action_seq,
    );
}

/// NW 정부 구역 5개 고유 건축물 배치
fn place_nw_buildings(
    c: &mut CityCanvas,
    read_seq: &mut [i32; 4],
    search_seq: &mut i32,
    action_seq: &mut i32,
) {
    // NW-1. 계단식 십자형 선우 백탑 1F 대강당 로비 (21×17) at (34, 34)
    c.stamp(34, 34, handcrafted::BLDG_SUNWOO_SPIRE_CROSS);
    c.add_zone(34, 34, 54, 50, "선우 백탑 1F — 대강당 로비", "정부 구역");
    c.add_event_labeled(40, 35, EventType::Read, 55, 0, "선우 백탑 층별 안내 단말 (1~10F)");
    c.add_event_labeled(45, 35, EventType::Read, 56, 0, "선우 합동 사옥 출입 기록");
    c.add_event_labeled(
        coords::SPIRE_ELEVATOR_L.0,
        coords::SPIRE_ELEVATOR_L.1,
        EventType::Action,
        57,
        0,
        "선우 백탑 고속 승강기 (↑ 상층부)",
    );
    c.add_event_labeled(
        coords::SPIRE_ELEVATOR_R.0,
        coords::SPIRE_ELEVATOR_R.1,
        EventType::Action,
        57,
        0,
        "선우 백탑 고속 승강기 (↑ 상층부)",
    );
    c.add_event_labeled(
        coords::SPIRE_STAIR_UP.0,
        coords::SPIRE_STAIR_UP.1,
        EventType::On,
        58,
        0,
        "선우 백탑 비상 계단 (↑ 2F)",
    );

    // NW-2. T자형 도시 감찰청 1F (17×13) at (10, 38)
    c.stamp(10, 38, handcrafted::BLDG_AUDIT_OFFICE_T);
    c.add_zone(10, 38, 26, 50, "정부 구역 · 도시 감찰청 1F", "정부 구역");
    c.add_event_labeled(11, 45, EventType::Read, 60, 0, "도시 감찰법령 안내 단말");
    c.add_event_labeled(
        coords::AUDIT_STAIR_UP.0,
        coords::AUDIT_STAIR_UP.1,
        EventType::On,
        61,
        0,
        "도시 감찰청 2F·3F 계단 (↑)",
    );
    wire_building_events(
        c,
        10,
        38,
        handcrafted::BLDG_AUDIT_OFFICE_T,
        DistrictKind::Government,
        "정부 구역 · 도시 감찰청 1F",
        read_seq,
        search_seq,
        action_seq,
    );

    // NW-3. 행정 중앙 발전·제어소 (15×9) at (10, 9)
    wire_building_events(
        c,
        10,
        9,
        handcrafted::BLDG_GOV_POWER,
        DistrictKind::Government,
        "정부 구역 · 행정 중앙 발전·제어소",
        read_seq,
        search_seq,
        action_seq,
    );

    // NW-4. 순찰기 정비 격납고 (13×9) at (11, 24)
    wire_building_events(
        c,
        11,
        24,
        handcrafted::BLDG_GOV_HANGAR,
        DistrictKind::Government,
        "정부 구역 · 순찰기 정비 격납고",
        read_seq,
        search_seq,
        action_seq,
    );

    // NW-5. 정부 문서 보관 별관 (15×8) at (37, 8)
    wire_building_events(
        c,
        37,
        8,
        handcrafted::BLDG_GOV_ARCHIVE,
        DistrictKind::Government,
        "정부 구역 · 문서 보관 별관",
        read_seq,
        search_seq,
        action_seq,
    );
}

/// 핵심 스토리 NPC 24명 + 구역 외곽 순찰기 4기 + 거리/부두/공원 시민 10명 배치
fn populate_all_city_npcs(c: &mut CityCanvas) {
    // ── 핵심 NPC 24명 (npc_ids 0..=23과 1:1 일치) ──
    assert_eq!(c.add_npc(50, 72, 15, "박 노인"), npc_ids::PARK_BARKEEP);
    assert_eq!(c.add_npc(54, 72, 12, "은빛 안경 유리"), npc_ids::YURI_SLUM);
    assert_eq!(c.add_npc(49, 85, 16, "하 박사"), npc_ids::DR_HA);
    assert_eq!(
        c.add_patrol_npc(
            43,
            82,
            17,
            "수금원 도훈",
            vec![(43, 82), (43, 92), (44, 92), (44, 82)],
            1.25,
            false,
        ),
        npc_ids::DOHOON
    );
    assert_eq!(c.add_npc(17, 98, 15, "공장 정비공 박 씨"), npc_ids::DOCK_WORKER);
    assert_eq!(c.add_npc(14, 86, 16, "암시장 기술자"), npc_ids::SCRAP_TECH);
    assert_eq!(c.add_npc(80, 72, 15, "관리인 정 씨"), npc_ids::CARETAKER_JUNG);
    assert_eq!(c.add_npc(116, 89, 18, "제4 주거동 주민"), npc_ids::RES_TENANT);
    assert_eq!(c.add_npc(85, 100, 17, "산책 중인 주민"), npc_ids::PARK_CITIZEN);
    assert_eq!(c.add_npc(76, 46, 17, "최 영감"), npc_ids::OLD_CHOI);
    assert_eq!(c.add_npc(84, 46, 5, "환영 예술가 재혁"), npc_ids::JAEHYUK);
    assert_eq!(c.add_npc(76, 54, 16, "정보상 민수"), npc_ids::MINSU_BROKER);
    assert_eq!(c.add_npc(84, 54, 14, "부품점 점원"), npc_ids::SHOP_CLERK);
    assert_eq!(c.add_npc(108, 49, 14, "호스텔 지배인"), npc_ids::HOSTEL_CONCIERGE);
    assert_eq!(c.add_npc(80, 34, 14, "보관소 안내원"), npc_ids::ARCHIVE_CLERK);
    assert_eq!(c.add_npc(44, 42, 14, "백탑 로비 안내원"), npc_ids::SPIRE_RECEPTION);
    assert_eq!(c.add_npc(18, 46, 19, "감찰청 경비기계"), npc_ids::AUDIT_DROID);

    // ── 핵심 순찰 안드로이드 (비인간형 2400 A.D. 로봇, 17..=23) ──
    assert_eq!(
        c.add_patrol_npc(
            75,
            26,
            13,
            "보관소 1F 경비기계",
            vec![(75, 26), (85, 26), (85, 28), (75, 28)],
            0.9,
            true,
        ),
        npc_ids::ARCHIVE_DROID
    );
    assert_eq!(
        c.add_patrol_npc(
            61,
            60,
            13,
            "중앙 광장 순찰기 MK-IV",
            vec![(61, 60), (66, 60), (66, 67), (61, 67)],
            0.95,
            true,
        ),
        npc_ids::PLAZA_DROID
    );
    assert_eq!(
        c.add_patrol_npc(
            33,
            92,
            13,
            "부두 순찰기 MK-IV",
            vec![(33, 92), (42, 92), (42, 111), (33, 111)],
            0.95,
            true,
        ),
        npc_ids::DOCK_DROID
    );
    assert_eq!(
        c.add_patrol_npc(
            70,
            84,
            13,
            "구역 순찰기 MK-IV",
            vec![(70, 84), (107, 84), (107, 85), (70, 85)],
            0.95,
            true,
        ),
        npc_ids::RES_DROID
    );
    assert_eq!(
        c.add_patrol_npc(
            92,
            40,
            13,
            "상업 순찰기 MK-IV",
            vec![(92, 40), (96, 40), (96, 58), (92, 58)],
            0.9,
            true,
        ),
        npc_ids::COMM_DROID
    );
    assert_eq!(
        c.add_patrol_npc(
            28,
            34,
            19,
            "행정순찰기 01",
            vec![(28, 34), (31, 34), (31, 53), (28, 53)],
            0.85,
            true,
        ),
        npc_ids::GOV_DROID_1
    );
    assert_eq!(
        c.add_patrol_npc(
            27,
            18,
            19,
            "행정순찰기 02",
            vec![(27, 18), (55, 18), (55, 31), (27, 31)],
            0.85,
            true,
        ),
        npc_ids::GOV_DROID_2
    );

    // ── 외곽 순찰기 4기 (ID 24..=27) ──
    let outer_droids: &[(&str, i32, Vec<(u32, u32)>)] = &[
        ("항만 부두 순찰기", 13, vec![(11, 91), (31, 91), (31, 92), (11, 92)]),
        (
            "대공원 외곽 순찰기",
            13,
            vec![(68, 113), (108, 113), (108, 88), (107, 88), (107, 114), (68, 114)],
        ),
        ("북동 업무 순찰기", 13, vec![(70, 20), (96, 20), (96, 22), (70, 22)]),
        ("북서 외곽 순찰기", 19, vec![(6, 20), (26, 20), (26, 22), (6, 22)]),
    ];
    for (name, char_type, wps) in outer_droids {
        let start = wps[0];
        c.add_patrol_npc(start.0, start.1, *char_type, *name, wps.clone(), 0.95, true);
    }

    // ── 부두·공원·광장·거리 시민 10명 (ID 28..=37, 모든 순찰로 완전 회피!) ──
    let citizens: &[((u32, u32), i32, &str)] = &[
        ((15, 117), 15, "제1 부두 하역 인부"),
        ((30, 118), 16, "화물선 선원"),
        ((46, 118), 17, "부두 낚시꾼"),
        ((24, 79), 18, "골목 국수 손님"),
        ((87, 94), 17, "백야 대공원 산책객"),
        ((96, 119), 18, "커뮤니티 광장 주민"),
        ((109, 25), 14, "상업 지구 회사원"),
        ((109, 41), 18, "네온 상가 쇼핑객"),
        ((42, 24), 14, "행정 감사관"),
        ((26, 12), 16, "전력망 점검원"),
    ];
    for &((x, y), char_type, name) in citizens {
        c.add_npc(x, y, char_type, name);
    }
}

/// 동네 단말기(1000..=1199) 구역별 풍부한 시티 뉴스·로그
fn neighborhood_terminal_message(ev_id: i32) -> &'static str {
    const SLUM_MSGS: &[&str] = &[
        "부두 주사선 게시판: '야간 배급 전력 15% 감축. 남쪽 하수 펌프장 인근 무단 출입 금지.'",
        "하층 구인 메모: '구 부두 공장 터빈 야간 정비 인원 모집. 수금원 도훈에게 선불 문의 금지.'",
        "익명 회선 조각: '요즘 선우 백탑 꼭대기에서 새벽마다 이상한 백색 전파가 흘러내린다더군.'",
        "부두 화물 로그: '제2 중앙 화물 부두 — 선우 합동 상업 지구행 광학 컨테이너 12기 통관 완료.'",
        "암시장 소식지: '순찰기 MK-IV가 골목을 돌 때는 정면 돌파하지 말고 유리장터 최 영감의 전자교란기를 구하라.'",
    ];
    const RES_MSGS: &[&str] = &[
        "주거 구역 안내: '제3 주거동 3층 옥상 통신 중계기 무단 접속 적발 시 통행 권한 정지.'",
        "시민 공지: '중앙 대로 고속 슬라이드워크(≫/∧) 정기 점검 완료 — 정상 1.65배속 운행 중.'",
        "동네 게시판: '선우 백탑 4층 연구동에 다니던 202호 오빠 소식 아시는 분? — 은지.'",
        "보건 진료소 안내: '신경 접선 후유증 무료 상담. 단, 미등록 불법 시술 흔적은 감찰국에 자동 보고됨.'",
        "주거 관리 로그: '야간 순찰기 MK-IV가 백야 대공원 외곽을 순환 중입니다. 통금 시간을 지켜 주세요.'",
    ];
    const COMM_MSGS: &[&str] = &[
        "상업 시세 단말: '선우 합동 주가 사상 최고치 경신 / 중앙 정보보관소 냉각 서고 보안 등급 상향.'",
        "유리장터 광고: '최 영감 골동품·전자점 — 구세대 회선 장비 및 특수 교란 장치 취급!'",
        "그랜드 호스텔 안내: '5층 VIP 스위트룸은 초대 카드 소지자 전용 직통 승강기로만 입장 가능합니다.'",
        "정보보관소 공지: '압류 기록체 열람은 4층 냉각 서고에서만 가능하며 경비기계가 상시 순찰합니다.'",
        "네온 상가 소문: '환영 예술가 재혁이 선우 백탑 8층 가문 화랑 초청장을 받았다던데...'",
    ];
    const GOV_MSGS: &[&str] = &[
        "도시 감찰법 공고: '자율 연산 지능의 무단 결합 시도는 최고 중범죄로 즉각 봉인 집행.'",
        "행정 전력망 로그: '선우 백탑 9층 관제실 전력 소비량이 최근 사흘간 340% 급증.'",
        "순찰기 격납고 보고: '행정순찰기 외곽 경비 배치 완료. 단거리 EMP 펄스에 취약 주의.'",
        "감찰국 내부 메모: '작전명 백색 침묵 관련 기밀 기록은 도시 감찰청 2층 수사 기록실에 봉인됨.'",
        "정부 구역 경보: '지하 폐쇄선 환기 맨홀을 통한 무단 잠입 사례 보고 — 보안 점검 요망.'",
    ];

    let rel = (ev_id - 1000).max(0) as usize;
    match rel / 20 {
        0 => SLUM_MSGS[rel % SLUM_MSGS.len()],
        1 => RES_MSGS[rel % RES_MSGS.len()],
        2 => COMM_MSGS[rel % COMM_MSGS.len()],
        _ => GOV_MSGS[rel % GOV_MSGS.len()],
    }
}

/// 동네 수색 보관함/상자/서가(2000..=2999) — 1회성 크레딧·메모·단서 발견!
fn handle_neighborhood_search(world: &mut World, ev_id: i32) {
    let flag_id = 2000 + (ev_id - 2000);
    if get_flag(world, flag_id) {
        log_narration(world, "이미 샅샅이 뒤져 본 자리다. 쓸 만한 것은 더 이상 남아 있지 않다.");
        return;
    }
    set_flag(world, flag_id, true);

    let idx = (ev_id - 2000).max(0) as usize;
    match idx % 6 {
        0 => {
            add_credits(world, 20);
            log_event(world, "> [수색 발견] 서랍 구석에 숨겨둔 소액 크레딧 칩 +20 Cr을 챙겼다!");
        }
        1 => {
            add_credits(world, 15);
            log_event(world, "> [수색 발견] 화물 틈새에서 떨어져 있던 +15 Cr 토큰을 회수했다.");
        }
        2 => {
            log_narration(
                world,
                "구겨진 작업 메모를 발견했다: '지하 폐쇄선의 오 반장은 빈민가 하수 펌프장과 제3 주거동 보일러실 양쪽으로 통로를 열어 두었다.'",
            );
            discover_kw(world, "오 반장");
        }
        3 => {
            log_narration(
                world,
                "낡은 영수증 뒷면에 적힌 낙서: '유리장터 최 영감 가게에서 80 Cr만 내면 순찰기를 멈추는 전자교란기를 구할 수 있다.'",
            );
            discover_kw(world, "전자교란기");
        }
        4 => {
            add_credits(world, 25);
            log_event(world, "> [수색 발견] 비상 정비함 안쪽에서 미수령 급여 칩 +25 Cr을 발견했다!");
        }
        _ => {
            log_narration(
                world,
                "선우 합동 사내 소식지 조각: '백탑 10층의 상속녀 세화는 10년째 바깥으로 나오지 않았다. 오직 9층 관제실 회선만 그녀와 연결되어 있다.'",
            );
            discover_kw(world, "세화");
        }
    }
}

/// 동네 장치/밸브/작업대(3000..=3099) 인터랙션
fn neighborhood_action_message(ev_id: i32) -> &'static str {
    const MSGS: &[&str] = &[
        "> 배관 밸브를 돌려 압력을 확인했다. 차가운 증기가 슈욱 빠지며 구역 계기판이 안정되었다.",
        "> 현장 정비 작업대의 단색 오실로스코프가 일정한 주사선 파형을 그리고 있다.",
        "> 장치 진단 로그: '백야항 중앙 광선망 동기화율 99.8% — 선우 백탑 9층에서 주기적 핑 감지.'",
        "> 오래된 기념비 표면을 닦아냈다. '단색의 빛 아래서도 도시는 잠들지 않는다.'",
    ];
    let rel = (ev_id - 3000).max(0) as usize;
    MSGS[rel % MSGS.len()]
}

impl MapScript for CityOverworldMap {
    fn on_load(&mut self, world: &mut World) {
        let gov_gate_open = get_flag(world, city_flags::GOV_GATE_OPENED);
        let canvas = build_city_overworld_canvas(gov_gate_open);
        canvas.apply_to_world(world, "백야항 — 심리스 시가지", coords::START_SPAWN);
        set_district(world, "빈민 거주 구역");
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        // 구역·부두·광장 인터랙티브 이벤트 대역 분기
        if event_type == EventType::Read && (1000..2000).contains(&event_id) {
            log_narration(world, neighborhood_terminal_message(event_id));
            return;
        }
        if event_type == EventType::Search && (2000..3000).contains(&event_id) {
            handle_neighborhood_search(world, event_id);
            return;
        }
        if event_type == EventType::Action && (3000..4000).contains(&event_id) {
            log_event(world, neighborhood_action_message(event_id));
            return;
        }

        match (event_type, event_id) {
            // ── 안내 단말 ──
            (EventType::Read, 1) => {
                log_narration(
                    world,
                    "『백야항 중앙 안내』 북서(NW): 정부 요새·감찰청·선우 백탑(1~10F) / 북동(NE): 유리장터·그랜드 호스텔·중앙 정보보관소 / 남서(SW): 빈민가·술집 '녹슨 닻'·하층 여관·공장·항구 부두 / 남동(SE): 제3·4 주거동·백야 대공원. 슬라이드워크(≫/∧) 고속 이동 가능. [F10] 전체 지도.",
                );
            }
            (EventType::Read, 2) => {
                log_narration(
                    world,
                    "빈민가 안내판: 바로 북쪽 — 술집 '녹슨 닻' / 바로 남쪽 — 하 박사 시술소 / 서쪽 — 하층 여관 104호 & 구 부두 공장 / 남쪽 끝 — 1·2·3부두 선착장 / 동쪽 — 중앙 십자로.",
                );
            }

            // ── SW 빈민가 핵심 랜드마크 이벤트 ──
            (EventType::Read, 10) => {
                log_narration(
                    world,
                    "녹슨 닻의 흑백 CRT 단말에 해상 기상과 통금 경보가 흘러간다: '선우 합동 주가 최고치 경신 / 행정 중앙구 야간 검문 강화.'",
                );
            }
            (EventType::Search, 11) => {
                log_narration(
                    world,
                    "게시판 구석에 구겨진 쪽지가 꽂혀 있다: '서쪽 하층 여관 104호 밀린 방세 정산 요망 — 연화.'",
                );
                discover_kw(world, "하층 여관");
            }
            (EventType::Search, 12) => {
                set_flag(world, city_flags::FOUND_YEONHWA_CLUES, true);
                if give_item(world, city_items::YEONHWA_MEMO) {
                    log_narration(
                        world,
                        "104호 서랍 바닥에 테이프로 붙어 있던 카트리지를 발견했다. 연화의 마지막 음성 기록이다. [Z]로 손에 들고 [A]로 재생해 보자.",
                    );
                    discover_kw(world, "몽상");
                    discover_kw(world, "암호 파편");
                } else {
                    log_narration(world, "연화의 책상은 이미 샅샅이 확인했다.");
                }
            }
            (EventType::Search, 13) => {
                set_flag(world, city_flags::FOUND_YEONHWA_CLUES, true);
                if give_item(world, city_items::CIPHER_SHARD) {
                    log_narration(
                        world,
                        "금 간 거울 프레임 뒤쪽에서 차갑게 빛나는 광학 {암호 파편}을 꺼냈다! 선우 가문의 문양이 미세하게 각인되어 있다.",
                    );
                    discover_kw(world, "선우 가문");
                    discover_kw(world, "암호 파편");
                } else {
                    log_narration(world, "거울 뒤 빈 틈새만 남아 있다.");
                }
            }
            (EventType::Read, 14) => {
                log_narration(
                    world,
                    "낡은 광학 시술 의자. 며칠 전 차 실장의 의뢰를 받은 직후, 서진이 여기서 군용 신경 복구 시술을 받았다.",
                );
            }
            (EventType::Action, 15) => {
                set_flag(world, city_flags::NERVE_SEAL_KNOWN, true);
                log_event(
                    world,
                    "> [생체 스캔 결과] 시신경 접합부 100% 복구 / 주의: 미등록 '시한 신경 제어봉인' 감지!",
                );
                log_monolog(
                    world,
                    "뭐라고? 내 신경을 고쳐 주면서 동시에 시한 제어봉인을 심어 놓았단 말인가... 차 실장, 나를 목줄에 묶어 둘 셈이었군. 선우 백탑 4층 연구동에 해제 코드가 있을지도 모른다.",
                );
                discover_kw(world, "신경 봉인");
            }
            (EventType::Read, 16) => {
                log_narration(
                    world,
                    "구 부두 공장 전력 로그: '동쪽 폐기 하수 펌프장 지하로 미승인 전력 유출 지속 — 옛 폐쇄 지하철 선로에 누군가 거점을 세운 듯함.'",
                );
            }
            (EventType::Action, 20) => {
                log_event(world, "> 하수 펌프장의 철제 격자를 열고 지하 폐쇄선 B1으로 내려갔다.");
                warp_to(world, 109, (5, 14));
            }

            // ── SE 일반 거주 구역 핵심 이벤트 ──
            (EventType::Read, 30) => {
                log_narration(
                    world,
                    "제3 주거동 출입부: '202호 은지 — 최근 감찰국 방문 조사 2회 기록. 오빠(선우 백탑 4층 신경공학 연구원) 3주째 미귀가.'",
                );
            }
            (EventType::On, 31) => {
                log_event(world, "> 계단을 올라 제3 주거동 2층 주민층(은지 방)·3층 통신 옥상으로 향했다.");
                warp_to(world, 103, (11, 7));
            }
            (EventType::Action, 32) => {
                if has_item(world, city_items::BOILER_KEY) {
                    log_event(
                        world,
                        "> [보일러실 열쇠]로 지하 해치를 열고 폐쇄 지하철 환승역(B1)으로 내려갔다.",
                    );
                    warp_to(world, 109, (22, 14));
                } else {
                    log_event(
                        world,
                        "> 지하 보일러실 해치가 잠겨 있다. 1층 관리인 정 씨나 2층 은지에게 열쇠를 물어보자.",
                    );
                }
            }
            (EventType::Read, 33) => {
                log_narration(
                    world,
                    "백야 대공원 분수 명판: '선우 합동 기증 — 시민의 평온한 밤을 위하여.' 물줄기 대신 차가운 단색 LED만 반짝인다.",
                );
            }

            // ── NE 상업 구역 핵심 이벤트 ──
            (EventType::Read, 40) => {
                log_narration(
                    world,
                    "유리장터 아케이드 안내: '북서 — 최 영감 전자·골동품점 / 북동 — 환영 소극장(재혁) / 남서 — 네온 카페(민수) / 남동 — 광학 부품점.' 동쪽 광장 너머는 그랜드 호스텔(5F 스위트룸).",
                );
            }
            (EventType::Search, 41) => {
                log_narration(
                    world,
                    "먼지 쌓인 선반 위에 구식 광학 센서와 안드로이드 제어기 부품이 가득하다. 최 영감에게 {전자교란기}에 대해 물어보자.",
                );
                discover_kw(world, "전자교란기");
            }
            (EventType::Action, 42) => {
                if has_item(world, city_items::HOSTEL_PASS) {
                    log_event(
                        world,
                        "> [호스텔 5층 카드] 인증 — 고속 승강기가 그랜드 호스텔 5층 스위트룸으로 올라갔다.",
                    );
                    warp_to(world, 104, (25, 6));
                } else {
                    log_event(
                        world,
                        "> 5층 스위트룸 직통 승강기가 잠겨 있다. 빈민가 술집 '녹슨 닻' 안쪽 부스의 {유리}에게 카드를 받아야 한다.",
                    );
                }
            }
            (EventType::Read, 45) => {
                log_narration(
                    world,
                    "보관 목록: '슬롯 #K-09 — 구세대 회선 잠수부 강 선생의 읽기 전용 잔향 기록체 (4층 냉각 서고 압류 보관 중).'",
                );
            }
            (EventType::Action, 46) | (EventType::On, 46) => {
                log_event(world, "> 중앙 정보보관소 4층 냉각 서고로 올라갔다.");
                log_monolog(
                    world,
                    "냉기가 감도는 서고 안을 순찰 안드로이드가 지키고 있다. 그림자에 숨거나 전자교란기·보안 단말을 활용하자.",
                );
                warp_to(world, 105, (11, 5));
            }

            // ── NW 정부 구역 검문 & 핵심 이벤트 ──
            (EventType::Open, 50) => {
                if get_flag(world, city_flags::GOV_GATE_OPENED) {
                    log_event(world, "> 정부 구역 보안 검문 게이트는 이미 개방되어 있다.");
                    return;
                }
                if has_item(world, city_items::GOV_PASS) {
                    set_flag(world, city_flags::GOV_GATE_OPENED, true);
                    for &(gx, gy) in &coords::GOV_GATES {
                        MapData::set_tile_and_update_sprite(world, gx, gy, CITY_GATE_OPEN);
                    }
                    log_event(
                        world,
                        "> [행정구역 통행증] 인증 완료! 정부 구역 남쪽·동쪽 보안 검문 게이트가 모두 개방되었다.",
                    );
                } else {
                    log_event(
                        world,
                        "> [출입 통제] 정부 구역 검문 게이트다. 상업 구역 그랜드 호스텔 5층 {차 실장}의 {행정구역 통행증}을 받거나, 남쪽 하수 펌프장의 지하 폐쇄선으로 우회해야 한다.",
                    );
                }
            }
            (EventType::Action, 51) => {
                log_event(world, "> 정부 구역 환기 맨홀 사다리를 타고 지하 폐쇄선 B1으로 내려갔다.");
                warp_to(world, 109, (5, 2));
            }
            (EventType::Read, 55) => {
                log_narration(
                    world,
                    "선우 백탑 층별 안내: '1F 대강당 로비 · 2F 외주 접수 · 3F 광선 분배 · 4F 신경공학 연구 · 5F 실내 정원 · 6F 가문 서고 · 7F 자동 경비 · 8F 화랑 · 9F 중앙 관제 · 10F 최상층 펜트하우스.'",
                );
            }
            (EventType::Read, 56) => {
                log_narration(
                    world,
                    "사옥 출입 로그: '최근 10층 출입 기록 없음. 다만 매일 새벽 03:00에 9층 관제실과 10층 사이 내부 회선 트래픽이 급증함.'",
                );
            }
            (EventType::Action, 57) => {
                let max_floor = world.resource::<CityState>().max_spire_floor;
                let dest_floor = if max_floor >= 10 {
                    10
                } else if max_floor >= 7 {
                    7
                } else if max_floor >= 5 {
                    5
                } else if max_floor >= 4 {
                    4
                } else {
                    2
                };
                log_event(
                    world,
                    format!(
                        "> [선우 백탑 고속 승강기] 1F 로비 → {}F 직통 상승! (비상 계단으로 한 층씩 이동 가능)",
                        dest_floor
                    ),
                );
                warp_to(world, 110 + dest_floor, (8, 3));
            }
            (EventType::On, 58) => {
                log_event(world, "> 비상 계단을 올라 선우 백탑 2층 외주 접수실로 향했다.");
                warp_to(world, 112, (15, 9));
            }
            (EventType::Read, 60) => {
                log_narration(
                    world,
                    "도시 감찰법 제1조: '인간의 감독을 벗어나 스스로를 개조하거나 통합하려는 연산 지능의 구축·조력은 중범죄로 처벌한다.'",
                );
            }
            (EventType::On, 61) => {
                log_event(
                    world,
                    "> 계단을 올라 도시 감찰청 2층 수사 기록실·3층 감찰국장실(한 계장)로 향했다.",
                );
                warp_to(world, 106, (10, 5));
            }
            _ => {}
        }
    }

    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let q = question.trim();
        match npc_id {
            npc_ids::PARK_BARKEEP => {
                set_flag(world, city_flags::MET_PARK_BARKEEP, true);
                if q == "hello" {
                    return Some("어이, 서진. 또 손이 떨리는군. 안쪽 유리 부스에 은빛 안경 쓴 {유리}라는 여자가 아까부터 자네를 기다리고 있어.".to_string());
                }
                if q.contains("유리") || q.contains("의뢰") {
                    discover_kw(world, "유리");
                    return Some("보통 해결사가 아니야. 걸음 소리도 안 나고 눈 대신 거울 렌즈를 박았더군. 자네의 망가진 {신경}을 고쳐 줄 물주를 데려왔대.".to_string());
                }
                if q.contains("연화") {
                    discover_kw(world, "하층 여관");
                    return Some("그 애, 며칠 전까지 자네 걱정을 많이 했지. 바로 서쪽 {하층 여관} 104호에 짐을 두고 급히 나갔다더군. 바로 남쪽 길 건너 {하 박사}도 뭔가 알지 몰라.".to_string());
                }
                if q.contains("백야항") || q.contains("회선") || q.contains("도훈") {
                    return Some("옛날엔 자네가 광선망에 뛰어들면 못 뚫는 방벽이 없다던데. 지금은 그냥 골목에서 어슬렁거리는 빚쟁이 {도훈}이나 피하는 신세니 원.".to_string());
                }
                Some("술 한 잔 더 줄까? 외상은 안 되지만.".to_string())
            }
            npc_ids::YURI_SLUM => {
                set_flag(world, city_flags::MET_YURI_SLUM, true);
                if q == "hello" {
                    if has_item(world, city_items::HOSTEL_PASS) {
                        return Some("준비는 끝났지? 동쪽 중앙 십자로를 건너 북동쪽 상업 구역의 그랜드 호스텔 1층 승강기로 5층에 올라가 {차 실장}을 만나.".to_string());
                    }
                    discover_kw(world, "차 실장");
                    discover_kw(world, "신경");
                    return Some("네가 회선 잠수부 서진이군. 난 {유리}. 내 고용주 {차 실장}이 네 타 버린 {신경}을 군용 시술로 복구해 주고, 도훈에게 진 빚까지 정리해 주겠다고 해. {의뢰}를 받겠어?".to_string());
                }
                if q.contains("의뢰") || q.contains("차 실장") || q.contains("신경") || q.contains("수락") {
                    let newly = give_item(world, city_items::HOSTEL_PASS);
                    discover_kw(world, "선우 백탑");
                    discover_kw(world, "강 선생");
                    if newly {
                        add_credits(world, 120);
                        log_event(
                            world,
                            "> [선금 수령] +120 Cr — 도훈의 빚 정리 증표와 호스텔 5층 카드를 받았다.",
                        );
                    }
                    return Some("현명한 선택이야. 이 {호스텔 5층 카드}를 가지고 북동쪽 상업 구역 그랜드 호스텔 5층으로 가. 차 실장이 직접 {선우 백탑} 작전과 네 스승 {강 선생}의 기록체에 대해 설명할 거야. 단... 바로 남쪽 하 박사한테 몸 상태도 확인해 둬.".to_string());
                }
                if q.contains("연화") {
                    return Some("네 옛 동료 얘기군. 차 실장의 서류철엔 없던 이름인데... 왜인지 우리 목표인 {선우 가문}과 자꾸 겹치는 느낌이 들어. 서쪽 하층 여관 104호를 먼저 들러 봐.".to_string());
                }
                if q.contains("선우") || q.contains("백야") {
                    return Some("바로 북쪽 검문소 너머 정부 구역의 10층짜리 {선우 백탑}이 최종 목적지야. 꼭대기 10층엔 바깥세상과 단절된 상속녀가 살고 있지.".to_string());
                }
                Some("시간이 없어. {의뢰}를 받을 건지 말 건지 결정해.".to_string())
            }
            npc_ids::DR_HA => {
                set_flag(world, city_flags::MET_DR_HA, true);
                if q == "hello" {
                    return Some("왔나, 서진. 광선망 감각은 돌아왔겠지. 그런데 네 목덜미에 박힌 물건... 옆에 있는 생체 스캔 단말을 한번 찍어 보는 게 좋을 거다.".to_string());
                }
                if q.contains("신경") || q.contains("봉인") || q.contains("차 실장") {
                    set_flag(world, city_flags::NERVE_SEAL_KNOWN, true);
                    discover_kw(world, "신경 봉인");
                    return Some("차 실장이 가져온 군용 모듈 안에 {신경 봉인} 장치가 섞여 있었어. 작전을 배신하면 다시 신경이 마비되도록 설계된 족쇄지. 해제 키는 원제작사인 {선우 백탑} 4층 신경 공학 연구동에만 있을 거다.".to_string());
                }
                if q.contains("연화") || q.contains("암호") {
                    return Some("연화 그 아이가 며칠 전 와서 이상한 칩을 감정해 달라고 했지. 고대 {선우 가문}의 지하 공명 금고에서 쓰는 파장이었어. 바로 남쪽 하수 펌프장 아래 지하 폐쇄선의 {오 반장}이라면 그 문 위치를 알 걸세.".to_string());
                }
                if q.contains("회선") || q.contains("백야") {
                    return Some("네 {위상 접선기}는 정상 작동한다. 다만 무리해서 방벽에 정면 충돌하지 마. 강 선생 꼴이 나고 싶지 않다면.".to_string());
                }
                Some("건강 챙겨, 서진. 빈민가에선 몸이 유일한 재산이니까.".to_string())
            }
            npc_ids::DOHOON => {
                set_flag(world, city_flags::MET_DOHOON, true);
                if q == "hello" {
                    if has_item(world, city_items::HOSTEL_PASS) {
                        set_flag(world, city_flags::DOHOON_RESOLVED, true);
                        return Some("어이, 서진. 아까 은빛 안경 쓴 여자가 네 빚을 몽땅 대납하고 갔더군. 이번엔 살았지만... 그 여자 고용주, 보통 거물이 아니야. 조심해.".to_string());
                    }
                    return Some("서진! 도망칠 생각 마라. 밀린 빚 이자는 언제 갚을 거냐? 술집 '녹슨 닻'에서 어떤 여자가 널 찾던데, 일거리라도 따 와서 돈 내놔!".to_string());
                }
                if q.contains("연화") {
                    return Some("네 여자 친구? 사흘 전에 낡은 광학 칩을 들고 남쪽 하수 펌프장 쪽으로 급히 뛰어가는 걸 봤다. 이상한 데 엮인 것 같더군.".to_string());
                }
                if q.contains("유리") || q.contains("차 실장") {
                    return Some("거울 안경 낀 여자 말이냐? 손목에 군용 반사 신경을 박아 뒀더군. 섣불리 건드렸다간 내 팔이 먼저 날아갔을 거다.".to_string());
                }
                Some("돈 얘기 아니면 꺼져.".to_string())
            }
            npc_ids::DOCK_WORKER => {
                if q == "hello" {
                    return Some("이 낡은 부두 공장은 밤새 터빈이 돌아가지. 북동쪽 공장장 사무실 단말에 동쪽 하수 펌프장 전력 누설 기록이 남아 있더군.".to_string());
                }
                if q.contains("지하") || q.contains("하수") || q.contains("오 반장") {
                    return Some("동쪽 폐기 하수 펌프장 바닥에 철제 격자가 있어. 옛 지하철 정비단 {오 반장}이 거기서 정부 구역까지 몰래 길을 뚫어 뒀다는 소문이 있지.".to_string());
                }
                Some("배관 압력만 안 터지면 다행이야.".to_string())
            }
            npc_ids::SCRAP_TECH => {
                if q == "hello" {
                    return Some("고장 난 순찰기 잔해를 뜯어 고치는 중이야. 북동쪽 유리장터의 {최 영감}한테 {전자교란기}를 구해 두면 순찰 로봇 앞에서 든든할 거다.".to_string());
                }
                Some("단색 주사선 회로만큼 튼튼한 부품이 없지.".to_string())
            }
            npc_ids::CARETAKER_JUNG => {
                set_flag(world, city_flags::MET_CARETAKER_JUNG, true);
                if q == "hello" {
                    return Some("외부인이시군요. 제3 주거동 1층입니다. 야간 통금 시간엔 남동쪽 {보일러실} 해치나 옥상에 함부로 가시면 안 됩니다. 2층 {은지} 씨를 찾아오셨나요?".to_string());
                }
                if q.contains("보일러") || q.contains("지하") || q.contains("열쇠") {
                    if give_item(world, city_items::BOILER_KEY) {
                        return Some("하아... 지하 폐쇄선의 {오 반장}이 보낸 분인가요? 거기 옛 지하철 선로가 정부 구역까지 이어진다더군요. 여기 {보일러실 열쇠}를 드릴 테니 남동쪽 방 바닥 해치로 내려가세요.".to_string());
                    }
                    return Some("드린 보일러실 열쇠로 1층 남동쪽 보일러실 바닥 해치를 열면 폐쇄 지하철로 내려갑니다.".to_string());
                }
                if q.contains("은지") || q.contains("선우") {
                    return Some("동쪽 복도 계단(↗)으로 2층에 올라가면 은지 씨가 있어요. 오빠가 {선우 백탑} 4층에서 일하다 사라진 뒤로 매일 밤 3층 옥상 안테나만 쳐다보더군요.".to_string());
                }
                Some("별일 없이 조용히 사는 게 제일인데, 요즘 도시 공기가 영 심상찮아요.".to_string())
            }
            npc_ids::RES_TENANT => {
                if q == "hello" {
                    return Some("요즘 밤마다 북서쪽 {선우 백탑} 꼭대기에서 이상한 전파 잡음이 들려요. 서쪽 제3 주거동 3층 옥상에 올라가면 신호가 뚜렷하게 잡힌대요.".to_string());
                }
                Some("조용한 밤이 왔으면 좋겠네요.".to_string())
            }
            npc_ids::PARK_CITIZEN => {
                if q == "hello" {
                    return Some("백야 대공원이에요. 순찰 안드로이드가 외곽 도로를 돌고 있지만, 공원 산책로와 건물 안마당을 이용하면 조용히 빠져나갈 수 있어요.".to_string());
                }
                Some("단색 가로등 아래라도 나무가 있으니 조금은 숨이 트이네요.".to_string())
            }
            npc_ids::OLD_CHOI => {
                set_flag(world, city_flags::MET_OLD_CHOI, true);
                if q == "hello" {
                    return Some("어이쿠, 눈빛이 매서운 손님이네. 구식 광선 부품이나 {전자교란기}가 필요해서 왔나? 아니면 수상한 {암호 파편} 감정을 맡기러 왔나?".to_string());
                }
                if q.contains("전자교란기") || q.contains("안드로이드") || q.contains("장비") {
                    if get_flag(world, city_flags::GOT_EMP_DISRUPTOR) {
                        return Some("이미 챙겨 간 {전자교란기} 잘 쓰게. 순찰 안드로이드 앞에서 [Z]로 손에 들고 [A]만 누르면 14초간 얌전해질 걸세.".to_string());
                    }
                    let credits = world.resource::<CityState>().credits;
                    if credits >= 80 {
                        add_credits(world, -80);
                        set_flag(world, city_flags::GOT_EMP_DISRUPTOR, true);
                        give_item(world, city_items::EMP_DISRUPTOR);
                        return Some("80 Cr에 넘겨주지! 자, {전자교란기}다. 보관소나 백탑 7층의 경비 안드로이드 앞에서 쓰면 총격전 없이도 조용히 재울 수 있어.".to_string());
                    }
                    return Some("가격은 80 Cr일세. 빈민가 술집 '녹슨 닻'에서 유리의 의뢰 선금을 받아 오거나 동네 보관함을 뒤져 보게.".to_string());
                }
                if q.contains("암호") || q.contains("선우") || q.contains("몽상") {
                    discover_kw(world, "몽상");
                    return Some("선우 가문 초창기에 지하 폐쇄선 아래 만든 공명 금고 얘긴가? 사람들은 탑 위의 {백야}만 무서워하지만, 땅 밑엔 죽은 자의 목소리를 흉내 내는 {몽상}이 잠들어 있다더군.".to_string());
                }
                if q.contains("강 선생") || q.contains("잔향") {
                    return Some("강 선생? 옛날 백야항 최고의 잠수부였지. 바로 북쪽 중앙 정보보관소 4층 냉각 서고에 그의 {잔향 기록체}가 아직 보관되어 있어.".to_string());
                }
                Some("물건 볼 줄 아는 사람은 언제든 환영이야.".to_string())
            }
            npc_ids::JAEHYUK => {
                set_flag(world, city_flags::MET_JAEHYUK_LOUNGE, true);
                if q == "hello" {
                    return Some("하층 부두에서 기어 올라온 잠수부로군. 난 {재혁}. 차 실장이 내 광학 환영 기술을 사들여 선우 백탑 8층과 10층의 시선을 돌리게 했지.".to_string());
                }
                if q.contains("세화") || q.contains("선우") || q.contains("10층") {
                    discover_kw(world, "세화");
                    return Some("선우 가문의 상속녀 {세화}... 탑 꼭대기에서 단색 유리창만 바라보며 살아온 인형 같은 여자지. 내가 그녀의 마음을 흔들면 누가 진짜 주인이 될지 기대되는군.".to_string());
                }
                if q.contains("유리") || q.contains("차 실장") {
                    return Some("그 은빛 안경 여자, 날 아주 싫어하더군. 하지만 차 실장의 머릿속이 점점 망가지고 있다는 건 나도 눈치챘어. 곧 백탑 8층에서 다시 보게 될 거다.".to_string());
                }
                Some("사람들은 보이는 것만 믿지. 단색 주사선 하나만 비틀어 줘도 무릎을 꿇거든.".to_string())
            }
            npc_ids::MINSU_BROKER => {
                set_flag(world, city_flags::MET_MINSU_BROKER, true);
                if q == "hello" {
                    return Some("어이, 서진 아니야? 광선망에서 은퇴한 줄 알았는데. {차 실장}이나 {강 선생} 얘길 캐러 상업 구역까지 올라온 건가?".to_string());
                }
                if q.contains("차 실장") || q.contains("호스텔") {
                    return Some("차 실장은 동쪽 광장 너머 그랜드 호스텔 5층 스위트룸을 통째로 빌렸어. 1층 로비 북쪽 직통 승강기를 타면 바로 올라가. 과거 기록은 서쪽 감찰청 2층에서나 찾을 걸.".to_string());
                }
                if q.contains("강 선생") || q.contains("보관소") || q.contains("잔향") {
                    discover_kw(world, "잔향 기록체");
                    return Some("네 옛 스승 {강 선생}의 읽기 전용 {잔향 기록체}가 바로 북쪽 중앙 정보보관소 4층 냉각 서고에 있어. 순찰 안드로이드를 조심해.".to_string());
                }
                if q.contains("선우") || q.contains("백야") {
                    discover_kw(world, "백야");
                    return Some("사람들은 {선우 백탑} 꼭대기를 그냥 회장실로 알지만, 광선망에선 거길 '{백야}'라고 불러. 도시 전체 회선을 내려다보는 차가운 눈이지.".to_string());
                }
                Some("정보 값은 외상으로 달아 둘게. 살아서 돌아오기만 해.".to_string())
            }
            npc_ids::SHOP_CLERK => {
                if q == "hello" {
                    return Some("광학·회선 부품점입니다. 구식 안드로이드 교란 장비는 같은 아케이드 북서쪽 {최 영감} 가게가 전문이에요.".to_string());
                }
                Some("최신 위상 접선기 부품은 정부 구역 허가가 필요합니다.".to_string())
            }
            npc_ids::HOSTEL_CONCIERGE => {
                if q == "hello" {
                    return Some("그랜드 호스텔에 오신 것을 환영합니다. 5층 VIP 스위트룸 직통 승강기는 바로 위 북쪽 벽(昇)에서 초대 카드로 탑승하실 수 있습니다.".to_string());
                }
                if q.contains("차 실장") || q.contains("5층") {
                    return Some("5층 귀빈께서 손님을 기다리고 계십니다. {호스텔 5층 카드}가 있으시면 북쪽 승강기(昇) 앞에서 [A]를 눌러 바로 올라가십시오.".to_string());
                }
                Some("편안한 투숙 되십시오.".to_string())
            }
            npc_ids::ARCHIVE_CLERK => {
                if q == "hello" {
                    return Some("중앙 정보보관소 1층입니다. 4층 냉각 서고는 북쪽 서버 홀 끝의 승강기(昇)나 비상 계단(↗)으로 올라가실 수 있습니다.".to_string());
                }
                if q.contains("잔향") || q.contains("강 선생") {
                    return Some("3년 전 압류된 잠수부 기록체 말씀이시군요. 4층 냉각 서고 북쪽 중앙 슬롯(#K-09)에 보관되어 있습니다.".to_string());
                }
                Some("보안 구역에서는 정숙을 유지해 주십시오.".to_string())
            }
            npc_ids::SPIRE_RECEPTION => {
                if q == "hello" {
                    let max_f = world.resource::<CityState>().max_spire_floor;
                    return Some(format!(
                        "선우 합동 본사 1층 로비입니다. 현재 고속 승강기 권한은 {}층까지이며, 동북쪽 비상 계단(↗)으로 2층부터 순차 이동하실 수 있습니다.",
                        max_f
                    ));
                }
                if q.contains("세화") || q.contains("10층") {
                    return Some("10층 펜트하우스는 가문 최상위 방벽으로 보호됩니다. 7층 자동 경비 통제층의 방벽 회로를 해제해야 접근할 수 있습니다.".to_string());
                }
                Some("로비 북쪽 고속 승강기(昇) 또는 동북쪽 비상 계단(↗)을 이용해 주십시오.".to_string())
            }
            npc_ids::AUDIT_DROID
            | npc_ids::ARCHIVE_DROID
            | npc_ids::PLAZA_DROID
            | npc_ids::DOCK_DROID
            | npc_ids::RES_DROID
            | npc_ids::COMM_DROID
            | npc_ids::GOV_DROID_1
            | npc_ids::GOV_DROID_2
            | 24..=27 => Some(
                "[기계음] 백야항 자치 치안 순찰 중입니다. 야간 통금 규정 준수 바랍니다. (전자교란기로 일시 정지 가능)"
                    .to_string(),
            ),
            // 거리·부두·공원·광장 시민 (id 28+)
            id if id >= 28 => {
                const CITIZEN_LINES: &[&str] = &[
                    "남쪽 백야항 부두 선착장에 나가 보면 밤바다 너머로 화물선 불빛만 아스라이 보이지.",
                    "중앙 십자로 슬라이드워크(≫/∧)를 타면 4개 구역을 순식간에 오갈 수 있어.",
                    "정부 구역 울타리 너머 십자형 선우 백탑이 보이지? 밤만 되면 꼭대기 유리창에서 차가운 빛이 번쩍여.",
                    "백야 대공원 산책로랑 유리 온실 카페는 이 삭막한 도시에서 유일하게 숨 쉴 만한 곳이야.",
                    "하층 여관 104호랑 남쪽 하수 펌프장 쪽에서 수상한 사람들이 자주 드나들더군.",
                ];
                Some(CITIZEN_LINES[(id as usize) % CITIZEN_LINES.len()].to_string())
            }
            _ => None,
        }
    }

    fn on_use_item(
        &mut self,
        world: &mut World,
        item_id: u32,
        target_pos: Option<(u32, u32)>,
        npc_id: Option<u32>,
    ) -> bool {
        if item_id == city_items::GOV_PASS
            && target_pos.is_some_and(|p| coords::GOV_GATES.contains(&p))
        {
            self.on_event(world, EventType::Open, 50);
            return true;
        }
        if item_id == city_items::HOSTEL_PASS && target_pos == Some(coords::HOSTEL_ELEVATOR) {
            self.on_event(world, EventType::Action, 42);
            return true;
        }
        if item_id == city_items::BOILER_KEY && target_pos == Some(coords::RES_BOILER_HATCH) {
            self.on_event(world, EventType::Action, 32);
            return true;
        }
        if item_id == city_items::PHASE_TERMINAL && target_pos == Some(coords::DR_HA_BIO_TERMINAL) {
            self.on_event(world, EventType::Action, 15);
            return true;
        }
        handle_common_city_tool(world, item_id, npc_id)
    }
}
