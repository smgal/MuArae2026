//! 데모 Map 4: 거주 숙소동 (주민 개인실 4곳: 베른 · 엘렌 · 마라 · 도란) (25 x 15)
//!
//! - 북서 (4A) 베른의 개인실: {베른의 숙소 열쇠}로 개방 -> {베른의 봉인 편지} & 03:25 {기억 버퍼} 거울 흔적
//! - 북동 (4B) 엘렌의 개인실: {엘렌의 메모 수첩} (도란의 야간 에어락 감시 + 03:35 보관실 자백 단서)
//! - 남서 (4C) 마라의 개인실: {황동 플랜지 조각} (알리바이 붕괴 물리 증거) & 숨겨진 #00 폐 통 사물함
//! - 남동 (4D) 도란의 대기실: 침대도 폐 통도 없는 텅 빈 공백의 방 + 감시 데몬 대기 단말!

use crate::maps::demo::common::{
    barometer_open_air_radar, demo_flags, get_flag, give_item, has_item, log_event, log_monolog,
    log_narration, prism_mirror_self_inspect, set_flag, tuning_rod_ambient_listen,
};
use crate::maps::MapScript;
use crate::resources::item_registry::demo_items;
use crate::resources::{EventType, MapData, MapTransition, MysteryState};
use bevy::prelude::*;

/// Map 4: 25열 x 15행 (모든 행 정확히 25자)
pub const MAP_DATA: &[&str] = &[
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",                     // 0
    "▦Œ　◎　○　∏▦　↖↖　▦★　≡　Œ　◇▦▦▦▦",             // 1
    "▦　　　　　　　▦　　　　▦　　　　　　　▦▦▦▦",   // 2
    "▦◇　　　　　　□　　　　□　　　　　　　▦▦▦▦",    // 3
    "▦　　　　　　　▦　　　　▦　　　　　∏　▦▦▦▦",    // 4
    "▦▦▦□▦！▦▦▦　　　　▦▦▦＃▦□▦▦▦▦▦▦",               // 5
    "▦　　　　　　　　　　　　　　　　　　　　▦▦▦▦", // 6
    "▦　　─────────────────　▦▦▦▦",                  // 7
    "▦　　　　　　　　　　　　　　　　　　　　▦▦▦▦", // 8
    "▦▦▦□▦＃▦▦▦　　　　▦▦▦＊▦□▦▦▦▦▦▦",               // 9
    "▦　　　　　　　▦　　　　▦　　　　　　　▦▦▦▦",   // 10
    "▦★　　　　　　□　　　　□　　　■　　　▦▦▦▦",     // 11
    "▦　　　　　　　▦　　　　▦　　　　　　　▦▦▦▦",   // 12
    "▦◆　　Œ　＠　▦　　　　▦　　　　　　　▦▦▦▦",     // 13
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",                     // 14
];

const MAP_EVENTS: &[(u32, u32, EventType, i32, i32)] = &[
    // 북쪽 복귀 통로 -> Map 1 중앙 회랑
    (10, 1, EventType::On, 1, 400),
    (11, 1, EventType::On, 1, 400),
    (10, 1, EventType::Action, 1, 400),
    (11, 1, EventType::Action, 1, 400),
    // 4A: 베른의 개인실 (북서)
    (5, 5, EventType::Open, 10, 401),   // 잠긴 베른 개인실 문
    (7, 1, EventType::Search, 11, 402), // 베른 개인 책상 -> 베른의 봉인 편지
    (3, 1, EventType::Read, 12, 403),   // 벽면 대형 거울 (프리즘 거울 -> 03:25 기억 버퍼)
    (5, 1, EventType::Read, 13, 409),   // 03:39 멈춘 회중시계
    (1, 1, EventType::Read, 14, 410),   // 베른의 침대
    // 4B: 엘렌의 개인실 (북동)
    (14, 1, EventType::Search, 20, 404), // 엘렌 개인 서랍대 -> 엘렌의 메모 수첩
    (16, 1, EventType::Search, 21, 405), // 엘렌 방 환기구
    (20, 1, EventType::Read, 22, 411),   // 엘렌의 개인 서가
    // 4C: 마라의 개인실 (남서)
    (1, 11, EventType::Search, 30, 406), // 황동 절삭 작업대 -> 황동 플랜지 조각
    (1, 13, EventType::Search, 31, 407), // 잠긴 공구 사물함 (#00 폐 통 흔적)
    (6, 13, EventType::Read, 32, 412),   // 마라의 폐 통 거치대
    // 4D: 도란의 대기실 (남동 — 텅 빈 공백의 방!)
    (17, 11, EventType::Action, 40, 408), // 도란의 대기 단말
    (17, 11, EventType::Read, 40, 408),
];

