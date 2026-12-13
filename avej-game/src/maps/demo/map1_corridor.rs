//! 데모 Map 1: 제4 기압구역 중앙 회랑 & 베른의 해부실 (25 x 15)
//!
//! 2막 구조 지원:
//! - [프롤로그 03:25]: 수석 공학자 베른이 해부실에 살아 있는 NPC로 등장.
//!   베른·엘렌(및 동쪽 충전소/남쪽 숙소동)과 대화하며 인물 성격과 갈등 복선을 체감한 뒤
//!   중앙 회랑으로 돌아오면 03:38 에어락 봉쇄 -> 03:40 밀실 사건으로 급반전!
//! - [본편 수사 03:40~]: 베른의 정지 동체(†), 해부 일지, 반사경(-> 베른의 숙소 열쇠),
//!   보관실(04-K 승인서), 엘렌 2단계 심문, 동쪽(Map 2 충전소) & 남쪽(Map 4 거주 숙소동) 연결.

use crate::maps::demo::common::{
    barometer_open_air_radar, demo_flags, get_flag, give_item, has_item,
    is_prologue_ready_for_incident, log_event, log_monolog, log_narration,
    prism_mirror_self_inspect, set_flag, trigger_0340_incident, tuning_rod_ambient_listen,
};
use crate::maps::MapScript;
use crate::resources::item_registry::demo_items;
use crate::resources::{EventType, MapData, MapTransition, MysteryState};
use bevy::prelude::*;

/// Map 1: 25열 x 15행 (모든 행 정확히 25자)
pub const MAP_DATA: &[&str] = &[
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",                       // 0
    "▦★　†　◎　≡▦　　○　　▦◆　■　◇◇▦▦▦▦",              // 1
    "▦　　　　　　　▦　　　　　▦　　　　　　▦▦▦▦",     // 2
    "▦∏　　　　　　□　　　　　□　　　　　　▦▦▦▦",      // 3
    "▦　　　　　　　▦　　　　　▦　　　　　∏▦▦▦▦",      // 4
    "▦▦▦□▦＃▦▦▦　　　　　▦▦▦＃▦□▦▦▦▦▦",                // 5
    "▦　　　　　　　　　　　　　　　　　　　　▦　　▦", // 6
    "門　　────────────────　　開　↘▦",                // 7
    "▦　　　　　　　　　　　　　　　　　　　　▦　　▦", // 8
    "▦▦▦□▦＃▦▦□▦　　▦▦□▦＊▦▦▦▦▦▦▦▦",                   // 9
    "▦♀　　　　　　　▦　　▦　　　　　　≡　▦▦▦▦",       // 10
    "▦　　　　　　　　▦　　▦　　　　　　　　▦▦▦▦",     // 11
    "▦　〔‡〕　　∂　▦　　▦　　∏　　　ⅹ　▦▦▦▦",         // 12
    "▦　　　　　　　　▦↘↘▦　　　　　　　　▦▦▦▦",       // 13
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",                       // 14
];

const MAP_EVENTS: &[(u32, u32, EventType, i32, i32)] = &[
    // 베른의 해부실 (북서)
    (5, 5, EventType::Open, 1, 101),    // 해부실 창문형 문
    (3, 5, EventType::Read, 2, 121),    // 해부실 남쪽 관측 창문
    (8, 3, EventType::Read, 2, 121),    // 해부실 동쪽 관측 창문
    (3, 1, EventType::Search, 10, 102), // 베른의 정지된 동체 (수사 단계)
    (3, 1, EventType::Read, 10, 102),
    (1, 1, EventType::Search, 11, 104), // 금박 작업대 -> 베른의 해부 일지
    (5, 1, EventType::Read, 12, 106),   // 해부용 반사경
    (5, 1, EventType::Search, 12, 106),
    (7, 1, EventType::Search, 13, 105), // 배출 환기구
    (1, 3, EventType::Read, 14, 108),   // 실험 기록 책상
    // 중앙 회랑
    (11, 1, EventType::Read, 20, 107), // 세슘 벽시계
    (0, 7, EventType::Open, 21, 109),  // 출구 에어락
    (0, 7, EventType::Read, 21, 109),
    (23, 7, EventType::On, 22, 120), // 동쪽 통로 -> Map 2 충전소
    (23, 7, EventType::Action, 22, 120),
    (10, 13, EventType::On, 23, 123), // 남쪽 통로 -> Map 4 거주 숙소동
    (11, 13, EventType::On, 23, 123),
    (10, 13, EventType::Action, 23, 123),
    (11, 13, EventType::Action, 23, 123),
    // 프롤로그 순찰 완료 후 중앙 회랑 복귀 감지 트리거 (배관 바닥 타일)
    (10, 7, EventType::On, 25, 125),
    (11, 7, EventType::On, 25, 125),
    (12, 7, EventType::On, 25, 125),
    // 기록 보관실 (북동)
    (15, 1, EventType::Search, 30, 112), // 잠긴 보안 캐비닛
    (17, 1, EventType::Action, 31, 113), // 구역 설계도 단말
    (19, 1, EventType::Read, 32, 114),   // 기록 서가
    // 휴게실 (남서)
    (3, 9, EventType::Read, 42, 122),  // 휴게실 관측 창문
    (1, 10, EventType::Read, 40, 115), // 단색 CRT 모니터
    (3, 12, EventType::Read, 41, 116), // 휴게실 테이블
    // 계측 대기실 (남동)
    (19, 10, EventType::Search, 50, 117), // 남동 벽면 환기 덕트
    (19, 12, EventType::Search, 51, 118), // 보관 상자
];

const NPCS_PROLOGUE: &[(u32, u32, i32, &str)] =
    &[(4, 11, 11, "서기관 엘렌"), (3, 2, 5, "수석 공학자 베른")];

