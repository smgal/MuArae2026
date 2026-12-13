//! 빈민 거주 구역 내부 맵:
//! - Map 101: 술집 '녹슨 닻' 1F (박 노인, 은빛 안경 해결사 유리)
//! - Map 102: 하층 여관 2F (연화의 204호) & 불법 지하 시술소 B1 (암시장 외과의 하 박사)

use crate::maps::city::common::*;
use crate::maps::{load_map_data_common, MapScript};
use crate::resources::item_registry::city_items;
use crate::resources::{EventType, MapData};
use bevy::prelude::*;

/// Map 101: 술집 '녹슨 닻' (17 × 12)
pub const MAP_101_DATA: &[&str] = &[
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦", // 00 (17)
    "▦■・┳┳┳┳┳┳┳┳┳・・・■▦", // 01 (17)
    "▦・・・・・・・・・・・・・・・▦", // 02 (17)
    "▦・п・・・・・п・・・・・・・▦", // 03 (17)
    "▦・Ⅱ・・・・・Ⅱ・・・▦▦▦▦▦", // 04 (17)
    "▦・・・・・・・・・・・＊・・・▦", // 05 (17)
    "▦・・п・・・・・п・・▦・Ⅱ・▦", // 06 (17)
    "▦・・Ⅱ・・・・・Ⅱ・・▦・п・▦", // 07 (17)
    "▦・・・・・・・・・・・▦・・・▦", // 08 (17)
    "▦・♧・・・・・・・・・▦▦▦▦▦", // 09 (17)
    "▦・・・・・・・・・・・・・・・▦", // 10 (17)
    "▦▦▦▦▦▦▦□＊□▦▦▦▦▦▦▦", // 11 (17)
];

pub struct CitySlumBarMap;

impl MapScript for CitySlumBarMap {
    fn on_load(&mut self, world: &mut World) {
        let raw_events: &[(u32, u32, EventType, i32, i32)] = &[
            (8, 11, EventType::Open, 1, 0),   // 거리로 나가기 -> Map 100 (5, 22)
            (1, 1, EventType::Read, 10, 0),   // 낡은 술집 단말기
            (15, 1, EventType::Search, 11, 0), // 낡은 메모판
        ];
        let raw_npcs: &[(u32, u32, i32, &str)] = &[
            (7, 2, 15, "박 노인"),           // 0: 의수를 단 술집 주인
            (14, 8, 12, "은빛 안경 유리"),   // 1: 안쪽 부스에 앉아 기다리는 유리
        ];
        load_map_data_common(world, MAP_101_DATA, raw_events, raw_npcs);
        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.location_name = "빈민가 · 술집 '녹슨 닻' 1F".to_string();
            md.spawn_pos = Some((8, 10));
            md.tile_labels.insert((8, 11), "백야항 거리 출구".to_string());
            md.tile_labels.insert((1, 1), "낡은 항구 주사선 단말".to_string());
            md.tile_labels.insert((15, 1), "부두 의뢰 게시판".to_string());
        }
        set_district(world, "빈민 거주 구역");
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        match (event_type, event_id) {
            (EventType::Open, 1) => {
                log_event(world, "> 술집 문을 밀고 안개 낀 빈민가 거리로 나섰다.");
                warp_to(world, 100, crate::maps::city::overworld::coords::START_SPAWN);
            }
            (EventType::Read, 10) => {
                log_narration(
                    world,
                    "녹슨 닻의 흑백 CRT 단말에 해상 기상과 통금 경보가 흘러간다: '선우 합동 주가 최고치 경신 / 행정 중앙구 야간 검문 강화.'",
                );
            }
            (EventType::Search, 11) => {
                log_narration(
                    world,
                    "게시판 구석에 구겨진 쪽지가 꽂혀 있다: '하층 여관 204호 밀린 방세 정산 요망 — 연화.'",
                );
                discover_kw(world, "하층 여관");
            }
            _ => {}
        }
    }

    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let q = question.trim();
        match npc_id {
            // 0: 박 노인
            0 => {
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
                    return Some("그 애, 며칠 전까지 자네 걱정을 많이 했지. 옆 건물 {하층 여관} 204호에 짐을 두고 급히 나갔다더군. 지하에 있는 {하 박사}도 뭔가 알지 몰라.".to_string());
                }
                if q.contains("백야항") || q.contains("회선") {
                    return Some("옛날엔 자네가 광선망에 뛰어들면 못 뚫는 방벽이 없다던데. 지금은 그냥 빚쟁이 {도훈}이나 피하는 신세니 원.".to_string());
                }
                Some("술 한 잔 더 줄까? 외상은 안 되지만.".to_string())
            }
            // 1: 은빛 안경 유리
            1 => {
                set_flag(world, city_flags::MET_YURI_SLUM, true);
                if q == "hello" {
                    if has_item(world, city_items::HOSTEL_PASS) {
                        return Some("준비는 끝났지? 북동쪽 상업 구역의 그랜드 호스텔 5층으로 올라가 {차 실장}을 만나. 난 먼저 위쪽 동선을 훑고 있을게.".to_string());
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
                        log_event(world, "> [선금 수령] +120 Cr — 도훈의 빚 정리 증표와 호스텔 5층 카드를 받았다.");
                    }
                    return Some("현명한 선택이야. 이 {호스텔 5층 카드}를 가지고 북동쪽 상업 구역의 그랜드 호스텔 5층으로 가. 차 실장이 직접 {선우 백탑} 작전과 네 스승 {강 선생}의 기록체에 대해 설명할 거야. 단... 그 남자, 뭔가 이상해. 하 박사한테 몸 상태도 확인해 둬.".to_string());
                }
                if q.contains("연화") {
                    return Some("네 옛 동료 얘기군. 차 실장의 서류철엔 없던 이름인데... 왜인지 우리 목표인 {선우 가문}과 자꾸 겹치는 느낌이 들어. 옆 건물 여관 204호를 먼저 들러 봐.".to_string());
                }
                if q.contains("선우") || q.contains("백야") {
                    return Some("정부 구역 한복판에 솟은 10층짜리 {선우 백탑}이 최종 목적지야. 꼭대기 10층엔 바깥세상과 단절된 상속녀가 살고 있지.".to_string());
                }
                Some("시간이 없어. {의뢰}를 받을 건지 말 건지 결정해.".to_string())
            }
            _ => None,
        }
    }

    fn on_use_item(
        &mut self,
        world: &mut World,
        item_id: u32,
        _target_pos: Option<(u32, u32)>,
        npc_id: Option<u32>,
    ) -> bool {
        handle_common_city_tool(world, item_id, npc_id)
    }
}

