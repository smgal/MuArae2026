//! 상업 구역 내부 맵:
//! - Map 104: 유리장터 아케이드(1F~3F) & 그랜드 호스텔(5F 차 실장 스위트룸)
//! - Map 105: 중앙 정보보관소(1F 보안 로비 & 4F 냉각 서고 — 강 선생 잔향 기록체 + 순찰 안드로이드)

use crate::maps::city::common::*;
use crate::maps::{load_map_data_common, MapScript};
use crate::resources::item_registry::city_items;
use crate::resources::{CityState, EventType, MapData};
use bevy::prelude::*;

/// Map 104: 유리장터 & 그랜드 호스텔 (31 × 13)
pub const MAP_104_GRID: &[&str] = &[
    "電電電電電電電電電電電電電電電電電電電電電電電電電電電電電電電", // 00 (31)
    "電・昇・昇・・電・┳┳┳┳・・電・◎・◎・・電・■・∏・◇・電", // 01 (31)
    "電・・・・・・電・・・・・・・電・・・・・・電・・・・・・・電", // 02 (31)
    "電・☎・・・・電・・★・・■・電・・Ⅱ・п・電・・Ⅱ・・п・電", // 03 (31)
    "電・・・・・・電・・・・・・・電・・・・・・電・・・・・・・電", // 04 (31)
    "電・・・・・・電・・・・・・・電・・・・・・電・・・・・・・電", // 05 (31)
    "電・回・回・・電・回・・・・・電・回・・・・電・回・・・・・電", // 06 (31)
    "電・・・・・↗電↙・・・・・↗電↙・・・・↗電↙・・・・・・電", // 07 (31)
    "電・・・・・・電・・・・・・・電・・・・・・電・・・・・・・電", // 08 (31)
    "電・♧・・・・電・・◆・・◆・電・♧・・・・電・・♧・・・◆電", // 09 (31)
    "電・・・・・・電・・・・・・・電・・・・・・電・・・・・・・電", // 10 (31)
    "電・・・・・・電電電電電電電電電電電電電電電電電電電電電電電電", // 11 (31)
    "電電□＊□電電電電電電電電電電電電電電電電電電電電電電電電電電", // 12 (31)
];

pub struct CityCommercialHubMap;