const NPCS_INVESTIGATION: &[(u32, u32, i32, &str)] = &[(4, 11, 11, "서기관 엘렌")];

pub struct DemoMap1Corridor;

impl MapScript for DemoMap1Corridor {
    fn on_load(&mut self, world: &mut World) {
        let is_prologue = world.resource::<MysteryState>().is_prologue();
        let npcs = if is_prologue {
            NPCS_PROLOGUE
        } else {
            NPCS_INVESTIGATION
        };
        crate::maps::load_map_data_common(world, MAP_DATA, MAP_EVENTS, npcs);

        let lab_door_open = get_flag(world, demo_flags::LAB_DOOR_OPENED);
        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.location_name = if is_prologue {
                "4구역 중앙 회랑 (03:25 순찰)".to_string()
            } else {
                "4구역 중앙 회랑 · 해부실".to_string()
            };
            md.spawn_pos = Some((11, 7));

            if is_prologue {
                // 프롤로그에서는 베른이 살아 있으므로 정지 동체(†) 대신 빈 의자(56)와 열린 해부실 문(37) 배치
                md.set_tile(3, 1, 56);
                md.set_tile(5, 5, 37);
            } else if lab_door_open {
                md.set_tile(5, 5, 37);
            }

            let labels: &[((u32, u32), &str)] = &[
                (
                    (3, 1),
                    if is_prologue {
                        "베른의 작업 의자"
                    } else {
                        "베른의 정지된 동체"
                    },
                ),
                ((1, 1), "금박 작업대"),
                ((5, 1), "해부용 반사경"),
                ((7, 1), "배출 환기구"),
                ((1, 3), "실험 기록 책상"),
                ((5, 5), "베른의 해부실 문"),
                ((11, 1), "세슘 벽시계"),
                (
                    (0, 7),
                    if is_prologue {
                        "구역 출구 에어락"
                    } else {
                        "봉쇄된 출구 에어락"
                    },
                ),
                ((23, 7), "동쪽 통로 (충전소)"),
                ((10, 13), "남쪽 통로 (거주 숙소동)"),
                ((11, 13), "남쪽 통로 (거주 숙소동)"),
                ((15, 1), "보안 캐비닛"),
                ((17, 1), "구역 설계도 단말"),
                ((19, 1), "기록 서가"),
                ((1, 10), "단색 CRT 모니터"),
                ((19, 10), "동측 환기 덕트"),
                ((19, 12), "정비 메모 상자"),
            ];
            for &(pos, name) in labels {
                md.tile_labels.insert(pos, name.to_string());
            }
        }
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        let is_prologue = world.resource::<MysteryState>().is_prologue();