/// Map 102: 하층 여관 204호 (좌측 2F) & 불법 지하 시술소 B1 (우측 B1, 계단으로 직결!)
/// 23 × 13 (모든 행 23글자 엄격 통일!)
pub const MAP_102_EXACT: &[&str] = &[
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦", // 00 (23)
    "▦Œ・∏・◎・◆・▦▦・■・醫・・醫・★・■▦", // 01 (23)
    "▦・・・・・・・・▦▦・・・・・・・・・・・▦", // 02 (23)
    "▦・・Ⅱ・п・・・▦▦・・・Ⅱ・・п・・・・▦", // 03 (23)
    "▦・・・・・・・・▦▦・・・・・・・・・・・▦", // 04 (23)
    "▦▦▦▦＊▦▦▦▦▦▦▦▦▦▦▦＊▦▦▦▦▦▦", // 05 (23)
    "▦・・・・・・・・▦▦・・・・・・・・・・・▦", // 06 (23)
    "▦・♧・・・・・↘▦▦↖・・・・・・・・♧・▦", // 07 (23)
    "▦・・・・・・・・▦▦・・・・・・・・・・・▦", // 08 (23)
    "▦・・・・・・・・▦▦・・・◆・・・・◆・・▦", // 09 (23)
    "▦・・・・・・・・▦▦・・・・・・・・・・・▦", // 10 (23)
    "▦・・・・・・・・・▦▦▦▦▦▦▦▦▦▦▦▦▦", // 11 (23)
    "▦▦▦▦▦▦▦□＊□▦▦▦▦▦▦▦▦▦▦▦▦▦", // 12 (23)
];

pub struct CitySlumClinicMap;