impl MapScript for CityCommercialHubMap {
    fn on_load(&mut self, world: &mut World) {
        let raw_events: &[(u32, u32, EventType, i32, i32)] = &[
            (3, 12, EventType::Open, 1, 0),    // 상업 구역 거리 출구 -> Map 100 (27, 5)
            // 승강기 & 계단 (1F <-> 2F <-> 3F <-> 5F)
            (2, 1, EventType::Action, 10, 0),  // 1F -> 5F 직통 호스텔 승강기 (카드 필요)
            (4, 1, EventType::Action, 11, 0),  // 1F -> 2F/3F 아케이드 승강기
            (6, 7, EventType::On, 12, 0),      // 1F -> 2F 계단
            (8, 7, EventType::On, 13, 0),      // 2F -> 1F 계단
            (14, 7, EventType::On, 14, 0),     // 2F -> 3F 계단
            (16, 7, EventType::On, 15, 0),     // 3F -> 2F 계단
            (21, 7, EventType::On, 16, 0),     // 3F -> 5F 호스텔 승강 연결 (카드 필요)
            (23, 7, EventType::On, 17, 0),     // 5F -> 1F 로비 복귀 승강 연결
            // 오브젝트
            (2, 3, EventType::Read, 20, 0),    // 1F 층별 안내 키오스크
            (13, 3, EventType::Search, 21, 0), // 2F 최 영감 부품 선반
            (24, 1, EventType::Read, 22, 0),   // 5F 차 실장 작전 단말
            (28, 1, EventType::Search, 23, 0), // 5F 군용 서류함
        ];
        let raw_npcs: &[(u32, u32, i32, &str)] = &[
            (11, 2, 17, "최 영감"),          // 0: 2F 유리장터 골동품/장비 상인 (페도라)
            (19, 4, 5, "환영 예술가 재혁"),  // 1: 3F 극장 라운지 (긴 로브)
            (26, 4, 14, "의뢰인 차 실장"),   // 2: 5F 그랜드 호스텔 스위트룸 (군모 코트)
        ];
        load_map_data_common(world, MAP_104_GRID, raw_events, raw_npcs);
        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.location_name = "상업 구역 · 그랜드 호스텔 5F 스위트룸".to_string();
            md.spawn_pos = Some((25, 6));
            md.tile_labels.insert((3, 12), "그랜드 호스텔 1F 로비 출구".to_string());
            md.tile_labels.insert((2, 1), "5층 호스텔 직통 승강기".to_string());
            md.tile_labels.insert((4, 1), "아케이드 상층 승강기".to_string());
            md.tile_labels.insert((6, 7), "2층 유리장터 계단 (↑)".to_string());
            md.tile_labels.insert((8, 7), "1층 로비 계단 (↓)".to_string());
            md.tile_labels.insert((14, 7), "3층 환영 라운지 계단 (↑)".to_string());
            md.tile_labels.insert((16, 7), "2층 유리장터 계단 (↓)".to_string());
            md.tile_labels.insert((21, 7), "5층 호스텔 스위트 승강구 (↑)".to_string());
            md.tile_labels.insert((23, 7), "1층 로비 하강 승강구 (↓)".to_string());
            md.tile_labels.insert((2, 3), "유리장터 층별 안내기".to_string());
            md.tile_labels.insert((24, 1), "차 실장의 암호화 단말".to_string());
        }
        set_district(world, "상업 구역");
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        match (event_type, event_id) {
            (EventType::Open, 1) => {
                log_event(world, "> 그랜드 호스텔 1층 로비로 내려왔다.");
                warp_to(
                    world,
                    100,
                    crate::maps::city::overworld::coords::HOSTEL_ELEVATOR_RETURN,
                );
            }
            (EventType::Action, 10) | (EventType::On, 16) => {
                if has_item(world, city_items::HOSTEL_PASS) {
                    log_event(world, "> [호스텔 5층 카드] 인증 — 5층 그랜드 호스텔 스위트룸에 도착했다.");
                    warp_to(world, 104, (25, 6));
                } else {
                    log_event(
                        world,
                        "> 5층 스위트룸 승강기가 잠겨 있다. 빈민가 술집 '녹슨 닻'의 {유리}에게 출입 카드를 받아야 한다.",
                    );
                }
            }
            (EventType::Action, 11) | (EventType::On, 12) => {
                log_event(world, "> 2층 유리장터 골동품 구역으로 올라왔다.");
                warp_to(world, 104, (9, 7));
            }
            (EventType::On, 13) | (EventType::On, 17) => {
                log_event(world, "> 승강기를 타고 그랜드 호스텔 1층 로비로 내려왔다.");
                warp_to(
                    world,
                    100,
                    crate::maps::city::overworld::coords::HOSTEL_ELEVATOR_RETURN,
                );
            }
            (EventType::On, 14) => {
                log_event(world, "> 3층 환영 극장 라운지로 올라왔다.");
                warp_to(world, 104, (17, 7));
            }
            (EventType::On, 15) => {
                log_event(world, "> 2층 유리장터로 내려왔다.");
                warp_to(world, 104, (13, 7));
            }
            (EventType::Read, 20) => {
                log_narration(
                    world,
                    "안내판: '1F 로비 · 2F 최 영감 전자/골동품점 · 3F 환영 예술 라운지 · 5F 그랜드 호스텔(초대 카드 전용).'",
                );
            }
            (EventType::Search, 21) => {
                log_narration(
                    world,
                    "먼지 쌓인 선반 위에 구식 광학 센서와 안드로이드 제어기 부품이 가득하다. 최 영감에게 {전자교란기}에 대해 물어보자.",
                );
                discover_kw(world, "전자교란기");
            }
            (EventType::Read, 22) => {
                log_narration(
                    world,
                    "단말 화면에 선우 백탑 1~10층 단면도가 떠 있다. 특이하게도 입력 기록이 인간이 칠 수 없는 0.002초 간격으로 갱신되고 있다...",
                );
                discover_kw(world, "백야");
            }
            (EventType::Search, 23) => {
                log_narration(
                    world,
                    "군용 서류함 안쪽에 오래된 인식표 사본이 보인다: '작전명 백색 침묵 — 유일 생존자(정신 외상 후 신원 재편성).'",
                );
                discover_kw(world, "백색 침묵");
            }
            _ => {}
        }
    }

    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let q = question.trim();
        match npc_id {
            // 0: 최 영감 (2F)
            0 => {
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
                    return Some("가격은 80 Cr일세. 술집에서 유리의 의뢰 선금을 받아 오면 넉넉할 텐데.".to_string());
                }
                if q.contains("암호") || q.contains("선우") || q.contains("몽상") {
                    discover_kw(world, "몽상");
                    return Some("선우 가문 초창기에 지하 폐쇄선 아래 만든 공명 금고 얘긴가? 사람들은 탑 위의 {백야}만 무서워하지만, 땅 밑엔 죽은 자의 목소리를 흉내 내는 {몽상}이 잠들어 있다더군.".to_string());
                }
                if q.contains("강 선생") || q.contains("잔향") {
                    return Some("강 선생? 옛날 백야항 최고의 잠수부였지. 동쪽 중앙 정보보관소 4층 냉각 서고에 그의 {잔향 기록체}가 아직 보관되어 있어.".to_string());
                }
                Some("물건 볼 줄 아는 사람은 언제든 환영이야.".to_string())
            }
            // 1: 환영 예술가 재혁 (3F)
            1 => {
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
            // 2: 의뢰인 차 실장 (5F)
            2 => {
                set_flag(world, city_flags::MET_CHA_DIRECTOR, true);
                if q == "hello" {
                    if has_item(world, city_items::GOV_PASS) {
                        return Some("시간이 많지 않네. 동쪽 중앙 정보보관소 4층에서 {강 선생}의 잔향 기록체를 회수한 뒤, 정부 구역 {선우 백탑} 10층으로 올라가게.".to_string());
                    }
                    discover_kw(world, "강 선생");
                    discover_kw(world, "선우 백탑");
                    return Some("제시간에 왔군, 서진. 네 신경은 완벽히 복구됐다. 이제 내 {의뢰}의 본론을 말하지. 목표는 정부 구역 {선우 백탑} 10층의 보안 해제다.".to_string());
                }
                if q.contains("의뢰") || q.contains("통행증") || q.contains("선우") || q.contains("강 선생") {
                    let newly = give_item(world, city_items::GOV_PASS);
                    if let Some(mut city) = world.get_resource_mut::<CityState>() {
                        city.unlock_spire_floor(5);
                    }
                    discover_kw(world, "잔향 기록체");
                    if newly {
                        log_event(
                            world,
                            "> [행정구역 통행증 획득] 정부 구역 검문 게이트 및 선우 백탑 5층까지 접근 권한 확보!",
                        );
                    }
                    return Some("먼저 이 {행정구역 통행증}을 받게. 그리고 동쪽 중앙 정보보관소 4층에서 자네 스승이던 {강 선생}의 {잔향 기록체}를 빼내 오게. 그의 기억 없이는 선우 백탑 7층 방벽을 뚫을 수 없네.".to_string());
                }
                if q.contains("신경") || q.contains("봉인") {
                    return Some("...하 박사에게 들었군. 임무만 완수하면 목덜미의 제어 봉인은 깔끔히 풀어 주지. 헛된 생각은 하지 않는 게 좋아.".to_string());
                }
                if q.contains("백색 침묵") || q.contains("백야") {
                    return Some("......그 이름은 어디서 들었지? 내 머릿속에서... 목소리가... 아니다. 어서 작전이나 수행하게! 백탑 9층에서 다시 만나지.".to_string());
                }
                Some("질문은 최소한으로 줄이게. 나는 결과만 원한다.".to_string())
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
        if item_id == city_items::HOSTEL_PASS && target_pos == Some((2, 1)) {
            self.on_event(world, EventType::Action, 10);
            return true;
        }
        handle_common_city_tool(world, item_id, npc_id)
    }
}

