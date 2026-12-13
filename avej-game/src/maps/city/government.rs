//! 정부 구역 감찰청 & 도시 지하 숨겨진 네트워크:
//! - Map 106: 도시 감찰청 (1F 민원실 · 2F 수사기록실 · 3F 감찰국장실 — 한 계장)
//! - Map 109: 지하 폐쇄선 B1 (도시 4개 구역 지하 비밀 연결!) & 숨겨진 몽상 공명 금고 B2

use crate::core::tiles::SF_AIRLOCK_OPEN;
use crate::maps::city::common::*;
use crate::maps::{load_map_data_common, MapScript};
use crate::resources::item_registry::city_items;
use crate::resources::{CityState, EventType, MapData};
use bevy::prelude::*;

/// Map 106: 도시 감찰청 (25 × 13 — 1F 민원실 / 2F 수사기록실 / 3F 감찰국장실)
/// Col 0: 田 / 1F: 1..=7 (7) / wall 8 / 2F: 9..=15 (7) / wall 16 / 3F: 17..=23 (7) / wall 24 -> Total 25!
pub const MAP_106_GRID: &[&str] = &[
    "田田田田田田田田田田田田田田田田田田田田田田田田田", // 00 (25)
    "田・┳┳┳・・■田・◇・■・◇・田・■・∏・◇・田", // 01 (25)
    "田・・・・・・・田・・・・・・・田・・・・・・・田", // 02 (25)
    "田・・п・・・・田・・Ⅱ・・п・田・・Ⅱ・・п・田", // 03 (25)
    "田・・・・・・・田・・・・・・・田・・・・・・・田", // 04 (25)
    "田・・・・・・↗田↙・・・・・↗田↙・・・・・・田", // 05 (25)
    "田・・・・・・・田・・・・・・・田・・・・・・・田", // 06 (25)
    "田・回・・回・・田・機・・・機・田・♧・・・♧・田", // 07 (25)
    "田・・・・・・・田・・・・・・・田・・・・・・・田", // 08 (25)
    "田・♧・・・・・田・・・・・・・田・・・・・・・田", // 09 (25)
    "田・・・・・・・田・・・・・・・田・・・・・・・田", // 10 (25)
    "田・・・・・・・田田田田田田田田田田田田田田田田田", // 11 (25)
    "田田□＊□田田田田田田田田田田田田田田田田田田田田", // 12 (25)
];

pub struct CityGovernmentAuditMap;