        match (event_type, event_id) {
            // 중앙 회랑 복귀 시 프롤로그 -> 03:40 사건 발생 체크!
            (EventType::On, 25) => {
                if is_prologue_ready_for_incident(world) {
                    trigger_0340_incident(world);
                }
            }

            // 해부실 문 열기/닫기
            (EventType::Open, 1) => {
                let cur = world.resource::<MapData>().get_tile(5, 5).unwrap_or(36);
                let next = cur ^ 1;
                MapData::set_tile_and_update_sprite(world, 5, 5, next);
                if next == 37 {
                    set_flag(world, demo_flags::LAB_DOOR_OPENED, true);
                    if is_prologue {
                        log_event(world, "> 베른의 해부실 문을 열었다. 수석 공학자 베른이 반사경을 조정하고 있다.");
                    } else {
                        log_event(
                            world,
                            "> 베른의 해부실 문을 열었다. 차가운 아르곤 냄새와 함께 숨 막히는 정적이 흐른다.",
                        );
                        if !get_flag(world, demo_flags::VERRN_BAROMETER_DONE) {
                            log_monolog(
                                world,
                                "방금 전까지 살아 있던 {베른} 박사가 의자에 기댄 채 완전히 멈춰 있다! [Z]로 {청동 기압계}를 들고 정밀 계측해 보자.",
                            );
                        }
                    }
                } else {
                    log_event(world, "> 해부실 문을 닫았다.");
                }
            }

            // 해부실 관측 창문
            (EventType::Read, 2) => {
                log_event(
                    world,
                    "> 강화 유리 창문 너머로 베른의 해부실 내부가 보인다.",
                );
                if is_prologue {
                    log_narration(
                        world,
                        "수석 공학자 {베른}이 프리즘 반사경 앞에서 깊은 생각에 잠겨 있다. 문이 열려 있으니 들어가 인사를 나누어 보자.",
                    );
                } else {
                    log_narration(
                        world,
                        "수석 공학자 베른이 의자에 기댄 채 꼼짝도 하지 않는다. 가슴의 폐 통이 새것처럼 반짝인다.",
                    );
                }
            }

            // 휴게실 관측 창문
            (EventType::Read, 42) => {
                log_event(world, "> 창문 너머로 휴게실 안쪽이 보인다.");
                if is_prologue {
                    log_narration(
                        world,
                        "서기관 {엘렌}이 단색 CRT 모니터 옆에서 야간 장부를 정리하고 있다. 표정이 다소 초조해 보인다.",
                    );
                } else {
                    log_narration(
                        world,
                        "서기관 {엘렌}이 두 손을 꽉 쥔 채 창문 쪽을 바라보며 떨고 있다.",
                    );
                }
            }

            // 베른의 동체 / 작업 의자
            (EventType::Search | EventType::Read, 10) => {
                if is_prologue {
                    log_event(world, "> 베른의 해부용 작업 의자다. 아직 온기가 남아 있다.");
                    return;
                }
                set_flag(world, demo_flags::VERRN_EXAMINED_BARE, true);
                world
                    .resource_mut::<MysteryState>()
                    .advance_action(1.0, 1.0, 2.0);
                log_event(world, "> 베른의 정지된 동체를 살펴보았다.");
                log_narration(
                    world,
                    "수석 공학자 베른이 의자에 기댄 채 완전히 멈춰 있다. 그런데 가슴의 아르곤 폐 통(#07)은 방금 교체한 듯 새것이다!",
                );
                if !get_flag(world, demo_flags::VERRN_BAROMETER_DONE) {
                    log_monolog(
                        world,
                        "아까 프롤로그 순찰 때만 해도 차압 68 bar로 멀쩡했는데! [Z]로 {청동 기압계}를 손에 들고 [A]로 압력을 측정해 보자.",
                    );
                } else {
                    log_narration(
                        world,
                        "이미 계측한 대로 폐 내부 120 bar / 배출구 119 bar — {역압}으로 기류가 막혀 정지한 상태다.",
                    );
                }
            }

            // 금박 작업대 -> 베른의 해부 일지 획득 (수사 단계)
            (EventType::Search, 11) => {
                if is_prologue {
                    log_event(
                        world,
                        "> 정교한 미세 금박 셔터 조각과 낡은 가죽 일지가 놓여 있다.",
                    );
                    log_narration(
                        world,
                        "베른: \"아, 그건 아직 정리 중인 개인 해부 일지라네. 나중에 모든 게 분명해지면 자네에게 보여 주겠네.\"",
                    );
                    return;
                }
                if !get_flag(world, demo_flags::VERRN_JOURNAL_TAKEN) {
                    set_flag(world, demo_flags::VERRN_JOURNAL_TAKEN, true);
                    give_item(world, demo_items::VERRN_JOURNAL);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(1.0, 1.0, 2.0);
                    log_narration(
                        world,
                        "미세한 {금박} 셔터 조각들 사이에서 베른이 남긴 '{베른의 해부 일지}'를 확보했다!",
                    );
                    log_monolog(
                        world,
                        "[Z]로 '베른의 해부 일지'를 손에 든 뒤 [A]를 누르면 4페이지 전체를 읽을 수 있다.",
                    );
                } else {
                    log_event(
                        world,
                        "> 금박 작업대 위에는 극세사 핀셋과 빈 일지 자국만 남아 있다.",
                    );
                }
            }

            // 해부용 반사경 (수사 중 조사/거울 반사로 베른의 숙소 열쇠 획득!)
            (EventType::Read | EventType::Search, 12) => {
                log_event(world, "> 해부용 반사경 장치를 살펴보았다.");
                if is_prologue {
                    log_narration(
                        world,
                        "네 장의 프리즘 거울이 정교한 각도로 배열되어 있다. 베른은 이 거울로 무엇을 들여다보려 했던 걸까.",
                    );
                    return;
                }
                log_narration(
                    world,
                    "네 장의 거울이 정교한 각도로 배열되어 있다. 시술자가 스스로 자신의 두개골 내부 {금박}을 들여다보기 위한 장치다.",
                );
                if event_type == EventType::Search && !has_item(world, demo_items::VERRN_ROOM_KEY) {
                    give_item(world, demo_items::VERRN_ROOM_KEY);
                    log_monolog(
                        world,
                        "반사경 받침대 안쪽에 테이프로 붙여 둔 '{베른의 숙소 열쇠}'를 발견했다! 남쪽 {거주 숙소동}의 베른 개인실을 열어 볼 수 있다.",
                    );
                } else if !get_flag(world, demo_flags::LAB_MIRROR_USED) {
                    log_monolog(
                        world,
                        "거울 각도가 어긋나 있다. [Z] {프리즘 거울}을 들고 [A]를 누르면 숨겨진 빛의 각인을 확인해 볼 수 있겠다.",
                    );
                }
            }

            // 배출 환기구
            (EventType::Search, 13) => {
                set_flag(world, demo_flags::LAB_VENT_EXAMINED, true);
                log_event(world, "> 해부실 북동쪽 벽면의 배출 환기구를 살폈다.");
                if is_prologue {
                    log_narration(
                        world,
                        "환기구 안쪽에서 평소보다 미세하게 높은 압력의 바람이 역류하는 느낌이 든다.",
                    );
                } else {
                    log_narration(
                        world,
                        "환기구 그릴 안쪽에 미세한 금속 긁힘이 있다. 외부에서 무언가 조작했거나, 배관이 동쪽 구역과 연결되어 있는 듯하다.",
                    );
                }
            }

            // 실험 기록 책상
            (EventType::Read, 14) => {
                log_event(world, "> 실험 기록 책상 위의 압력 곡선 차트를 확인했다.");
                log_narration(
                    world,
                    "최근 7일간 제4구역 대기압 그래프가 가파르게 치솟고 있다: 28 bar -> 34 bar -> 38 bar... 붉은 잉크로 '{평형}'이라 적혀 있다.",
                );
            }

            // 세슘 벽시계
            (EventType::Read, 20) => {
                set_flag(world, demo_flags::WALL_CLOCK_CHECKED, true);
                if is_prologue_ready_for_incident(world) {
                    trigger_0340_incident(world);
                    return;
                }
                let (clock, ambient, factor) = {
                    let ms = world.resource::<MysteryState>();
                    (
                        ms.formatted_clock(),
                        ms.ambient_pressure,
                        ms.time_dilation_factor(),
                    )
                };
                log_event(
                    world,
                    format!(
                        "> [세슘 벽시계] 현재 시각 {} (구역 대기압 {:.0} bar).",
                        clock, ambient
                    ),
                );
                if is_prologue {
                    log_narration(
                        world,
                        "외부 기준파와 동기화되는 고정밀 세슘 시계다. 어째선지 내 손목 회중시계보다 2분가량 앞서 가고 있다.",
                    );
                } else if factor >= 2.0 {
                    log_monolog(
                        world,
                        format!(
                            "초침이 미친 듯이 빨리 돈다... 체감보다 {:.0}배 빠르다! 시계가 고장 난 게 아니라, 우리의 사고가 느려지고 있는 건가?!",
                            factor
                        ),
                    );
                } else {
                    log_narration(
                        world,
                        "방금 03:34에서 03:40으로 훌쩍 뛴 시계다. 초침이 미세하게 빨라진 듯한 불길한 기분이 든다.",
                    );
                }
            }

            // 출구 에어락
            (EventType::Open | EventType::Read, 21) => {
                if is_prologue {
                    log_event(world, "> 제4구역 서쪽 출구 격벽 에어락이다.");
                    log_narration(
                        world,
                        "야간 순찰 시간이라 외부 통행은 제한되어 있다. 표시등에는 '03:38 정기 점검 예정 — 보안관 {도란}'이라 떠 있다.",
                    );
                } else {
                    log_event(world, "> 서쪽 출구 격벽 에어락은 단단히 봉쇄되어 있다.");
                    log_narration(
                        world,
                        "상태 표시등: [평형 이상 경보 — 수동 봉쇄 시각 03:38 / 실행자: 보안관 {도란}].",
                    );
                    log_monolog(
                        world,
                        "잠깐... 엘렌이 시신을 발견한 시각은 03:40인데, 왜 {도란}이 2분 먼저 에어락을 수동 봉쇄했지?",
                    );
                }
            }

            // 동쪽 통로 -> Map 2 (충전소 · 기압 분배실)
            (EventType::On | EventType::Action, 22) => {
                log_event(
                    world,
                    "> 동쪽 연결 에어락을 지나 충전소 구역으로 이동한다...",
                );
                world
                    .resource_mut::<MapTransition>()
                    .schedule(2, Some((2, 7)));
            }

            // 남쪽 통로 -> Map 4 (거주 숙소동)
            (EventType::On | EventType::Action, 23) => {
                log_event(world, "> 남쪽 복도를 따라 거주 숙소동으로 이동한다...");
                world
                    .resource_mut::<MapTransition>()
                    .schedule(4, Some((10, 2)));
            }

            // 기록 보관실 보안 캐비닛
            (EventType::Search, 30) => {
                if is_prologue {
                    log_event(
                        world,
                        "> 서기관 엘렌이 관리하는 보안 캐비닛이다. 잠겨 있다.",
                    );
                    return;
                }
                if get_flag(world, demo_flags::ARCHIVE_CABINET_OPENED) {
                    log_event(world, "> 보안 캐비닛은 이미 열려 있다. 안은 비어 있다.");
                } else if has_item(world, demo_items::ARCHIVE_KEYCARD) {
                    set_flag(world, demo_flags::ARCHIVE_CABINET_OPENED, true);
                    give_item(world, demo_items::AUTH_MEMO_04K);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(1.0, 1.5, 2.0);
                    log_narration(
                        world,
                        "보관실 키카드로 잠금을 해제하자 기밀 봉투가 떨어졌다 — '{04-K 승인서}'!",
                    );
                    log_monolog(
                        world,
                        "[Z]로 '04-K 승인서'를 손에 들고 [A]로 읽어 보자. 엘렌의 서명이 찍혀 있다...",
                    );
                } else {
                    log_event(world, "> 보안 캐비닛이 전자 키카드로 잠겨 있다.");
                    log_monolog(
                        world,
                        "라벨에 '관리: 서기관 {엘렌}'이라 적혀 있다. 휴게실의 엘렌에게 물어보거나 동요를 살피자.",
                    );
                }
            }

            // 구역 설계도 단말
            (EventType::Action, 31) => {
                set_flag(world, demo_flags::BLUEPRINT_VIEWED, true);
                world
                    .resource_mut::<MysteryState>()
                    .advance_action(1.0, 1.0, 1.5);
                log_event(
                    world,
                    "> [구역 설계도 단말] 제4 기압구역 단면도를 불러왔다.",
                );
                log_narration(
                    world,
                    "동쪽 {충전소}와 정비실 바닥 아래에 거대한 '{지하 저장조}'와 '{공명실}'이, 남쪽에는 주민 4명의 '{거주 숙소동}'이 연결되어 있다.",
                );
            }

            // 기록 서가
            (EventType::Read, 32) => {
                log_event(world, "> 기록 서가에서 제4구역 연혁을 훑어보았다.");
                log_narration(
                    world,
                    "'모든 기압체는 지하 저장조의 고압 아르곤과 구역 대기 사이의 압력 차(차압)로 호흡하고 사고한다. 두 압력이 같아지는 날이 곧 {평형}이며, 영원한 침묵이다.'",
                );
            }

            // 휴게실 CRT 모니터
            (EventType::Read, 40) => {
                log_event(world, "> 휴게실의 단색 CRT 모니터가 웅웅거리고 있다.");
                log_narration(
                    world,
                    "화면에 단 한 줄의 진단 메시지가 깜빡인다: 'HOST_CLOCK_THROTTLE: ACTIVE // SCANLINE SYNC OK'.",
                );
            }

            // 휴게실 테이블
            (EventType::Read, 41) => {
                log_event(world, "> 엘렌이 정리하던 기록표가 흩어져 있다.");
                if is_prologue {
                    log_narration(
                        world,
                        "제4구역 거주자 명부가 펼쳐져 있다: 수석 베른, 서기관 엘렌, 정비공 마라, 보안관 도란... 그리고 맨 아래 '순찰 감찰관 카일'.",
                    );
                } else {
                    log_narration(
                        world,
                        "메모 귀퉁이에 급히 찢어낸 흔적이 있다. 찢긴 자국 옆에 '03:39 — {04-K}'라는 숫자가 남아 있다!",
                    );
                }
            }

            // 남동 환기 덕트
            (EventType::Search, 50) => {
                log_event(world, "> 남동쪽 벽면의 환기 덕트를 살폈다.");
                log_narration(
                    world,
                    "동쪽 충전소 방향에서 묵직한 아르곤 유입음이 희미하게 전해진다.",
                );
            }

            // 보관 상자
            (EventType::Search, 51) => {
                log_event(world, "> 정비 메모 상자 안에서 쪽지를 발견했다.");
                log_narration(
                    world,
                    "'정비공 {마라} 앞으로: 배관 누출 점검용 {진동 청진봉}을 동쪽 정비실 공구함에 두었음. 잠긴 문 너머 소리를 듣는 데도 유용함.'",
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
        npc_id: Option<u32>,
    ) -> bool {
        let is_prologue = world.resource::<MysteryState>().is_prologue();

        match item_id {
            // === 청동 기압계 ===
            demo_items::BAROMETER => {
                // NPC 0: 엘렌 계측
                if npc_id == Some(0) {
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(0.5, 0.5, 1.5);
                    log_event(
                        world,
                        "> [청동 기압계] 서기관 엘렌의 호흡 차압을 조심스레 계측했다.",
                    );
                    if is_prologue {
                        log_narration(
                            world,
                            "엘렌의 폐 차압 67 bar — 정상 범위지만 어딘가 초조한 맥동이 잡힌다.",
                        );
                    } else {
                        log_narration(
                            world,
                            "엘렌의 폐 차압 64 bar — 정상 범위지만 진동이 극도로 불규칙하다! 무언가 큰 비밀을 숨기고 있는 반응이다.",
                        );
                    }
                    return true;
                }
                // NPC 1: 프롤로그 살아 있는 베른 계측!
                if npc_id == Some(1) && is_prologue {
                    set_flag(world, demo_flags::PROLOGUE_VERRN_BAROMETER, true);
                    set_flag(world, demo_flags::PROLOGUE_MET_VERRN, true);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(0.5, 0.4, 1.0);
                    log_event(
                        world,
                        "> [청동 기압계] 살아 있는 베른 박사의 호흡 차압을 계측했다.",
                    );
                    log_narration(
                        world,
                        "베른의 폐 차압 68 bar — 안정적이고 맑은 리듬이다. 베른이 쓴웃음을 짓는다: \"보게, 아직은 멀쩡히 숨 쉬고 있지 않나. 이 수치를 잘 기억해 두게나.\"",
                    );
                    return true;
                }

                match target_pos {
                    // 베른의 동체 계측 -> 핵심 진실 #1 {역압} 확보!
                    Some((3, 1)) if !is_prologue => {
                        set_flag(world, demo_flags::VERRN_BAROMETER_DONE, true);
                        {
                            let mut ms = world.resource_mut::<MysteryState>();
                            ms.truths.reverse_pressure = true;
                            ms.advance_action(1.5, 2.0, 2.0);
                        }
                        log_event(
                            world,
                            "> [청동 기압계] 베른의 동체 흉부(#07)와 두개골 배출구를 교차 계측했다!",
                        );
                        log_narration(
                            world,
                            "흉부 폐 통: 120 bar / 두개골 배출구: 119 bar -> 차압 1 bar!!",
                        );
                        log_monolog(
                            world,
                            "[진실 #1 확보] 폐가 빈 게 아니다! 누군가 배출구 쪽에 {역압} 플랜지를 달아 공기 흐름을 0으로 막아 버린 것이다. 동쪽 {충전소}와 남쪽 {거주 숙소동}을 조사해야 한다!",
                        );
                        true
                    }
                    Some((7, 1)) => {
                        world
                            .resource_mut::<MysteryState>()
                            .advance_action(0.5, 1.0, 1.5);
                        log_event(
                            world,
                            "> [청동 기압계] 해부실 배출 환기구의 기압을 측정했다.",
                        );
                        if is_prologue {
                            log_narration(
                                world,
                                "환기구 압력이 방 안보다 +4 bar 높다. 배관 어딘가에서 미세한 역류가 시작되고 있다.",
                            );
                        } else {
                            log_narration(
                                world,
                                "환기구 안쪽 압력이 방 안보다 +14 bar 높다! 누군가 배관을 통해 고압 아르곤을 역류시키고 있다.",
                            );
                        }
                        true
                    }
                    Some((0, 7)) => {
                        world
                            .resource_mut::<MysteryState>()
                            .advance_action(0.5, 0.5, 1.0);
                        log_event(world, "> [청동 기압계] 출구 에어락 틈새의 차압을 쟀다.");
                        log_narration(
                            world,
                            "기묘하다... 에어락 바깥쪽 압력 센서가 'NULL / 측정 불가'를 표시한다. 바깥에 공기가 아예 없는 건가?",
                        );
                        true
                    }
                    None => {
                        let (target, hint) = if is_prologue {
                            if !get_flag(world, demo_flags::PROLOGUE_MET_VERRN) {
                                ((3, 2), "북서쪽 해부실에 수석 공학자 베른이 대기 중이다.")
                            } else {
                                (
                                    (4, 11),
                                    "남서쪽 휴게실의 엘렌이나 동쪽 충전소/남쪽 숙소동을 순찰한 뒤 중앙 회랑으로 돌아오자.",
                                )
                            }
                        } else if !get_flag(world, demo_flags::VERRN_BAROMETER_DONE) {
                            ((3, 1), "북서쪽 해부실 내부에서 강한 역압 이상이 감지된다.")
                        } else {
                            (
                                (23, 7),
                                "동쪽 충전소 통로 너머에서 지속적인 고압 아르곤 유입이 감지된다.",
                            )
                        };
                        barometer_open_air_radar(world, target, hint);
                        true
                    }
                    _ => false,
                }
            }

            // === 프리즘 거울 ===
            demo_items::PRISM_MIRROR => match target_pos {
                Some((3, 1)) if !is_prologue => {
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(1.0, 0.8, 1.5);
                    log_event(
                        world,
                        "> [프리즘 거울] 베른의 목덜미 뒤쪽 음영에 빛을 반사했다.",
                    );
                    log_narration(
                        world,
                        "어둠 속에 가려져 있던 일련 각인이 선명히 드러났다: 'VERRN // SEED 04-K'!",
                    );
                    log_monolog(
                        world,
                        "...잠깐. {04-K}? 아까 거울에 비친 내 목덜미에도 '04-'로 시작하는 자국이 있었는데?!",
                    );
                    true
                }
                Some((5, 1)) => {
                    set_flag(world, demo_flags::LAB_MIRROR_USED, true);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(1.0, 1.0, 1.5);
                    log_event(
                        world,
                        "> [프리즘 거울] 해부용 반사경에 프리즘을 겹쳐 광축을 맞췄다.",
                    );
                    log_narration(
                        world,
                        "거울 테두리 뒷면에 베른이 날카로운 침으로 긁어 둔 문장이 반사되어 떠오른다: '지하 {공명실}의 {자가 해부경} 앞에서 다시 거울을 들라 — 04-K.'",
                    );
                    if !is_prologue && !has_item(world, demo_items::VERRN_ROOM_KEY) {
                        give_item(world, demo_items::VERRN_ROOM_KEY);
                        log_monolog(
                            world,
                            "빛이 비친 반사경 받침대 틈에서 작은 황동 열쇠 '{베른의 숙소 열쇠}'도 함께 떨어졌다! 남쪽 {거주 숙소동}의 베른 개인실을 열어 보자.",
                        );
                    }
                    true
                }
                None => {
                    prism_mirror_self_inspect(world);
                    true
                }
                _ => false,
            },

            // === 진동 청진봉 ===
            demo_items::TUNING_ROD => match target_pos {
                Some((0, 7)) => {
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(0.5, 0.5, 1.0);
                    log_event(
                        world,
                        "> [진동 청진봉] 봉쇄된 출구 에어락 철판에 청진봉을 댔다.",
                    );
                    log_narration(
                        world,
                        "아무 소리도 들리지 않는다... 바람도, 기계음도, 진동도 없다. 마치 에어락 너머에는 세계 자체가 존재하지 않는 듯한 절대 정적.",
                    );
                    true
                }
                Some((5, 5)) => {
                    log_event(
                        world,
                        "> [진동 청진봉] 베른의 해부실 문 너머 소리를 들었다.",
                    );
                    log_narration(
                        world,
                        "안쪽은 죽은 듯 고요하다. 오직 북동쪽 환기구에서 미세한 역압 기류만 쉬익 새어 나오고 있다.",
                    );
                    true
                }
                Some((6, 9)) => {
                    log_event(world, "> [진동 청진봉] 휴게실 문 너머 소리를 들었다.");
                    log_narration(
                        world,
                        "서기관 엘렌의 빠른 아르곤 호흡음과 종이를 급히 넘기는 소리가 문 너머로 생생히 전해진다.",
                    );
                    true
                }
                Some((7, 1)) => {
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(0.5, 0.5, 1.0);
                    log_event(
                        world,
                        "> [진동 청진봉] 해부실 배출 환기구 배관에 귀를 기울였다.",
                    );
                    log_narration(
                        world,
                        "배관 너머 동쪽 충전소에서 묵직한 밸브가 열린 채 아르곤이 흘러 들어오는 소리가 생생히 들린다!",
                    );
                    true
                }
                Some((11, 1)) => {
                    log_event(world, "> [진동 청진봉] 세슘 벽시계 내부 진동을 들었다.");
                    log_narration(
                        world,
                        "째깍째깍— 초침 소리가 기괴하게 빠른 박자로 몰아친다. 기계 고장이 아니라 기준 신호 자체가 가속된 소리다.",
                    );
                    true
                }
                None => {
                    tuning_rod_ambient_listen(world);
                    true
                }
                _ => false,
            },

            // === 보관실 키카드 ===
            demo_items::ARCHIVE_KEYCARD => {
                if target_pos == Some((15, 1)) {
                    self.on_event(world, EventType::Search, 30);
                    true
                } else {
                    false
                }
            }

            _ => false,
        }
    }

    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let is_prologue = world.resource::<MysteryState>().is_prologue();
        let q = question.trim();

        // === NPC 1: 살아 있는 수석 공학자 베른 (프롤로그 전용!) ===
        if npc_id == 1 && is_prologue {
            set_flag(world, demo_flags::PROLOGUE_MET_VERRN, true);
            world
                .resource_mut::<MysteryState>()
                .advance_action(1.0, 0.5, 1.0);
            return match q {
                "hello" | "순찰" => Some(
                    "왔는가, 카일. 야간 {순찰} 때문에 늦은 시간에 불렀네. 03:40에 중요한 기압 실험을 앞두고 있는데... 자네 눈에도 오늘따라 회랑의 {시계}가 이상하게 빠르지 않나?"
                        .to_string(),
                ),
                "시계" | "기압" => Some(
                    "지난 일주일 새 구역 대기압이 38 bar까지 올랐네. 만약 대기압이 폐 통 압력과 같아지는 '{평형}'에 닿으면... 우리의 {금박} 뇌는 영원히 느려지다 멈추겠지. 혹시 내 말이 이상하게 들려도 기억해 두게."
                        .to_string(),
                ),
                "베른" | "실험" | "프리즘 거울" => Some(
                    "나는 오늘 밤 이 {해부용 반사경}으로 한 가지 가설을 검증하려 하네. 혹시라도 이따가 내게 무슨 일이 생기면... 남쪽 {거주 숙소동}의 내 개인실과 자네 손에 든 {프리즘 거울}을 믿어 주게."
                        .to_string(),
                ),
                "엘렌" | "마라" | "도란" => Some(
                    "{엘렌}은 늘 성실하지만 요즘 겁이 많아졌더군. {마라}는 입은 험해도 누구보다 믿음직한 친구야. 그리고 보안관 {도란}... 그 친구와 이야기할 때는 자네 {청동 기압계} 눈금을 잘 보게나."
                        .to_string(),
                ),
                _ => Some(
                    "시간이 얼마 없군. 남서쪽 휴게실의 {엘렌}이나 동쪽 {충전소}의 {마라}·{도란} 쪽도 한번 둘러보고 중앙 회랑으로 돌아와 주게."
                        .to_string(),
                ),
            };
        }

        // === NPC 0: 서기관 엘렌 (프롤로그 + 본편 2단계 심문) ===
        if npc_id != 0 {
            return None;
        }

        if is_prologue {
            set_flag(world, demo_flags::PROLOGUE_MET_ELLEN, true);
            world
                .resource_mut::<MysteryState>()
                .advance_action(1.0, 0.5, 1.0);
            return match q {
                "hello" | "순찰" => Some(
                    "아, 카일 감찰관님! 깜짝 놀랐어요... 야간 {순찰} 중이시죠? 요즘 구역 공기가 무거워진 것 같아 잠이 안 와서 장부를 정리하고 있었어요."
                        .to_string(),
                ),
                "베른" => Some(
                    "{베른} 박사님이 아까 저를 부르셔서 이상한 기밀 서류에 서명해 달라고 하셨어요... 평소의 박사님 같지 않게 눈이 무척 슬퍼 보이셨어요. 괜찮으신 걸까요?"
                        .to_string(),
                ),
                "기압" | "시계" | "도란" => Some(
                    "보안관 {도란} 님이 03:38에 구역 점검을 한다고 하셨는데... 사실 저는 도란 님이 조금 무서워요. 한밤중에 불 꺼진 에어락 앞에서 숨소리도 없이 서 계신 걸 본 적이 있거든요."
                        .to_string(),
                ),
                _ => Some(
                    "순찰이 끝나면 중앙 회랑에서 다시 봬요, 감찰관님. 동쪽 {충전소}의 {마라}도 아직 깨어 있을 거예요."
                        .to_string(),
                ),
            };
        }

        // --- 본편 수사 단계 (03:40 이후) ---
        set_flag(world, demo_flags::ELLEN_TALKED, true);
        match q {
            "hello" => {
                if get_flag(world, demo_flags::ELLEN_DEEP_CONFESSED) {
                    Some(
                        "이제 더는 숨기지 않을게요, 감찰관님... 아니, {04-K}. 베른 박사님이 남긴 {기억 버퍼}와 진실을 끝까지 지켜 주세요."
                            .to_string(),
                    )
                } else {
                    Some(
                        "카일 감찰관님...! 아까까지만 해도 살아 계시던 {베른} 박사님이 03:40에 창문 너머로 보니 완전히 멈춰 계셨어요. {사건} 당시 아무도 해부실에 들어가지 않았는데..."
                            .to_string(),
                    )
                }
            }
            "사건" | "알리바이" => Some(
                "저는 03:00부터 계속 이 휴게실에서 장부를 정리하고 있었어요. 그런데 03:35쯤 벽면 환기구에서 금속이 부딪히는 '쉬익' 소리가 들렸고... 5분 뒤 박사님이 멈춰 계셨어요."
                    .to_string(),
            ),
            "베른" | "역압" => Some(
                "박사님은 요즘 {기압}이 계속 오른다며 며칠째 해부실에 틀어박혀 계셨어요. 아까 저에게 {04-K}라는 기밀 문서에 서명해 달라고 하셨고요... 그 뒤 기억이 묘하게 끊겨 있어요."
                    .to_string(),
            ),
            "기압" | "평형" | "시계" => Some(
                "구역 대기압이 42 bar를 넘겼어요. 보안관 {도란} 님은 평형 이상 경보 때문에 에어락이 자동으로 닫혔다고 했지만... 이상하게 시계가 너무 빨리 가는 것 같지 않나요?"
                    .to_string(),
            ),
            "04-K" | "승인서" | "키카드" => {
                if !get_flag(world, demo_flags::ELLEN_GAVE_KEYCARD) {
                    set_flag(world, demo_flags::ELLEN_GAVE_KEYCARD, true);
                    give_item(world, demo_items::ARCHIVE_KEYCARD);
                    Some(
                        "...들켜 버렸네요. 사실 너무 무서워서 {04-K} 문서를 북동쪽 기록 보관실 캐비닛에 잠가 두었어요. 여기 {보관실 키카드}를 드릴게요. 감찰관님이 직접 확인해 주세요."
                            .to_string(),
                    )
                } else {
                    Some(
                        "드린 {보관실 키카드}로 북동쪽 기록 보관실의 보안 캐비닛을 열어 보세요. 거기 제 필체로 된 04-K 문서가 있어요."
                            .to_string(),
                    )
                }
            }
            "도란" | "무차압" | "도란 대기실" => Some(
                "보안관 {도란} 님은 동쪽 충전소 옆 감시 초소에 계세요. 남쪽 {거주 숙소동}의 도란 님 대기실에 가 보신 적 있나요? 침대도, 예비 폐 통도 하나 없이 텅 비어 있어요..."
                    .to_string(),
            ),
            "마라" | "충전소" | "충전 기록" => Some(
                "정비공 {마라}는 동쪽 통로 너머 {충전소}와 정비실에 있을 거예요. 폐 통 #07을 누가 충전했는지는 충전소 장부에 다 남아 있을 겁니다."
                    .to_string(),
            ),
            "기억 버퍼" | "봉인 편지" => {
                set_flag(world, demo_flags::ELLEN_DEEP_CONFESSED, true);
                Some(
                    "결국 남쪽 숙소동까지 보셨군요... 맞아요. 사실 03:35에 저는 휴게실이 아니라 보관실에 있었어요. 베른 박사님이 '{04-K}가 외롭게 깨어나지 않게 03:25부터의 기억을 남겨 주겠다'고 하시며 눈을 감으셨어요..."
                        .to_string(),
                )
            }
            "단색 아카이브" | "스캔 라인" | "금박" => Some(
                "베른 박사님이 마지막으로 중얼거리던 단어들이에요... '우리는 공기로 숨 쉬는 게 아니라 {스캔 라인} 위에서 계산되고 있다'고... 설마 그게 진짜일까요?"
                    .to_string(),
            ),
            _ => None,
        }
    }

    fn on_present_item(&mut self, world: &mut World, npc_id: i32, item_id: u32) -> Option<String> {
        let is_prologue = world.resource::<MysteryState>().is_prologue();

        // 프롤로그: 살아 있는 베른에게 도구 제시
        if npc_id == 1 && is_prologue {
            return match item_id {
                demo_items::BAROMETER => {
                    set_flag(world, demo_flags::PROLOGUE_VERRN_BAROMETER, true);
                    set_flag(world, demo_flags::PROLOGUE_MET_VERRN, true);
                    Some(
                        "[기압계 측정: 차압 68 bar — 안정] 허허, 내 폐는 아직 튼튼하네. 이따가 어떤 숫자를 보게 되더라도 지금 이 68 bar를 잊지 말게."
                            .to_string(),
                    )
                }
                demo_items::PRISM_MIRROR => Some(
                    "내가 자네에게 맡겨 둔 {프리즘 거울}이로군. 빛이 닿지 않는 각인을 비출 때도, 자기 자신을 들여다볼 때도 반드시 필요할 걸세."
                        .to_string(),
                ),
                _ => Some("지금은 순찰에 집중해 주게, 카일. 곧 03:40이 다가오네.".to_string()),
            };
        }

        if npc_id != 0 {
            return None;
        }
        if is_prologue {
            return match item_id {
                demo_items::BAROMETER => Some(
                    "[기압계 측정: 차압 67 bar] 어머, 제 호흡까지 점검하시는 거예요? 별이상 없죠?"
                        .to_string(),
                ),
                _ => Some("지금은 야간 장부 정리 중이에요. 순찰 끝나고 다시 얘기해요.".to_string()),
            };
        }

        // 본편 수사 단계 엘렌 증거 제시 (1단계 + 2단계 심층 자백!)
        match item_id {
            demo_items::BAROMETER => {
                world.resource_mut::<MysteryState>().advance_action(0.5, 0.5, 1.0);
                Some(
                    "[기압계 측정: 차압 64 bar — 급격한 맥동] ...저, 정말 저는 박사님을 해치지 않았어요! 다만 {04-K} 서류 때문에 보관실 캐비닛을 잠갔을 뿐이에요..."
                        .to_string(),
                )
            }
            demo_items::VERRN_JOURNAL => {
                if !get_flag(world, demo_flags::ELLEN_GAVE_KEYCARD) {
                    set_flag(world, demo_flags::ELLEN_GAVE_KEYCARD, true);
                    give_item(world, demo_items::ARCHIVE_KEYCARD);
                    Some(
                        "이건 박사님의 해부 일지...! 여기에 제 이름과 {04-K}가 적혀 있군요. 알겠어요, {보관실 키카드}를 드릴게요. 북동쪽 캐비닛을 열어 보세요."
                            .to_string(),
                    )
                } else {
                    Some(
                        "박사님이 자신의 두개골을 직접 열어 보셨다니... 감찰관님, 꼭 진실을 밝혀 주세요."
                            .to_string(),
                    )
                }
            }
            demo_items::ELLEN_DIARY => {
                set_flag(world, demo_flags::ELLEN_DEEP_CONFESSED, true);
                if !get_flag(world, demo_flags::ELLEN_GAVE_KEYCARD) {
                    set_flag(world, demo_flags::ELLEN_GAVE_KEYCARD, true);
                    give_item(world, demo_items::ARCHIVE_KEYCARD);
                }
                Some(
                    "제 개인실 수첩을 찾으셨군요...! 죄송해요, 03:35에 보관실에 다녀온 걸 숨겼어요. 박사님이 03:38에 도란이 오기 전에 '{기억 버퍼}'를 남기고 멈추시겠다고 하셔서... 너무 무서워서 도망쳤어요. 부디 우릴 구해 주세요..."
                        .to_string(),
                )
            }
            demo_items::AUTH_MEMO_04K | demo_items::VERRN_SEALED_LETTER => {
                set_flag(world, demo_flags::ELLEN_DEEP_CONFESSED, true);
                Some(
                    "박사님이 진짜로 03:25부터의 기억을 당신 안에 남겨 두셨군요... 그러니까 아까 저와 나눈 인사도 사실은 베른 박사님의 마지막 기억이었던 거네요... 감찰관님, 지하 {공명실}에서 꼭 답을 찾아 주세요."
                        .to_string(),
                )
            }
            demo_items::FILLING_LEDGER => Some(
                "03:39 줄에... 감찰관님 이름과 {04-K}가 나란히 적혀 있어요...! 설마 감찰관님이 베른 박사님이 준비한..."
                    .to_string(),
            ),
            _ => None,
        }
    }
}