/// Map 105: 중앙 정보보관소 (1F 보안 로비 & 4F 냉각 서고, 23 × 13)
pub const MAP_105_GRID: &[&str] = &[
    "田田田田田田田田田田田田田田田田田田田田田田田", // 00 (23)
    "田・■・・昇・・・田・機・機・★・機・機・・田", // 01 (23)
    "田・・・・・・・・田・・・・・・・・・・・・田", // 02 (23)
    "田・┳┳┳・・・・田・・機・・・・機・・・・田", // 03 (23)
    "田・・・・・・・・田・・・・・・・・・・・・田", // 04 (23)
    "田・・・・・・・↗田↙・・・・・・・・・・・田", // 05 (23)
    "田・・・・・・・・田・・機・・・・機・・・・田", // 06 (23)
    "田・回・・回・・・田・・・・・・・・・・・・田", // 07 (23)
    "田・・・・・・・・田・・・・・・・・・・・・田", // 08 (23)
    "田・♧・・・・・・田・■・・・・・・・■・・田", // 09 (23)
    "田・・・・・・・・田・・・・・・・・・・・・田", // 10 (23)
    "田・・・・・・・・田田田田田田田田田田田田田田", // 11 (23)
    "田田田□＊□田田田田田田田田田田田田田田田田田", // 12 (23)
];