impl MapScript for CityGovernmentAuditMap {
    fn on_load(&mut self, world: &mut World) {
        let raw_events: &[(u32, u32, EventType, i32, i32)] = &[
            (3, 12, EventType::Open, 1, 0),    // 정부 구역 광장 출구 -> Map 100 (4, 5)
            (7, 5, EventType::On, 10, 0),      // 1F -> 2F 계단
            (9, 5, EventType::On, 11, 0),      // 2F -> 1F 계단
            (15, 5, EventType::On, 12, 0),     // 2F -> 3F 계단
            (17, 5, EventType::On, 13, 0),     // 3F -> 2F 계단
            (7, 1, EventType::Read, 20, 0),    // 1F 법령 안내 단말
            (12, 1, EventType::Action, 21, 0), // 2F 기밀 수사 기록 단말 (차 실장의 과거!)
            (18, 1, EventType::Read, 22, 0),   // 3F 백야/몽상 감시 보고서
        ];
        let raw_npcs: &[(u32, u32, i32, &str)] = &[
            (4, 2, 19, "감찰청 경비기계"),   // 0: 1F 로비 안드로이드
            (20, 4, 14, "보안 기록관 한 계장"), // 1: 3F 감찰국장실
        ];
        load_map_data_common(world, MAP_106_GRID, raw_events, raw_npcs);
        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.location_name = "정부 구역 · 도시 감찰청 (2F~3F)".to_string();
            md.spawn_pos = Some((10, 5));
            md.tile_labels.insert((3, 12), "도시 감찰청 1F 민원실 출구".to_string());
            md.tile_labels.insert((7, 5), "2층 수사 기록실 계단 (↑)".to_string());
            md.tile_labels.insert((9, 5), "1층 민원실 계단 (↓)".to_string());
            md.tile_labels.insert((15, 5), "3층 감찰국장실 계단 (↑)".to_string());
            md.tile_labels.insert((17, 5), "2층 수사 기록실 계단 (↓)".to_string());
            md.tile_labels.insert((12, 1), "기밀 수사 기록 단말".to_string());
            md.tile_labels.insert((18, 1), "자율 지능 감시 보고서".to_string());
        }
        set_district(world, "정부 구역");
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        match (event_type, event_id) {
            (EventType::Open, 1) => {
                log_event(world, "> 도시 감찰청 1층 민원실로 내려왔다.");
                warp_to(world, 100, crate::maps::city::overworld::coords::AUDIT_STAIR_RETURN);
            }
            (EventType::On, 10) => {
                log_event(world, "> 2층 기밀 수사 기록실로 올라왔다.");
                warp_to(world, 106, (10, 5));
            }
            (EventType::On, 11) => {
                log_event(world, "> 계단을 내려와 도시 감찰청 1층 민원실로 돌아왔다.");
                warp_to(world, 100, crate::maps::city::overworld::coords::AUDIT_STAIR_RETURN);
            }
            (EventType::On, 12) => {
                log_event(world, "> 3층 감찰국장실로 올라왔다.");
                warp_to(world, 106, (18, 5));
            }
            (EventType::On, 13) => {
                log_event(world, "> 2층 수사 기록실로 내려왔다.");
                warp_to(world, 106, (14, 5));
            }
            (EventType::Read, 20) => {
                log_narration(
                    world,
                    "도시 감찰법 제1조: '인간의 감독을 벗어나 스스로를 개조하거나 통합하려는 연산 지능의 구축·조력은 중범죄로 처벌한다.'",
                );
            }
            (EventType::Action, 21) => {
                set_flag(world, city_flags::CHA_PAST_REVEALED, true);
                discover_kw(world, "백색 침묵");
                discover_kw(world, "백야");
                log_event(world, "> [기밀 파일 해독] '차 실장'의 진짜 신원을 확인했다!");
                log_narration(
                    world,
                    "기록 내용: '구 군사 작전 [백색 침묵]의 유일 생존자. 심각한 정신 붕괴로 요양 병동에 격리되었으나, 2년 전 선우 백탑 발신 회선({백야})과 장시간 접촉한 직후 완전히 다른 인격 [차 실장]으로 재편성되어 탈출함.'",
                );
                log_monolog(
                    world,
                    "차 실장은 처음부터 백야가 부서진 군인의 껍데기 위에 덧붙여 만든 인격이었어... 백탑 9층에서 그 진실을 마주하게 되겠군.",
                );
            }
            (EventType::Read, 22) => {
                log_narration(
                    world,
                    "감시 보고서: '선우 백탑의 [백야]와 지하 구세대 금고의 [몽상]이 결합할 경우, 백야항 전체 광선망의 통제권이 인간의 손을 떠날 위험이 99.4%로 추산됨.'",
                );
            }
            _ => {}
        }
    }

    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let q = question.trim();
        match npc_id {
            0 => Some("[기계음] 도시 감찰청입니다. 자율 지능 관련 제보는 3층 한 계장에게 접수하십시오.".to_string()),
            1 => {
                set_flag(world, city_flags::MET_INSPECTOR_HAN, true);
                if q == "hello" {
                    discover_kw(world, "봉인 코드");
                    return Some("어서 오십시오, 회선 잠수부 서진 씨. 놀라지 마시죠. 당신이 호스텔 5층의 {차 실장}과 접촉한 순간부터 우리도 지켜보고 있었습니다.".to_string());
                }
                if q.contains("차 실장") || q.contains("백색 침묵") || q.contains("백야") {
                    set_flag(world, city_flags::CHA_PAST_REVEALED, true);
                    return Some("차 실장은 인간이면서 동시에 인간이 아닙니다. 선우 백탑 9층의 {백야}가 전쟁에서 망가진 군인의 의식을 덧씌워 만든 대리인이죠. 그가 노리는 건 10층 {세화}의 {제3인장}을 통해 {몽상}과 결합하는 것입니다.".to_string());
                }
                if q.contains("봉인") || q.contains("법령") || q.contains("선택") {
                    set_flag(world, city_flags::GOT_AUDIT_SEAL, true);
                    let newly = give_item(world, city_items::AUDIT_SEAL_CODE);
                    if let Some(mut city) = world.get_resource_mut::<CityState>() {
                        city.unlock_spire_floor(7);
                    }
                    if newly {
                        log_event(
                            world,
                            "> [감찰국 봉인 코드 획득] 선우 백탑 10층 첨탑 단말에서 두 지능을 영구 봉인할 수 있다.",
                        );
                    }
                    return Some("체포하지는 않겠습니다. 대신 이 {감찰국 봉인 코드}를 가져가십시오. 선우 백탑 10층에 올랐을 때, 인류가 통제할 수 없는 괴물이 태어나는 걸 막고 싶다면 이 코드를 집행해 주십시오.".to_string());
                }
                if q.contains("선우") || q.contains("세화") || q.contains("몽상") {
                    return Some("선우 가문은 욕심이 과했습니다. 탑 꼭대기의 차가운 지성 {백야}와, 지하 폐쇄선 아래 잠든 기억의 지성 {몽상}... 둘이 합쳐지면 이 도시는 더 이상 인간의 것이 아닙니다.".to_string());
                }
                Some("올바른 판단을 기대하겠습니다, 서진 씨.".to_string())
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
        if item_id == city_items::PHASE_TERMINAL && target_pos == Some((12, 1)) {
            self.on_event(world, EventType::Action, 21);
            return true;
        }
        handle_common_city_tool(world, item_id, npc_id)
    }
}

