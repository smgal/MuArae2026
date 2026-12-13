//! Map 103: 일반 거주 구역 — 제3 주거동 (1F 로비 · 2F 주민층 · 3F 통신 옥상)
//! 3개 층을 계단으로 오르내리며 주민 은지, 관리인 정 씨, 옥상 신호 중계기, 지하 보일러실(-> Map 109)과 연결!

use crate::maps::city::common::*;
use crate::maps::{load_map_data_common, MapScript};
use crate::resources::item_registry::city_items;
use crate::resources::{EventType, MapData};
use bevy::prelude::*;

/// 29 × 13 (3개 층 윙: 좌측 1F 로비 / 중앙 2F 은지 방 / 우측 3F 통신 옥상)
pub const MAP_103_DATA: &[&str] = &[
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦", // 00 (29)
    "▦■・┳┳┳・▽▦▦Œ・∏・◇・■▦▦・燈・・機・・燈・▦", // 01 (29)
    "▦・・・・・・・▦▦・・・・・・・▦▦・・・・・・・・・▦", // 02 (29)
    "▦・п・・・・・▦▦・・Ⅱ・п・・▦▦・・・・・■・・・▦", // 03 (29)
    "▦・・・・・・・▦▦・・・・・・・▦▦・・・・・・・・・▦", // 04 (29)
    "▦▦▦▦＊▦▦▦▦▦▦▦▦＊▦▦▦▦▦▦▦▦▦□▦▦▦▦▦", // 05 (29)
    "▦・・・・・・・▦▦・・・・・・・▦▦・・・・・・・・・▦", // 06 (29)
    "▦・♧・・・・↗▦▦↙・・・・・↗▦▦↙・・・・・・♧・▦", // 07 (29)
    "▦・・・・・・・▦▦・・・・・・・▦▦・・・・・・・・・▦", // 08 (29)
    "▦・・・・・・・▦▦・・♧・・・・▦▦・・・・・・・・・▦", // 09 (29)
    "▦・・・・・・・▦▦・・・・・・・▦▦・・・・・・・・・▦", // 10 (29)
    "▦・・・・・・・▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦", // 11 (29)
    "▦▦▦▦□＊□▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦", // 12 (29)
];

pub struct CityResidentialMap;