pub struct CityArchiveBuildingMap;

impl MapScript for CityArchiveBuildingMap {
    fn on_load(&mut self, world: &mut World) {
        let raw_events: &[(u32, u32, EventType, i32, i32)] = &[
            (4, 12, EventType::Open, 1, 0),    // 상업 구역 거리 출구 -> Map 100 (36, 5)
            (5, 1, EventType::Action, 10, 0),  // 1F -> 4F 냉각 서고 승강기
            (8, 5, EventType::On, 10, 0),      // 1F -> 4F 계단
            (10, 5, EventType::On, 11, 0),     // 4F -> 1F 계단
            (2, 1, EventType::Read, 20, 0),    // 1F 보관 목록 단말
            (16, 1, EventType::Search, 30, 0), // 4F 냉각 보관대 -> 강 선생 잔향 기록체!
            (12, 9, EventType::Action, 31, 0), // 4F 보안 단말 (안드로이드 일시 정지 스위치)
            (20, 9, EventType::Read, 32, 0),   // 4F 냉각 온도 로그
        ];
        let raw_npcs: &[(u32, u32, i32, &str)] = &[
            (3, 4, 14, "보관소 안내원"),         // 0: 1F 접수원
            (15, 5, 13, "보관소 경비기계 MK-IV"), // 1: 4F 냉각 서고 순찰 안드로이드!
        ];
        load_map_data_common(world, MAP_105_GRID, raw_events, raw_npcs);
        set_npc_patrol(
            world,
            1,
            vec![(11, 4), (20, 4), (20, 8), (11, 8)],
            0.85,
            true,
        );

        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.location_name = "상업 구역 · 중앙 정보보관소 4F 냉각 서고".to_string();
            md.spawn_pos = Some((11, 5));
            md.tile_labels.insert((4, 12), "중앙 정보보관소 1F 로비".to_string());
            md.tile_labels.insert((5, 1), "4층 냉각 서고 승강기".to_string());
            md.tile_labels.insert((8, 5), "4층 냉각 서고 계단 (↑)".to_string());
            md.tile_labels.insert((10, 5), "1층 보안 로비 계단 (↓)".to_string());
            md.tile_labels.insert((16, 1), "냉각 보관 슬롯 #K-09 (강 선생)".to_string());
            md.tile_labels.insert((12, 9), "4층 경비기계 제어 단말".to_string());
        }
        set_district(world, "상업 구역");
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        match (event_type, event_id) {
            (EventType::Open, 1) => {
                log_event(world, "> 중앙 정보보관소 1층 서버 홀로 내려왔다.");
                warp_to(world, 100, crate::maps::city::overworld::coords::ARCHIVE_RETURN);
            }
            (EventType::Action, 10) | (EventType::On, 10) => {
                log_event(world, "> 냉기가 감도는 중앙 정보보관소 4층 냉각 서고로 진입했다.");
                log_monolog(
                    world,
                    "순찰 안드로이드가 서버 랙 사이를 오가고 있다. 그림자에 숨어 우회하거나 [Z] 전자교란기·보안 단말을 활용하자.",
                );
                warp_to(world, 105, (11, 5));
            }
            (EventType::On, 11) => {
                log_event(world, "> 계단을 내려와 중앙 정보보관소 1층 서버 홀로 돌아왔다.");
                warp_to(world, 100, crate::maps::city::overworld::coords::ARCHIVE_RETURN);
            }
            (EventType::Read, 20) => {
                log_narration(
                    world,
                    "보관 목록: '슬롯 #K-09 — 구세대 회선 잠수부 강 선생의 읽기 전용 잔향 기록체 (선우 합동 압류 보관 중).'",
                );
            }
            (EventType::Search, 30) => {
                set_flag(world, city_flags::GOT_KANG_IMPRINT, true);
                if give_item(world, city_items::KANG_IMPRINT) {
                    if let Some(mut city) = world.get_resource_mut::<CityState>() {
                        city.unlock_spire_floor(7);
                    }
                    discover_kw(world, "방벽 회로");
                    log_narration(
                        world,
                        "서리가 낀 보관 슬롯에서 검은 광학 카트리지를 뽑아냈다! [Z]로 손에 들고 [A]를 누르면 강 선생의 육성 기록을 열람할 수 있으며, 선우 백탑 3층/7층 방벽 해독에도 사용할 수 있다.",
                    );
                } else {
                    log_narration(world, "슬롯 #K-09는 이미 비어 있다.");
                }
            }
            (EventType::Action, 31) => {
                // 보안 단말 해킹으로 경비기계 일시 정지!
                let mut q = world.query::<&mut crate::components::NpcPatrol>();
                for mut p in q.iter_mut(world) {
                    if p.is_android {
                        p.stunned_secs = 20.0;
                    }
                }
                log_event(
                    world,
                    "> [위상 접선] 4층 경비기계 순찰 루틴을 20초간 진단 모드로 전환했다!",
                );
            }
            (EventType::Read, 32) => {
                log_narration(
                    world,
                    "냉각 로그: '외부 회선 조회 감지 — 발신지: 선우 백탑 9층 관제실.' 누군가 강 선생의 기록체를 원격으로 지켜보고 있었다.",
                );
            }
            _ => {}
        }
    }

    fn on_talk(&mut self, _world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let q = question.trim();
        match npc_id {
            0 => {
                if q == "hello" {
                    return Some("중앙 정보보관소입니다. 4층 냉각 서고는 {잔향 기록체} 열람 허가자만 출입할 수 있으며, 순찰 안드로이드가 상시 근무 중입니다.".to_string());
                }
                if q.contains("잔향") || q.contains("강 선생") {
                    return Some("3년 전 압류된 잠수부 기록체 말씀이시군요. 4층 북쪽 중앙 슬롯(#K-09)에 보관되어 있습니다.".to_string());
                }
                Some("보안 구역에서는 정숙을 유지해 주십시오.".to_string())
            }
            1 => Some("[기계음] 4층 냉각 서고 경비 구역입니다. 비인가 접촉 시 보안 경보가 기록됩니다.".to_string()),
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
        if item_id == city_items::PHASE_TERMINAL && target_pos == Some((12, 9)) {
            self.on_event(world, EventType::Action, 31);
            return true;
        }
        handle_common_city_tool(world, item_id, npc_id)
    }
}