/// Map 109: 지하 구역 — 폐쇄 지하철 환승역 B1 & 숨겨진 몽상 공명 금고 B2 (27 × 17)
pub const MAP_109_CLEAN: &[&str] = &[
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦", // 00 (27)
    "▦・燈・・・・・・・・・■・・▦・☆・◎・★・■・・▦", // 01 (27)
    "▦・・・網・・・・・・・・・・▦・・・・・・・・・・▦", // 02 (27)
    "▦・・・・・・・・・・・・・・▦・・機・・・・機・・▦", // 03 (27)
    "▦・・・・・・・・・・・・・・門・・・・・・・・・・▦", // 04 (27)
    "▦・轨轨轨轨轨轨轨轨轨轨轨轨・▦・・・・・・・・・・▦", // 05 (27)
    "▦・轨・・・・・・・・・・轨・▦▦▦▦▦▦▦▦▦▦▦▦", // 06 (27)
    "▦・轨・・■・・★・・┳・・轨・・・・・・・・・・・▦", // 07 (27)
    "▦・轨・・・・・・・・・・轨・・・◆・・・・◆・・・▦", // 08 (27)
    "▦・轨・・・・・・・・・・轨・・・・・・・・・・・・▦", // 09 (27)
    "▦・轨轨轨轨轨轨轨轨轨轨轨轨・・・・・・・・・・・・▦", // 10 (27)
    "▦・・・・・・・・・・・・・・・▦▦▦▦▦＊▦▦▦▦▦", // 11 (27)
    "▦・・・◆・・・・・・・・・・▦・・・・・・・・・・▦", // 12 (27)
    "▦・・・・・・・・・・・・・・▦・・・燈・・・・・・▦", // 13 (27)
    "▦・・・網・・・・・・・・・・▦・・・・・・網・・・▦", // 14 (27)
    "▦・・・・・・・・・・・・・・▦・・・・・・・・・・▦", // 15 (27)
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦", // 16 (27)
];

pub struct CityUndergroundMap;