const MAP_NPCS: &[(u32, u32, i32, &str)] = &[];

pub struct DemoMap4Quarters;

impl MapScript for DemoMap4Quarters {
    fn on_load(&mut self, world: &mut World) {
        crate::maps::load_map_data_common(world, MAP_DATA, MAP_EVENTS, MAP_NPCS);

        let verrn_unlocked = get_flag(world, demo_flags::VERRN_ROOM_UNLOCKED);
        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.location_name = "거주 숙소동 (개인실 구역)".to_string();
            md.spawn_pos = Some((10, 2));

            if verrn_unlocked {
                md.set_tile(5, 5, 41); // 열린 잠금 문
            }

            let labels: &[((u32, u32), &str)] = &[
                ((10, 1), "북쪽 통로 (중앙 회랑)"),
                ((11, 1), "북쪽 통로 (중앙 회랑)"),
                ((5, 5), "베른의 개인실 문"),
                ((7, 1), "베른의 개인 책상"),
                ((3, 1), "벽면 대형 거울"),
                ((5, 1), "멈춘 회중시계"),
                ((1, 1), "베른의 침대"),
                ((16, 5), "엘렌의 개인실 문"),
                ((14, 1), "엘렌의 서랍대"),
                ((16, 1), "숙소 환기구"),
                ((20, 1), "엘렌의 장부 서가"),
                ((5, 9), "마라의 개인실 문"),
                ((1, 11), "황동 절삭 작업대"),
                ((1, 13), "마라의 공구 사물함"),
                ((6, 13), "예비 폐 통 거치대"),
                ((16, 9), "도란의 대기실 문"),
                ((17, 11), "도란의 대기 단말"),
            ];
            for &(pos, name) in labels {
                md.tile_labels.insert(pos, name.to_string());
            }
        }

        if world.resource::<MysteryState>().is_prologue() {
            set_flag(world, demo_flags::PROLOGUE_MET_OTHERS, true);
        }

        if !get_flag(world, demo_flags::MAP4_VISITED) {
            set_flag(world, demo_flags::MAP4_VISITED, true);
            log_narration(
                world,
                "제4구역 거주 숙소동이다. 북서에 {베른}, 북동에 {엘렌}, 남서에 {마라}, 남동에 보안관 {도란}의 개인실이 마주 보고 있다.",
            );
        }
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        let is_prologue = world.resource::<MysteryState>().is_prologue();