impl MapScript for CityResidentialMap {
    fn on_load(&mut self, world: &mut World) {
        let raw_events: &[(u32, u32, EventType, i32, i32)] = &[
            (5, 12, EventType::Open, 1, 0),    // 일반 거주 구역 거리로 출구 -> Map 100 (28, 22)
            (7, 1, EventType::Action, 2, 0),   // 지하 보일러실 해치 -> Map 109 (지하 폐쇄선 SE!)
            (7, 7, EventType::On, 10, 0),      // 1F -> 2F 올라가는 계단
            (10, 7, EventType::On, 11, 0),     // 2F -> 1F 내려가는 계단
            (16, 7, EventType::On, 12, 0),     // 2F -> 3F 옥상 올라가는 계단
            (19, 7, EventType::On, 13, 0),     // 3F -> 2F 내려가는 계단
            (1, 1, EventType::Read, 20, 0),    // 1F 관리실 출입부 단말
            (13, 1, EventType::Search, 21, 0), // 2F 은지 방 책상 (오빠의 선우 백탑 사원증 메모)
            (23, 1, EventType::Action, 30, 0), // 3F 옥상 통신 중계 서버 랙 (백야 신호 감청!)
            (24, 3, EventType::Action, 31, 0), // 3F 옥상 단말
        ];
        let raw_npcs: &[(u32, u32, i32, &str)] = &[
            (4, 2, 15, "관리인 정 씨"), // 0: 1F 로비 관리인
            (13, 3, 18, "주민 은지"),   // 1: 2F 거주자 (오빠가 선우 백탑 4층 연구원)
        ];
        load_map_data_common(world, MAP_103_DATA, raw_events, raw_npcs);
        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.location_name = "일반 거주 구역 · 제3 주거동 (2F~3F)".to_string();
            md.spawn_pos = Some((11, 7));
            md.tile_labels.insert((5, 12), "일반 거주 구역 출구".to_string());
            md.tile_labels.insert((7, 1), "지하 보일러실 해치 (지하 통로)".to_string());
            md.tile_labels.insert((7, 7), "2층 주민층 계단 (↑)".to_string());
            md.tile_labels.insert((10, 7), "1층 로비 계단 (↓)".to_string());
            md.tile_labels.insert((16, 7), "3층 통신 옥상 계단 (↑)".to_string());
            md.tile_labels.insert((19, 7), "2층 주민층 계단 (↓)".to_string());
            md.tile_labels.insert((23, 1), "옥상 광선 중계 안테나".to_string());
            md.tile_labels.insert((24, 3), "옥상 주파수 감청 단말".to_string());
        }
        set_district(world, "일반 거주 구역");
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        match (event_type, event_id) {
            (EventType::Open, 1) => {
                log_event(world, "> 제3 주거동 1층 로비로 내려왔다.");
                warp_to(world, 100, crate::maps::city::overworld::coords::RES_STAIR_RETURN);
            }
            (EventType::Action, 2) => {
                if has_item(world, city_items::BOILER_KEY) {
                    log_event(world, "> [보일러실 열쇠]로 지하 격문을 열고 폐쇄 지하철 환승역으로 내려갔다.");
                    warp_to(world, 109, (22, 14));
                } else {
                    log_event(world, "> 지하 보일러실 해치가 잠겨 있다. 1층 관리인 정 씨나 2층 주민에게 열쇠를 물어보자.");
                }
            }
            (EventType::On, 10) => {
                log_event(world, "> 계단을 올라 제3 주거동 2층 주민층으로 이동했다.");
                warp_to(world, 103, (11, 7));
            }
            (EventType::On, 11) => {
                log_event(world, "> 계단을 내려와 제3 주거동 1층(256×256 대도시) 로비로 돌아왔다.");
                warp_to(world, 100, crate::maps::city::overworld::coords::RES_STAIR_RETURN);
            }
            (EventType::On, 12) => {
                log_event(world, "> 철제 계단을 올라 야경이 펼쳐진 3층 통신 옥상으로 나왔다.");
                warp_to(world, 103, (20, 7));
            }
            (EventType::On, 13) => {
                log_event(world, "> 3층 옥상에서 2층 주민층으로 내려왔다.");
                warp_to(world, 103, (15, 7));
            }
            (EventType::Read, 20) => {
                log_narration(
                    world,
                    "제3 주거동 출입부: '202호 은지 — 최근 감찰국 방문 조사 2회 기록. 오빠(선우 백탑 4층 신경공학 연구원) 3주째 미귀가.'",
                );
            }
            (EventType::Search, 21) => {
                log_narration(
                    world,
                    "책상 위 연구원 수첩 사본: '선우 백탑 4층 실험실 — 신경 봉인 해제 모듈은 연구실 단말에 보관. 보안 코드 09-44.'",
                );
                discover_kw(world, "신경 봉인");
            }
            (EventType::Action, 30) | (EventType::Action, 31) => {
                set_flag(world, city_flags::ROOF_SIGNAL_DECODED, true);
                discover_kw(world, "백야");
                discover_kw(world, "세화");
                log_event(world, "> [3F 옥상 광선 중계기 감청 성공!]");
                log_narration(
                    world,
                    "위상 접선기가 북서쪽 선우 백탑 최상층에서 뻗어 나오는 차가운 반송파를 포착했다: '...표적 잠수부 접촉 확인. 10층의 세화가 제3인장을 발음하는 순간, 백야와 몽상의 격벽이 해제된다...'",
                );
                log_monolog(
                    world,
                    "선우 백탑 꼭대기에서 도시 전체로 신호가 퍼지고 있다. 차 실장 뒤에서 판을 짜는 진짜 존재는 인간이 아니야... '{백야}'다.",
                );
            }
            _ => {}
        }
    }

    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let q = question.trim();
        match npc_id {
            // 0: 관리인 정 씨
            0 => {
                set_flag(world, city_flags::MET_CARETAKER_JUNG, true);
                if q == "hello" {
                    return Some("외부인이시군요. 야간 통금 시간엔 {보일러실}이나 옥상에 함부로 올라가면 안 됩니다. 2층 {은지} 씨를 찾아오셨나요?".to_string());
                }
                if q.contains("보일러") || q.contains("지하") || q.contains("열쇠") {
                    if give_item(world, city_items::BOILER_KEY) {
                        return Some("하아... 지하에 사는 {오 반장}이 보낸 분인가요? 거기 옛 지하철 선로가 정부 구역까지 이어진다더군요. 여기 {보일러실 열쇠}를 드릴 테니 순찰기 눈에 띄지 않게 조심하세요.".to_string());
                    }
                    return Some("드린 보일러실 열쇠로 1층 북동쪽 바닥 해치를 열면 폐쇄 지하철로 내려갑니다.".to_string());
                }
                if q.contains("은지") || q.contains("선우") {
                    return Some("2층 계단으로 올라가면 은지 씨가 있어요. 오빠가 {선우 백탑} 4층에서 일하다 사라진 뒤로 매일 밤 옥상 안테나만 쳐다보더군요.".to_string());
                }
                Some("별일 없이 조용히 사는 게 제일인데, 요즘 도시 공기가 영 심상찮아요.".to_string())
            }
            // 1: 주민 은지
            1 => {
                set_flag(world, city_flags::MET_EUNJI, true);
                if q == "hello" {
                    discover_kw(world, "선우 백탑");
                    return Some("혹시 감찰청 분이신가요...? 아니, 눈빛이 다르네요. 제 오빠가 {선우 백탑} 4층 신경공학 연구동에서 일하다 3주 전에 연락이 끊겼어요.".to_string());
                }
                if q.contains("선우") || q.contains("오빠") || q.contains("신경") {
                    discover_kw(world, "신경 봉인");
                    if give_item(world, city_items::BOILER_KEY) {
                        log_event(world, "> 은지가 지하로 통하는 보일러실 예비 열쇠를 건네주었다.");
                    }
                    return Some("오빠가 마지막으로 보낸 메시지에 '위쪽 {백야} 시스템이 외부 요원들에게 {신경 봉인}을 심고 있다'고 적혀 있었어요. 3층 옥상 중계기에 접선기를 대 보면 백탑에서 내려오는 이상한 신호를 들을 수 있대요.".to_string());
                }
                if q.contains("백야") || q.contains("몽상") {
                    return Some("오빠 수첩에 그 두 이름이 나란히 적혀 있었어요. 탑 꼭대기엔 차가운 {백야}가, 땅 밑엔 따뜻한 {몽상}이 잠들어 있다고...".to_string());
                }
                Some("만약 선우 백탑 4층에 가시게 되면 오빠의 연구 기록을 꼭 확인해 주세요.".to_string())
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
        if item_id == city_items::BOILER_KEY && target_pos == Some((7, 1)) {
            self.on_event(world, EventType::Action, 2);
            return true;
        }
        if item_id == city_items::PHASE_TERMINAL
            && matches!(target_pos, Some((23, 1)) | Some((24, 3)))
        {
            self.on_event(world, EventType::Action, 30);
            return true;
        }
        handle_common_city_tool(world, item_id, npc_id)
    }
}