impl MapScript for CitySlumClinicMap {
    fn on_load(&mut self, world: &mut World) {
        let raw_events: &[(u32, u32, EventType, i32, i32)] = &[
            (8, 12, EventType::Open, 1, 0),    // 빈민가 거리 출구 -> Map 100 (15, 22)
            (8, 7, EventType::On, 2, 0),       // 지하 시술소 B1로 내려가는 계단
            (11, 7, EventType::On, 3, 0),      // 여관 복도 2F로 올라오는 계단
            (3, 1, EventType::Search, 10, 0),  // 연화의 책상 -> 연화의 음성 기록!
            (5, 1, EventType::Search, 11, 0),  // 벽 거울 뒤 틈새 -> 암호 파편!
            (14, 1, EventType::Read, 20, 0),   // 하 박사의 신경 시술대
            (21, 1, EventType::Action, 21, 0), // 생체 스캔 단말
        ];
        let raw_npcs: &[(u32, u32, i32, &str)] = &[
            (16, 3, 16, "하 박사"), // 0: 암시장 신경 외과의
        ];
        load_map_data_common(world, MAP_102_EXACT, raw_events, raw_npcs);
        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.location_name = "빈민가 · 하층 여관 204호 & 지하 시술소 B1".to_string();
            md.spawn_pos = Some((8, 11));
            md.tile_labels.insert((8, 12), "백야항 빈민가 출구".to_string());
            md.tile_labels.insert((8, 7), "지하 시술소 B1 계단".to_string());
            md.tile_labels.insert((11, 7), "하층 여관 2F 계단".to_string());
            md.tile_labels.insert((3, 1), "연화의 낡은 책상".to_string());
            md.tile_labels.insert((5, 1), "금 간 벽면 거울".to_string());
            md.tile_labels.insert((14, 1), "신경 접선 시술대".to_string());
            md.tile_labels.insert((21, 1), "생체 신경 스캔 단말".to_string());
        }
        set_district(world, "빈민 거주 구역");
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        match (event_type, event_id) {
            (EventType::Open, 1) => {
                log_event(world, "> 하층 여관을 나서 빈민가 거리로 나왔다.");
                warp_to(world, 100, crate::maps::city::overworld::coords::START_SPAWN);
            }
            (EventType::On, 2) => {
                log_event(world, "> 축축한 지하 계단을 내려가 하 박사의 불법 시술소(B1)로 들어섰다.");
                warp_to(world, 102, (12, 7));
            }
            (EventType::On, 3) => {
                log_event(world, "> 지하 시술소에서 하층 여관 2층 복도로 올라왔다.");
                warp_to(world, 102, (7, 7));
            }
            (EventType::Search, 10) => {
                set_flag(world, city_flags::FOUND_YEONHWA_CLUES, true);
                if give_item(world, city_items::YEONHWA_MEMO) {
                    log_narration(
                        world,
                        "서랍 바닥에 테이프로 붙어 있던 작은 카트리지를 발견했다. 연화의 마지막 음성 기록이다. [Z]로 손에 들고 [A]로 재생해 보자.",
                    );
                    discover_kw(world, "몽상");
                    discover_kw(world, "암호 파편");
                } else {
                    log_narration(world, "연화의 책상은 이미 샅샅이 확인했다.");
                }
            }
            (EventType::Search, 11) => {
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
            (EventType::Read, 20) => {
                log_narration(
                    world,
                    "낡은 광학 시술 의자. 며칠 전 차 실장의 의뢰를 받은 직후, 서진이 여기서 군용 신경 복구 시술을 받았다.",
                );
            }
            (EventType::Action, 21) => {
                set_flag(world, city_flags::NERVE_SEAL_KNOWN, true);
                log_event(world, "> [생체 스캔 결과] 시신경 접합부 100% 복구 / 주의: 미등록 '시한 신경 제어봉인' 감지!");
                log_monolog(
                    world,
                    "뭐라고? 내 신경을 고쳐 주면서 동시에 시한 제어봉인을 심어 놓았단 말인가... 차 실장, 역시 나를 목줄에 묶어 둘 셈이었군. 선우 백탑 4층 연구동에 해제 코드가 있을지도 모른다.",
                );
                discover_kw(world, "신경 봉인");
            }
            _ => {}
        }
    }

    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let q = question.trim();
        if npc_id == 0 {
            set_flag(world, city_flags::MET_DR_HA, true);
            if q == "hello" {
                return Some("왔나, 서진. 광선망 감각은 돌아왔겠지. 그런데 네 목덜미에 박힌 물건... 스캔 단말을 한번 찍어 보는 게 좋을 거다.".to_string());
            }
            if q.contains("신경") || q.contains("봉인") || q.contains("차 실장") {
                set_flag(world, city_flags::NERVE_SEAL_KNOWN, true);
                discover_kw(world, "신경 봉인");
                return Some("차 실장이 가져온 군용 모듈 안에 {신경 봉인} 장치가 섞여 있었어. 작전을 배신하면 다시 신경이 마비되도록 설계된 족쇄지. 해제 키는 원제작사인 {선우 백탑} 4층 신경 공학 연구동에만 있을 거다.".to_string());
            }
            if q.contains("연화") || q.contains("암호") {
                return Some("연화 그 아이가 며칠 전 와서 이상한 칩을 감정해 달라고 했지. 고대 {선우 가문}의 지하 공명 금고에서 쓰는 파장이었어. 지하 폐쇄선의 {오 반장}이라면 그 문 위치를 알 걸세.".to_string());
            }
            if q.contains("회선") || q.contains("백야") {
                return Some("네 {위상 접선기}는 정상 작동한다. 다만 무리해서 방벽에 정면 충돌하지 마. 강 선생 꼴이 나고 싶지 않다면.".to_string());
            }
            return Some("건강 챙겨, 서진. 빈민가에선 몸이 유일한 재산이니까.".to_string());
        }
        None
    }

    fn on_use_item(
        &mut self,
        world: &mut World,
        item_id: u32,
        target_pos: Option<(u32, u32)>,
        npc_id: Option<u32>,
    ) -> bool {
        if item_id == city_items::PHASE_TERMINAL && target_pos == Some((21, 1)) {
            self.on_event(world, EventType::Action, 21);
            return true;
        }
        handle_common_city_tool(world, item_id, npc_id)
    }
}