        match (event_type, event_id) {
            // 북쪽 통로 -> Map 1 중앙 회랑 복귀
            (EventType::On | EventType::Action, 1) => {
                log_event(world, "> 북쪽 복도를 지나 중앙 회랑으로 돌아간다.");
                world
                    .resource_mut::<MapTransition>()
                    .schedule(1, Some((10, 12)));
            }

            // 4A: 베른의 개인실 문 (열쇠 필요!)
            (EventType::Open, 10) => {
                if get_flag(world, demo_flags::VERRN_ROOM_UNLOCKED) {
                    let cur = world.resource::<MapData>().get_tile(5, 5).unwrap_or(40);
                    MapData::set_tile_and_update_sprite(world, 5, 5, cur ^ 1);
                    return;
                }
                if has_item(world, demo_items::VERRN_ROOM_KEY) {
                    set_flag(world, demo_flags::VERRN_ROOM_UNLOCKED, true);
                    MapData::set_tile_and_update_sprite(world, 5, 5, 41);
                    log_event(
                        world,
                        "> {베른의 숙소 열쇠}로 베른 개인실의 잠금을 풀었다! 문이 열리며 서늘한 종이 냄새가 흐른다.",
                    );
                } else {
                    log_event(world, "> 베른의 개인실 문은 굳게 잠겨 있다.");
                    if is_prologue {
                        log_narration(
                            world,
                            "박사님이 허락 없이 들어가긴 어렵다. 먼저 중앙 회랑의 베른 박사와 엘렌 쪽을 순찰해 보자.",
                        );
                    } else {
                        log_monolog(
                            world,
                            "열쇠가 필요하다. 아까 베른이 '해부용 반사경과 프리즘 거울을 믿으라'고 했는데, 해부실 반사경 주변을 조사([S] / 프리즘 거울)해 보자.",
                        );
                    }
                }
            }

            // 베른 개인 책상 -> 베른의 봉인 편지 획득!
            (EventType::Search, 11) => {
                if !get_flag(world, demo_flags::VERRN_LETTER_TAKEN) {
                    set_flag(world, demo_flags::VERRN_LETTER_TAKEN, true);
                    give_item(world, demo_items::VERRN_SEALED_LETTER);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(1.0, 1.2, 1.5);
                    log_narration(
                        world,
                        "책상 서랍 깊숙한 곳에서 밀랍으로 봉인된 '{베른의 봉인 편지}'를 발견했다! 겉봉에 '03:40에 눈을 뜰 너에게'라 적혀 있다.",
                    );
                    log_monolog(
                        world,
                        "[Z]로 '베른의 봉인 편지'를 펼쳐 읽어 보자. 아까 03:25 프롤로그의 비밀이 담겨 있을지도 모른다...",
                    );
                } else {
                    log_event(world, "> 책상 서랍에는 텅 빈 밀랍 조각만 남아 있다.");
                }
            }

            // 베른 방 대형 거울
            (EventType::Read, 12) => {
                log_event(world, "> 베른의 개인실 벽면 거울을 들여다보았다.");
                log_narration(
                    world,
                    "거울 하단에 미세한 광학 포트가 숨겨져 있다. [Z] {프리즘 거울}을 대면 숨겨진 기록을 비춰 볼 수 있겠다.",
                );
            }

            // 03:39 멈춘 회중시계
            (EventType::Read, 13) => {
                log_event(world, "> 탁자 위의 황동 회중시계가 03:39 정각에 멈춰 있다.");
                log_narration(
                    world,
                    "뒷면 뚜껑에 작은 글씨가 새겨져 있다: '03:25 ~ 03:38 기억 버퍼 동기화 종료 시각.'",
                );
            }

            // 베른의 침대
            (EventType::Read, 14) => {
                log_event(world, "> 베른의 침대는 며칠째 손을 대지 않은 듯 반듯하다.");
                log_narration(
                    world,
                    "베개 밑에 구겨진 설계 도면 조각이 삐져나와 있다: '지하 저장조 0호기 솔 — 스냅샷 압축률 99.4%'.",
                );
            }

            // 4B: 엘렌의 서랍대 -> 엘렌의 메모 수첩 획득!
            (EventType::Search, 20) => {
                if is_prologue {
                    log_event(
                        world,
                        "> 서기관 엘렌의 서랍대다. 남의 개인 물건을 함부로 뒤질 순 없다.",
                    );
                    return;
                }
                if !get_flag(world, demo_flags::ELLEN_DIARY_TAKEN) {
                    set_flag(world, demo_flags::ELLEN_DIARY_TAKEN, true);
                    give_item(world, demo_items::ELLEN_DIARY);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(1.0, 1.0, 1.5);
                    log_narration(
                        world,
                        "서랍 안쪽 책갈피 사이에서 '{엘렌의 메모 수첩}'을 발견했다! 03:34의 기록과 도란에 대한 목격담이 적혀 있다.",
                    );
                    log_monolog(
                        world,
                        "수첩을 읽어 보고, 휴게실의 {엘렌}에게 [제시]하면 숨기고 있던 진심을 들을 수 있을 것이다!",
                    );
                } else {
                    log_event(world, "> 정갈하게 정리된 필기구만 남아 있다.");
                }
            }

            // 엘렌 방 환기구
            (EventType::Search, 21) => {
                set_flag(world, demo_flags::ELLEN_VENT_CHECKED, true);
                log_event(world, "> 엘렌의 개인실 북쪽 벽 환기구를 살폈다.");
                log_narration(
                    world,
                    "위층 중앙 회랑의 기록 보관실과 곧장 이어지는 통풍구다. 여기서 위쪽 발소리가 고스란히 들렸을 것이다.",
                );
            }

            // 엘렌의 서가
            (EventType::Read, 22) => {
                log_event(
                    world,
                    "> 엘렌의 개인 서가에는 제4구역의 3년 치 기압 연보가 꽂혀 있다.",
                );
                log_narration(
                    world,
                    "모든 책등이 오차 없이 수직으로 맞춰져 있다. 꼼꼼하고 겁이 많은 그녀의 성격이 그대로 묻어난다.",
                );
            }

            // 4C: 마라의 황동 절삭 작업대 -> 황동 플랜지 조각 획득!
            (EventType::Search, 30) => {
                if is_prologue {
                    log_event(
                        world,
                        "> 마라가 깎아 둔 황동 부품과 줄톱이 어지럽게 놓여 있다.",
                    );
                    log_narration(
                        world,
                        "갓 깎아 낸 황동 고리에 기묘한 역류 차단 홈이 파여 있다. 베른 박사가 부탁했다는 부품인가?",
                    );
                    return;
                }
                if !get_flag(world, demo_flags::MARA_FLANGE_TAKEN) {
                    set_flag(world, demo_flags::MARA_FLANGE_TAKEN, true);
                    give_item(world, demo_items::BRASS_FLANGE_SCRAP);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(1.0, 1.0, 1.5);
                    log_narration(
                        world,
                        "작업대 위 황동 가루 속에서 '{황동 플랜지 조각}'을 확보했다! 베른의 #07 폐 통 배출구를 막은 {역압} 밸브의 시제품이다!",
                    );
                    log_monolog(
                        world,
                        "이걸 동쪽 정비실의 {마라}에게 [제시]하면 빠져나갈 수 없을 것이다!",
                    );
                } else {
                    log_event(world, "> 황동 가루와 줄톱만 어지럽게 남아 있다.");
                }
            }

            // 마라의 공구 사물함
            (EventType::Search, 31) => {
                set_flag(world, demo_flags::MARA_LOCKER_00_FOUND, true);
                world
                    .resource_mut::<MysteryState>()
                    .advance_action(0.5, 0.8, 1.0);
                log_event(world, "> 마라의 개인 공구 사물함을 열어 보았다.");
                log_narration(
                    world,
                    "기름 걸레 밑에 충전소에서 사라졌던 무번호 폐 통 '#00'의 반출 꼬리표가 숨겨져 있다! 뒷면에 '해치 우회 감압 = 가운데 {밸브 B}'라 적혀 있다.",
                );
            }

            // 마라의 예비 폐 통 거치대
            (EventType::Read, 32) => {
                log_event(world, "> 마라의 예비 폐 통 거치대다.");
                log_narration(
                    world,
                    "기름때 묻은 빈 통들 옆에 베른 박사가 건넨 듯한 작은 쪽지가 붙어 있다: '마라, 늘 고맙네. 자네의 거친 손이 우리 모두의 숨을 지켜 주었어.'",
                );
            }

            // 4D: 도란의 대기실 단말 (충격적인 텅 빈 방!)
            (EventType::Action | EventType::Read, 40) => {
                set_flag(world, demo_flags::DORAN_ROOM_CHECKED, true);
                world
                    .resource_mut::<MysteryState>()
                    .advance_action(1.0, 1.5, 1.5);
                log_event(
                    world,
                    "> [도란의 대기 단말] 침대도 의자도 없는 텅 빈 방 가운데 단말만 켜져 있다.",
                );
                log_narration(
                    world,
                    "화면 로그: [개체 ID: WATCHDOG_DORAN] / 숙면 기록: 0건 / 아르곤 폐 통 교체 기록: 0건 / 대기 모드: 00:00 ~ 03:38.",
                );
                log_monolog(
                    world,
                    "잠도 자지 않고, 아르곤 폐 통도 갈지 않는 보안관... {도란}은 애초에 우리 같은 기압체가 아니다! [Z] {청동 기압계}로 이 방과 도란 본인을 계측해 봐야 한다!",
                );
            }

            _ => {}
        }
    }

    fn on_use_item(
        &mut self,
        world: &mut World,
        item_id: u32,
        target_pos: Option<(u32, u32)>,
        _npc_id: Option<u32>,
    ) -> bool {
        match item_id {
            // === 베른의 숙소 열쇠 ===
            demo_items::VERRN_ROOM_KEY => {
                if target_pos == Some((5, 5)) {
                    self.on_event(world, EventType::Open, 10);
                    true
                } else {
                    false
                }
            }

            // === 프리즘 거울 ===
            demo_items::PRISM_MIRROR => match target_pos {
                Some((3, 1)) => {
                    set_flag(world, demo_flags::VERRN_BUFFER_MIRROR_SEEN, true);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(1.0, 1.0, 1.5);
                    log_event(
                        world,
                        "> [프리즘 거울] 베른 개인실의 벽면 거울 광학 포트에 빛을 반사했다!",
                    );
                    log_narration(
                        world,
                        "숨겨진 단색 스캔라인 로그가 거울 표면에 떠오른다: 'FORK 04-K // MEMORY_BUFFER: 03:25~03:38 INJECTED // MEMORY_WIPE: 03:38~03:39'.",
                    );
                    log_monolog(
                        world,
                        "03:25부터 03:38까지의 기억이 '주입'되었다고?! 아까 내가 겪은 프롤로그 순찰 기억 전체가... 베른이 나에게 물려준 마지막 13분이었단 말인가?!",
                    );
                    true
                }
                None => {
                    prism_mirror_self_inspect(world);
                    true
                }
                _ => false,
            },

            // === 청동 기압계 ===
            demo_items::BAROMETER => match target_pos {
                Some((17, 11)) => {
                    set_flag(world, demo_flags::DORAN_ROOM_CHECKED, true);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(0.5, 1.0, 1.0);
                    log_event(
                        world,
                        "> [청동 기압계] 도란의 대기실 내부 공기를 정밀 계측했다.",
                    );
                    log_narration(
                        world,
                        "아르곤 배출 잔류 농도: 0.000%!! 이 방에서는 단 한 번도 기압체의 숨이 내쉬어진 적이 없다!",
                    );
                    true
                }
                Some((1, 13)) => {
                    set_flag(world, demo_flags::MARA_LOCKER_00_FOUND, true);
                    log_event(world, "> [청동 기압계] 마라의 공구 사물함 틈새에서 미세한 120 bar 잔압을 감지했다!");
                    log_narration(
                        world,
                        "안쪽에 무번호 고압 폐 통 '#00'을 보관했던 흔적이 선명하다!",
                    );
                    true
                }
                None => {
                    let (target, hint) = if !get_flag(world, demo_flags::DORAN_ROOM_CHECKED) {
                        (
                            (17, 11),
                            "남동쪽 도란의 대기실 쪽에 기묘한 호흡 공백(0.00%)이 느껴진다.",
                        )
                    } else if !get_flag(world, demo_flags::MARA_FLANGE_TAKEN) {
                        (
                            (1, 11),
                            "남서쪽 마라의 개인실에서 갓 깎은 황동과 아르곤 잔압이 느껴진다.",
                        )
                    } else {
                        (
                            (10, 1),
                            "북쪽 통로 너머 중앙 회랑과 동쪽 충전소로 돌아갈 수 있다.",
                        )
                    };
                    barometer_open_air_radar(world, target, hint);
                    true
                }
                _ => false,
            },

            // === 진동 청진봉 ===
            demo_items::TUNING_ROD => match target_pos {
                Some((16, 1)) => {
                    set_flag(world, demo_flags::ELLEN_VENT_CHECKED, true);
                    log_event(
                        world,
                        "> [진동 청진봉] 엘렌 개인실 환기구에 청진봉을 대 보았다.",
                    );
                    log_narration(
                        world,
                        "배관이 곧장 위층 기록 보관실로 이어진다. 03:35에 보관실 캐비닛이 잠기는 쇳소리가 여기까지 선명히 울렸을 것이다.",
                    );
                    true
                }
                Some((5, 5)) => {
                    log_event(
                        world,
                        "> [진동 청진봉] 베른 개인실 문 너머에 귀를 기울였다.",
                    );
                    log_narration(
                        world,
                        "안쪽은 고요하지만, 벽면 거울 뒤쪽에서 아주 미세한 스캔라인 공명음이 웅웅거리고 있다.",
                    );
                    true
                }
                Some((16, 9)) => {
                    log_event(
                        world,
                        "> [진동 청진봉] 도란의 대기실 문 너머 소리를 들었다.",
                    );
                    log_narration(
                        world,
                        "기압체의 호흡음은 없고, 오직 차가운 단말기 팬 돌아가는 소리만 일정하게 울린다.",
                    );
                    true
                }
                None => {
                    tuning_rod_ambient_listen(world);
                    true
                }
                _ => false,
            },

            _ => false,
        }
    }
}