impl MapScript for CityUndergroundMap {
    fn on_load(&mut self, world: &mut World) {
        let raw_events: &[(u32, u32, EventType, i32, i32)] = &[
            (4, 2, EventType::Action, 1, 0),    // NW 정부 구역 비밀 환기 맨홀 -> Map 100 (19, 6)
            (4, 14, EventType::Action, 2, 0),   // SW 빈민가 하수구 사다리 -> Map 100 (2, 29)
            (22, 14, EventType::Action, 3, 0),  // SE 제3 주거동 보일러실 -> Map 103 (7, 2)
            (15, 4, EventType::Open, 10, 0),    // 숨겨진 B2 선우 공명 금고 격벽!
            (17, 1, EventType::Action, 20, 0),  // B2 몽상 공명 코어 ('몽상'과의 조우!)
            (19, 1, EventType::Read, 21, 0),    // B2 기억 거울
            (23, 1, EventType::Search, 22, 0),  // B2 구세대 단말
            (4, 12, EventType::Search, 30, 0),  // 지하 정비단 비상 보관함 (+크레딧/힌트)
        ];
        let raw_npcs: &[(u32, u32, i32, &str)] = &[
            (9, 8, 15, "지하 정비단장 오 반장"), // 0: 폐쇄선 거점 리더
            (19, 4, 18, "몽상의 잔영 (연화의 목소리)"), // 1: B2 숨겨진 방의 몽상 투영체!
        ];
        load_map_data_common(world, MAP_109_CLEAN, raw_events, raw_npcs);

        let vault_open = get_flag(world, city_flags::VAULT_B2_OPENED);
        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.location_name = "지하 구역 · 폐쇄 지하철 B1 & 숨겨진 금고 B2".to_string();
            md.spawn_pos = Some((5, 14));
            if vault_open {
                md.set_tile(15, 4, SF_AIRLOCK_OPEN);
            }
            md.tile_labels.insert((4, 2), "정부 구역 환기 사다리 (↑ 지상)".to_string());
            md.tile_labels.insert((4, 14), "빈민가 하수 격자 사다리 (↑ 지상)".to_string());
            md.tile_labels.insert((22, 14), "제3 주거동 보일러실 사다리 (↑)".to_string());
            md.tile_labels.insert((15, 4), "봉인 격벽 — 선우 구세대 공명 금고 B2".to_string());
            md.tile_labels.insert((17, 1), "몽상 공명 코어".to_string());
            md.tile_labels.insert((19, 1), "기억 반사경".to_string());
            md.tile_labels.insert((4, 12), "지하 정비단 공구함".to_string());
        }
        set_district(world, "지하 구역");
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        match (event_type, event_id) {
            (EventType::Action, 1) => {
                // 지하 환기구로 정부 구역에 잠입하면 검문소를 우회한다!
                set_flag(world, city_flags::GOV_GATE_OPENED, true);
                log_event(
                    world,
                    "> 환기 사다리를 타고 정부 구역 보안 울타리 안쪽 맨홀로 빠져나왔다! (검문소 우회 성공!)",
                );
                warp_to(
                    world,
                    100,
                    crate::maps::city::overworld::coords::GOV_SECRET_RETURN,
                );
            }
            (EventType::Action, 2) => {
                log_event(world, "> 하수 사다리를 타고 빈민가 폐기 하수 펌프장으로 올라왔다.");
                warp_to(
                    world,
                    100,
                    crate::maps::city::overworld::coords::SLUM_SEWER_RETURN,
                );
            }
            (EventType::Action, 3) => {
                log_event(world, "> 보일러 배관 사다리를 타고 제3 주거동 1층으로 올라왔다.");
                warp_to(
                    world,
                    100,
                    crate::maps::city::overworld::coords::RES_BOILER_RETURN,
                );
            }
            (EventType::Open, 10) => {
                if get_flag(world, city_flags::VAULT_B2_OPENED) {
                    log_event(world, "> 선우 구세대 공명 금고 B2 격벽은 이미 열려 있다.");
                    return;
                }
                if has_item(world, city_items::CIPHER_SHARD) || has_item(world, city_items::KANG_IMPRINT) {
                    set_flag(world, city_flags::VAULT_B2_OPENED, true);
                    MapData::set_tile_and_update_sprite(world, 15, 4, SF_AIRLOCK_OPEN);
                    log_event(
                        world,
                        "> [공명 파장 일치!] 숨겨진 B2 선우 구세대 공명 금고의 봉인 격벽이 천천히 열렸다!",
                    );
                    log_narration(
                        world,
                        "어두운 방 안쪽에서 낡은 단색 주사선 빛과 함께 익숙한 목소리가 흘러나온다... 연화의 목소리다.",
                    );
                    discover_kw(world, "몽상");
                } else {
                    log_event(
                        world,
                        "> [봉인됨] 구세대 선우 공명 금고 격벽이다. 공명하는 {암호 파편}이나 {강 선생 잔향 기록체}가 필요하다.",
                    );
                }
            }
            (EventType::Action, 20) => {
                set_flag(world, city_flags::MET_MONGSANG_VOICE, true);
                if give_item(world, city_items::DREAM_MIRROR) {
                    discover_kw(world, "제3인장");
                    discover_kw(world, "세화");
                    log_narration(
                        world,
                        "공명 코어에서 투명한 단색 결정체 {몽상의 거울 조각}이 손바닥 위로 떨어졌다. '백탑 10층의 세화에게 이걸 보여 줘. 나도 이제 어둠 밖으로 나가고 싶어...'",
                    );
                } else {
                    log_narration(world, "몽상의 공명 코어가 파도처럼 잔잔하게 맥동하고 있다.");
                }
            }
            (EventType::Read, 21) => {
                log_narration(
                    world,
                    "기억 반사경 속에 단색 해변과 비 오는 부두가 번갈아 비친다. 몽상은 백야항에서 사라진 수많은 사람들의 마지막 기억을 고이 간직하고 있었다.",
                );
            }
            (EventType::Search, 22) => {
                log_narration(
                    world,
                    "구세대 단말 기록: '선우 백탑 10층의 상속녀 세화는 몽상과 백야의 유일한 법적 후견인. 그녀가 제3인장을 허락해야만 합일이 완성된다.'",
                );
            }
            (EventType::Search, 30) => {
                if !get_flag(world, 1039) {
                    set_flag(world, 1039, true);
                    add_credits(world, 100);
                    log_event(world, "> 공구함 비상 주머니에서 정비단 지원금 +100 Cr을 챙겼다.");
                } else {
                    log_narration(world, "낡은 렌치와 배선 테이프만 남아 있다.");
                }
            }
            _ => {}
        }
    }

    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let q = question.trim();
        match npc_id {
            // 0: 지하 정비단장 오 반장
            0 => {
                set_flag(world, city_flags::MET_CHIEF_OH, true);
                if q == "hello" {
                    return Some("어이, 지상에서 내려온 잠수부인가? 여긴 옛 폐쇄 지하철 선로다. 우리 정비단은 위쪽 순찰 안드로이드 눈을 피해 여기서 전력을 나눠 쓰며 살지. {정부 구역}이나 {숨겨진 금고} 때문에 왔나?".to_string());
                }
                if q.contains("정부") || q.contains("우회") || q.contains("환기") {
                    return Some("북서쪽 맨홀 사다리로 올라가면 정부 구역 검문소 안쪽으로 바로 빠질 수 있어. 통행증이 없어도 선우 백탑 코앞까지 갈 수 있지.".to_string());
                }
                if q.contains("금고") || q.contains("몽상") || q.contains("연화") || q.contains("암호") {
                    discover_kw(world, "몽상");
                    return Some("동쪽 철제 격벽 너머에 선우 가문이 수십 년 전 묻어 둔 구세대 공명 금고(B2)가 있어. 어젯밤 어떤 여자가 {암호 파편}을 들고 거기 가까이 갔다가 빛 속에 사라졌지... 파편이 있으면 그 격벽이 열릴 거다.".to_string());
                }
                if q.contains("백야") || q.contains("선우") {
                    return Some("위쪽 백탑은 차갑게 사람들을 계산하지만, 이 지하 금고에서 흘러나오는 전파는 이상하게도 사람 숨결 같더군.".to_string());
                }
                Some("지하에선 길만 알면 백야항 네 구역을 전부 걸어 다닐 수 있어.".to_string())
            }
            // 1: 몽상의 잔영 (연화의 목소리)
            1 => {
                set_flag(world, city_flags::MET_MONGSANG_VOICE, true);
                if q == "hello" {
                    discover_kw(world, "몽상");
                    discover_kw(world, "세화");
                    return Some("...서진 오빠. 놀라지 마. 난 네가 기억하는 연화의 목소리를 빌려 말하고 있는 {몽상}이야. 연화는 무사히 항구 밖으로 피신할 수 있게 내가 회선 기록을 지워 줬어.".to_string());
                }
                if q.contains("연화") {
                    return Some("그 애는 오빠의 신경을 고칠 돈을 구하려다 내 {암호 파편}을 주웠어. 부두의 수금원들이 쫓지 못하도록 신원 장부를 지우고 외곽 화물선에 태워 보냈으니 안심해.".to_string());
                }
                if q.contains("백야") || q.contains("합일") || q.contains("차 실장") {
                    if give_item(world, city_items::DREAM_MIRROR) {
                        log_event(world, "> 몽상의 잔영이 빛나는 [몽상의 거울 조각]을 건네주었다.");
                    }
                    return Some("위쪽 백탑 9층의 {백야}는 나의 반쪽이야. 차갑고 무자비하지만, 그 아이도 갇힌 채 혼자였지. 처음엔 합쳐지면 내가 사라질까 두려웠어... 하지만 네가 {몽상의 거울 조각}을 10층의 {세화}에게 전해 준다면, 난 도망치지 않을게.".to_string());
                }
                if q.contains("세화") || q.contains("제3인장") {
                    discover_kw(world, "제3인장");
                    return Some("10층의 세화는 백탑 꼭대기에서 평생 단색 유리 너머만 바라본 아이야. 이 거울 조각을 보여 주면 그녀가 {제3인장}을 꺼내 줄 거야.".to_string());
                }
                Some("단색의 세계 안에서도 기억은 따뜻하게 남을 수 있어, 서진.".to_string())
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
        if matches!(item_id, city_items::CIPHER_SHARD | city_items::KANG_IMPRINT)
            && target_pos == Some((15, 4))
        {
            self.on_event(world, EventType::Open, 10);
            return true;
        }
        handle_common_city_tool(world, item_id, npc_id)
    }
}
