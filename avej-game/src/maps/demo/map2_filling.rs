//! 데모 Map 2: 아르곤 충전소 · 기계 정비실 · 감시 초소 (26 x 15)
//!
//! 주요 단서 및 추리 흐름:
//! - 아르곤 충전소 (북서): 충전 콘솔(폐압 ΔP 100% 복구 + 외부 시계 가속 체감), 폐 통 보관대(#07/#00 흔적),
//!   충전 기록 책상({충전소 압력 장부} 획득 -> 03:20/03:32 마라 모순 + 03:39 카일 기동 충격!).
//! - 기계 정비실 (남동): 정비공 마라(장부 [제시]로 알리바이 붕괴 -> Truth ② {충전 기록} + {밸브 렌치} 획득),
//!   정비 공구함({진동 청진봉} 획득), 3연 기압 배관 밸브(A/B/C 중 B를 기압계/청진봉으로 판별해 감압!).
//! - 감시 초소 (북동): 보안관 도란(청동 기압계 측정 -> ΔP = 0.0 bar!! Truth ③ {무차압}),
//!   에어락 제어 단말(03:38 수동 봉쇄 로그), 환기 덕트(청진봉 청취).
//! - 지하 해치 격실 (남서): 밸브 B 감압 + 밸브 렌치 -> 해치 개방 -> Map 3 지하 저압 코어 하강!

use crate::core::tiles::SF_HATCH_OPEN;
use crate::maps::demo::common::{
    barometer_open_air_radar, demo_flags, get_flag, give_item, has_item, log_event, log_monolog,
    log_narration, prism_mirror_self_inspect, set_flag, tuning_rod_ambient_listen,
};
use crate::maps::MapScript;
use crate::resources::item_registry::demo_items;
use crate::resources::{EventType, MapData, MapTransition, MysteryState};
use bevy::prelude::*;

/// Map 2: 25열 x 15행 (모든 행 정확히 25자)
pub const MAP_DATA: &[&str] = &[
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",                     // 0
    "▦　＆　＠　＠　▦　　　　▦■　○　≡　　▦▦▦▦",      // 1
    "▦　　　　　　　▦　　　　▦　　　　　　　▦▦▦▦",   // 2
    "▦∏　　　　　　□　　　　□　　　　　　　▦▦▦▦",    // 3
    "▦　　　　　　　▦　　　　▦　　　　　　　▦▦▦▦",   // 5-1=4
    "▦▦▦□▦＃▦▦▦　　　　▦▦▦＃▦□▦▦▦▦▦▦",               // 5
    "▦　　　　　　　　　　　　　　　　　　　　▦▦▦▦", // 6
    "▦↖開　─────────────│　　　▦▦▦▦",                // 7
    "▦　　　　　　　　　　　　　　　　│　　　▦▦▦▦",  // 8
    "▦▦▦▦▦▦▦▦▦　　　▦▦□▦＃▦□▦▦▦▦▦▦",                 // 9
    "▦　　　　　　　▦　　　▦　　　　│　　　▦▦▦▦",    // 10
    "▦　　　▽　　　＃　　　▦　⊕　⊕　⊕　　▦▦▦▦",      // 11
    "▦　　　　　　　▦　　　▦　　　　　　　　▦▦▦▦",   // 12
    "▦　　　　　　　▦　　　▦　　∏　　ⅹ　　▦▦▦▦",     // 13
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",                     // 14
];

const MAP_EVENTS: &[(u32, u32, EventType, i32, i32)] = &[
    // 서쪽 복귀 통로 -> Map 1
    (1, 7, EventType::On, 1, 200),
    (1, 7, EventType::Action, 1, 200),
    // 아르곤 충전소 (북서)
    (2, 1, EventType::Action, 10, 201), // 아르곤 충전 콘솔 (ΔP 100% 복구!)
    (4, 1, EventType::Search, 11, 202), // 폐 통 보관대 (#07/#00)
    (6, 1, EventType::Read, 11, 202),
    (1, 3, EventType::Search, 12, 203), // 충전 기록 책상 -> 충전소 압력 장부
    // 감시 초소 (북동)
    (14, 1, EventType::Action, 20, 204), // 에어락 제어 단말
    (16, 1, EventType::Read, 21, 205),   // 마스터 세슘 시계
    (18, 1, EventType::Search, 22, 206), // 감시 초소 환기 덕트
    // 기계 정비실 (남동)
    (14, 11, EventType::Action, 30, 207), // 배관 밸브 A
    (16, 11, EventType::Action, 31, 208), // 배관 밸브 B (해치 잠금 우회선!)
    (18, 11, EventType::Action, 32, 209), // 배관 밸브 C
    (15, 13, EventType::Read, 33, 210),   // 정비 작업 책상
    (18, 13, EventType::Search, 34, 211), // 정비 공구함 -> 진동 청진봉
    // 지하 해치 격실 (남서)
    (4, 11, EventType::Action, 40, 212), // 지하 해치 (열기 / Map 3 하강)
    (4, 11, EventType::On, 41, 213),     // 열린 해치 위로 이동 시 Map 3 하강
];

const MAP_NPCS: &[(u32, u32, i32, &str)] = &[(15, 12, 8, "정비공 마라"), (16, 3, 9, "보안관 도란")];

pub struct DemoMap2Filling;

impl MapScript for DemoMap2Filling {
    fn on_load(&mut self, world: &mut World) {
        crate::maps::load_map_data_common(world, MAP_DATA, MAP_EVENTS, MAP_NPCS);

        let hatch_open = get_flag(world, demo_flags::HATCH_UNLOCKED);
        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.location_name = "충전소 · 기압 분배실".to_string();
            md.spawn_pos = Some((3, 7));

            // 이미 지하 해치를 열었다면 열린 사다리 타일로 복원
            if hatch_open {
                md.set_tile(4, 11, SF_HATCH_OPEN);
            }

            let labels: &[((u32, u32), &str)] = &[
                ((1, 7), "서쪽 통로 (중앙 회랑)"),
                ((2, 1), "아르곤 충전 콘솔"),
                ((4, 1), "폐 통 보관대 (#07)"),
                ((6, 1), "폐 통 보관대 (#00)"),
                ((1, 3), "충전 장부 책상"),
                ((14, 1), "에어락 제어 단말"),
                ((16, 1), "마스터 세슘 시계"),
                ((18, 1), "초소 환기 덕트"),
                ((14, 11), "배관 밸브 A (환기선)"),
                ((16, 11), "배관 밸브 B (지하선)"),
                ((18, 11), "배관 밸브 C (보급선)"),
                ((15, 13), "정비 작업 책상"),
                ((18, 13), "정비 공구함"),
                ((4, 11), "지하 코어 해치"),
            ];
            for &(pos, name) in labels {
                md.tile_labels.insert(pos, name.to_string());
            }
        }

        if !get_flag(world, demo_flags::MAP2_VISITED) {
            set_flag(world, demo_flags::MAP2_VISITED, true);
            log_narration(
                world,
                "충전소와 기압 분배실이다. 묵직한 아르곤 배관이 바닥 아래로 이어져 있고, 북동쪽 창 너머에 보안관 {도란}, 남동쪽에 정비공 {마라}가 보인다.",
            );
        }
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        match (event_type, event_id) {
            // 서쪽 통로 -> Map 1 복귀
            (EventType::On | EventType::Action, 1) => {
                log_event(world, "> 서쪽 연결 에어락을 지나 중앙 회랑으로 돌아간다.");
                world
                    .resource_mut::<MapTransition>()
                    .schedule(1, Some((22, 7)));
            }

            // 아르곤 충전 콘솔: 폐압 ΔP 100% 복구 + 외부 시계 가속 체험!
            (EventType::Action, 10) => {
                let (before, after, factor) = world.resource_mut::<MysteryState>().refill_lung();
                log_event(
                    world,
                    format!(
                        "> [아르곤 충전 콘솔] 120 bar 새 폐 통으로 교체 완료! (잔압 100% 복구)"
                    ),
                );
                if factor >= 2.0 {
                    log_monolog(
                        world,
                        format!(
                            "교체에는 고작 2분밖에 걸리지 않았는데, 콘솔 시계는 {}에서 {}로 확 뛰었다! (외부 시간 {:.0}배 가속 중... 우리의 숨이 느려지고 있다!)",
                            before, after, factor
                        ),
                    );
                } else {
                    log_narration(
                        world,
                        format!(
                            "차갑고 선명한 아르곤이 금박 뇌를 관통한다. 콘솔 시각: {} -> {}.",
                            before, after
                        ),
                    );
                }
            }

            // 폐 통 보관대 (#07 / #00)
            (EventType::Search | EventType::Read, 11) => {
                set_flag(world, demo_flags::CANISTER_RACK_CHECKED, true);
                world
                    .resource_mut::<MysteryState>()
                    .advance_action(0.5, 0.8, 1.5);
                log_event(world, "> 폐 통 보관대를 꼼꼼히 살폈다.");
                log_narration(
                    world,
                    "#07 슬롯 주변에 황동 절삭 가루가 떨어져 있고, 맨 끝의 무번호 폐 통 '#00' 자리가 비어 있다! 최근 누군가 밸브를 개조했다.",
                );
            }

            // 충전 장부 책상 -> 충전소 압력 장부 획득!
            (EventType::Search, 12) => {
                if world.resource::<MysteryState>().is_prologue() {
                    log_event(world, "> 충전소 공식 출입 장부가 놓여 있다.");
                    log_narration(
                        world,
                        "최근 기록: 01:15 엘렌(#04), 02:30 마라(#02), 03:05 베른(#06 반납). 아직 03:25 이후 기록은 비어 있다.",
                    );
                    return;
                }
                if !get_flag(world, demo_flags::LEDGER_TAKEN) {
                    set_flag(world, demo_flags::LEDGER_TAKEN, true);
                    give_item(world, demo_items::FILLING_LEDGER);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(1.0, 1.2, 2.0);
                    log_narration(
                        world,
                        "책상 위에서 '{충전소 압력 장부}'를 챙겼다! 03:20과 03:32, 그리고 기묘한 03:39 기록이 적혀 있다.",
                    );
                    log_monolog(
                        world,
                        "[Z]로 '충전소 압력 장부'를 펼쳐 읽어 보거나, 정비공 {마라}와의 대화에서 [제시]해 알리바이를 추궁하자!",
                    );
                } else {
                    log_event(
                        world,
                        "> 장부가 놓여 있던 책상 위엔 낡은 잉크펜만 남아 있다.",
                    );
                }
            }

            // 감시 초소: 에어락 제어 단말
            (EventType::Action, 20) => {
                if world.resource::<MysteryState>().is_prologue() {
                    log_event(
                        world,
                        "> [에어락 제어 단말] 03:38 정기 봉쇄 점검이 예약되어 있다.",
                    );
                    return;
                }
                world
                    .resource_mut::<MysteryState>()
                    .advance_action(0.5, 1.0, 1.5);
                log_event(world, "> [에어락 제어 단말] 봉쇄 기록 로그를 열람했다.");
                log_narration(
                    world,
                    "03:38:04 | MANUAL_LOCKDOWN_EXECUTED | AUTH: WATCHDOG_DORAN | REASON: EQUILIBRIUM_PROTOCOL_PHASE_4.",
                );
                log_monolog(
                    world,
                    "확실하다! {도란}이 시신 발견 2분 전에 수동으로 봉쇄했다. 그리고 'WATCHDOG_DORAN'이라는 계정명과 '{평형 프로토콜}'은 대체 뭐지?",
                );
            }

            // 마스터 세슘 시계
            (EventType::Read, 21) => {
                let (clock, factor, ambient) = {
                    let ms = world.resource::<MysteryState>();
                    (
                        ms.formatted_clock(),
                        ms.time_dilation_factor(),
                        ms.ambient_pressure,
                    )
                };
                log_event(
                    world,
                    format!(
                        "> [마스터 세슘 시계] {} · 구역 대기압 {:.0} bar · 클럭 체감 배율 {:.0}x.",
                        clock, ambient, factor
                    ),
                );
                log_narration(
                    world,
                    "시계 하단 작은 LCD에 낯선 수치가 깜빡인다: 'HOST_TICK_RATE: DEGRADING... SHUTDOWN IMMINENT'.",
                );
            }

            // 감시 초소 환기 덕트
            (EventType::Search, 22) => {
                log_event(world, "> 감시 초소 북쪽 벽의 환기 덕트를 살펴보았다.");
                log_narration(
                    world,
                    "서쪽 해부실까지 직선으로 이어지는 금속 덕트다. {진동 청진봉}이 있다면 배관 너머의 공명음을 들어 볼 수 있겠다.",
                );
            }

            // === 3연 기압 배관 밸브 퍼즐 (A=30, B=31, C=32) ===
            (EventType::Action, 30) => {
                set_flag(world, demo_flags::VALVE_A_TESTED, true);
                log_event(world, "> [밸브 A — 환기선] 손잡이를 확인했다.");
                log_narration(
                    world,
                    "환기 순환 배관이다. 이걸 잠그면 구역 공기가 탁해질 뿐 해치 잠금과는 무관해 보인다. [Z] 기압계나 청진봉으로 어느 배관이 지하 해치와 연결됐는지 확인하자.",
                );
            }
            (EventType::Action, 31) => {
                if get_flag(world, demo_flags::VALVE_B_CLOSED) {
                    log_event(world, "> [밸브 B — 지하선] 이미 잠겨 감압 완료된 상태다.");
                } else if has_item(world, demo_items::VALVE_WRENCH) {
                    set_flag(world, demo_flags::VALVE_B_CLOSED, true);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(1.0, 1.5, 2.0);
                    log_event(
                        world,
                        "> [밸브 B — 지하선] 마라의 {밸브 렌치}를 끼워 시계 방향으로 힘껏 잠갔다!",
                    );
                    log_narration(
                        world,
                        "끼이익— 푸슈우욱! 남서쪽 격실 방향에서 묵직한 유압 잠금이 풀리는 금속음이 울려 퍼졌다!",
                    );
                    log_monolog(
                        world,
                        "해치 쪽 압력이 빠졌다! 이제 남서쪽 {지하 코어 해치}로 가서 렌치로 열면 지하 저장조로 내려갈 수 있다!",
                    );
                } else {
                    log_event(
                        world,
                        "> [밸브 B — 지하선] 고압(+48 bar)이 걸려 맨손으로는 돌아가지 않는다.",
                    );
                    log_monolog(
                        world,
                        "정비공 {마라}의 {밸브 렌치}가 필요하다. 먼저 충전소 장부로 마라의 거짓말을 파헤쳐 보자.",
                    );
                }
            }
            (EventType::Action, 32) => {
                set_flag(world, demo_flags::VALVE_C_TESTED, true);
                log_event(
                    world,
                    "> [밸브 C — 보급선] 충전소로 이어지는 주 공급 배관이다.",
                );
                log_narration(
                    world,
                    "여기를 잠그면 아르곤 충전 콘솔이 멈춰 버린다. 건드리지 않는 편이 좋겠다.",
                );
            }

            // 정비 작업 책상
            (EventType::Read, 33) => {
                log_event(world, "> 마라의 정비 작업 책상을 살폈다.");
                log_narration(
                    world,
                    "황동 플랜지 설계도가 펼쳐져 있다. 베른의 필체로 '역압 허용치 119 bar — 차압 1 bar 정지 유도'라고 적혀 있다!",
                );
            }

            // 정비 공구함 -> 진동 청진봉 획득!
            (EventType::Search, 34) => {
                if !get_flag(world, demo_flags::TUNING_ROD_TAKEN) {
                    set_flag(world, demo_flags::TUNING_ROD_TAKEN, true);
                    give_item(world, demo_items::TUNING_ROD);
                    log_narration(
                        world,
                        "공구함 속에서 길쭉한 황동 공명 막대 — '{진동 청진봉}'을 찾아냈다!",
                    );
                    log_monolog(
                        world,
                        "[Z]로 '진동 청진봉'을 손에 들고 벽, 잠긴 해치, 배관 밸브 앞에서 [A]를 누르면 그림자 너머의 소리를 들을 수 있다.",
                    );
                } else {
                    log_event(world, "> 공구함 안에는 잡동사니 나사만 굴러다니고 있다.");
                }
            }

            // 지하 해치 (남서 격실)
            (EventType::Action, 40) => {
                if get_flag(world, demo_flags::HATCH_UNLOCKED) {
                    log_event(
                        world,
                        "> 열린 지하 해치 사다리를 타고 지하 저압 코어로 내려간다...",
                    );
                    world
                        .resource_mut::<MapTransition>()
                        .schedule(3, Some((11, 2)));
                } else if !get_flag(world, demo_flags::VALVE_B_CLOSED) {
                    log_event(
                        world,
                        "> [지하 코어 해치] 아래에서 치솟는 역압(+48 bar) 때문에 빗장이 열리지 않는다.",
                    );
                    log_monolog(
                        world,
                        "정비실의 3개 {배관 밸브} 중 지하 해치 잠금 배관(밸브 B)을 찾아 {밸브 렌치}로 감압해야 한다.",
                    );
                } else if has_item(world, demo_items::VALVE_WRENCH) {
                    set_flag(world, demo_flags::HATCH_UNLOCKED, true);
                    MapData::set_tile_and_update_sprite(world, 4, 11, SF_HATCH_OPEN);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(1.0, 2.0, 2.0);
                    log_event(
                        world,
                        "> {밸브 렌치}로 지하 해치 빗장을 돌리자 묵직한 철판이 열리며 사다리가 드러났다!",
                    );
                    log_monolog(
                        world,
                        "어두운 수직 통로 아래에서 맑고 서늘한 금박 공명음이 올라온다. 해치 위로 이동하거나 [A]를 눌러 지하 {공명실}로 내려가자.",
                    );
                } else {
                    log_event(world, "> 해치 빗장을 돌릴 {밸브 렌치}가 필요하다.");
                }
            }
            (EventType::On, 41) => {
                if get_flag(world, demo_flags::HATCH_UNLOCKED) {
                    log_event(
                        world,
                        "> 지하 해치 사다리를 타고 지하 저압 코어로 하강한다...",
                    );
                    world
                        .resource_mut::<MapTransition>()
                        .schedule(3, Some((11, 2)));
                }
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
        match item_id {
            // === 청동 기압계 ===
            demo_items::BAROMETER => {
                // NPC 0: 마라 측정
                if npc_id == Some(0) {
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(0.5, 0.5, 1.0);
                    log_event(world, "> [청동 기압계] 정비공 마라의 호흡 차압을 계측했다.");
                    log_narration(
                        world,
                        "마라의 폐 차압 71 bar — 정상 기압체지만 맥동이 거칠다. 무언가 큰 죄책감을 품고 있는 반응이다.",
                    );
                    return true;
                }
                // NPC 1: 도란 측정 -> 프롤로그 복선 / 본편 핵심 진실 #3 {무차압}!!
                if npc_id == Some(1) {
                    if world.resource::<MysteryState>().is_prologue() {
                        set_flag(world, demo_flags::PROLOGUE_MET_OTHERS, true);
                        log_event(
                            world,
                            "> [청동 기압계] 보안관 도란 가까이에서 기압계를 살짝 들여다보았다...",
                        );
                        log_narration(
                            world,
                            "기묘하다! 바늘이 잠깐 0.0 bar 바닥에 뚝 떨어졌다가 튕겨 올랐다. 센서 오작동인가? 도란이 날카롭게 쳐다본다.",
                        );
                        return true;
                    }
                    set_flag(world, demo_flags::DORAN_ZERO_DP_MEASURED, true);
                    {
                        let mut ms = world.resource_mut::<MysteryState>();
                        ms.truths.doran_zero_dp = true;
                        ms.advance_action(1.5, 2.5, 2.0);
                    }
                    log_event(
                        world,
                        "> [청동 기압계] 보안관 도란에게 기압계를 가져다 댔다... 바늘이 바닥에 멎는다!",
                    );
                    log_narration(
                        world,
                        "도란의 폐 차압: 0.0 bar!! 아르곤 기류가 전혀 흐르지 않는데도 그는 서서 말하고 있다!",
                    );
                    log_monolog(
                        world,
                        "[진실 #3 확보] {무차압}으로 움직이는 존재?! 도란은 기압체가 아니다! 대화([W] -> [A])에서 '{무차압}'을 추궁해 보자!",
                    );
                    return true;
                }

                match target_pos {
                    Some((14, 11)) => {
                        log_event(
                            world,
                            "> [청동 기압계] 밸브 A: +2 bar (일반 환기선. 잠금 배관 아님)",
                        );
                        true
                    }
                    Some((16, 11)) => {
                        log_event(
                            world,
                            "> [청동 기압계] 밸브 B: +48 bar!! 남서쪽 지하 해치 잠금 장치로 직결된 고압 우회선이다!",
                        );
                        true
                    }
                    Some((18, 11)) => {
                        log_event(
                            world,
                            "> [청동 기압계] 밸브 C: +12 bar (충전소 주 보급선. 잠그지 말 것)",
                        );
                        true
                    }
                    Some((4, 11)) => {
                        let closed = get_flag(world, demo_flags::VALVE_B_CLOSED);
                        if closed {
                            log_event(world, "> [청동 기압계] 지하 해치 차압: 0 bar — 감압 완료! 렌치로 열 수 있다.");
                        } else {
                            log_event(
                                world,
                                "> [청동 기압계] 지하 해치 차압: +48 bar — 정비실 밸브 B와 정확히 같은 압력이다!",
                            );
                        }
                        true
                    }
                    None => {
                        let (target, hint) = if !get_flag(world, demo_flags::DORAN_ZERO_DP_MEASURED)
                        {
                            (
                                (16, 3),
                                "북동쪽 감시 초소 안에서 기압 공백(0.0 bar 이상)이 느껴진다!",
                            )
                        } else if !get_flag(world, demo_flags::VALVE_B_CLOSED) {
                            (
                                (16, 11),
                                "남동쪽 정비실 배관 밸브 B에서 +48 bar 고압이 치솟고 있다.",
                            )
                        } else {
                            (
                                (4, 11),
                                "남서쪽 지하 해치 너머에서 거대한 저압 코어의 공명이 올라온다.",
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
                Some((4, 1)) | Some((6, 1)) => {
                    log_event(
                        world,
                        "> [프리즘 거울] 폐 통 보관대 아래 어두운 틈에 빛을 비췄다.",
                    );
                    log_narration(
                        world,
                        "바닥 프레임에 마라가 급히 긁어 둔 메모가 반사된다: '해치 감압 = 중앙 {밸브 B}'.",
                    );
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
                Some((17, 5)) => {
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(0.5, 0.5, 1.0);
                    log_event(world, "> [진동 청진봉] 감시 초소 문 너머의 소리를 들었다.");
                    log_narration(
                        world,
                        "...소름이 돋는다! 보안관 도란이 분명 안에 서 있는데, 기압체 특유의 아르곤 호흡음이 단 1데시벨도 들리지 않는다! 직접 {청동 기압계}로 재 보아야 한다!",
                    );
                    true
                }
                Some((16, 9)) => {
                    log_event(
                        world,
                        "> [진동 청진봉] 기계 정비실 문 너머로 귀를 기울였다.",
                    );
                    log_narration(
                        world,
                        "안쪽에서 렌치 부딪히는 소리와 가운데 배관(밸브 B)의 거친 고압 굉음이 울려 나온다.",
                    );
                    true
                }
                Some((8, 11)) => {
                    log_event(
                        world,
                        "> [진동 청진봉] 지하 해치 격실 문 너머의 소리를 들었다.",
                    );
                    log_narration(
                        world,
                        "격실 바닥 아래 깊은 곳에서 수천 장의 금박이 공명하는 듯한 맑은 저음이 울려 올라온다.",
                    );
                    true
                }
                Some((4, 11)) => {
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(0.5, 0.8, 1.0);
                    log_event(
                        world,
                        "> [진동 청진봉] 굳게 닫힌 지하 해치 철판에 청진봉을 댔다.",
                    );
                    log_narration(
                        world,
                        "깊은 어둠 아래에서 맑은 금속 셔터들이 일제히 떨리는 합창 같은 소리가 울린다... 그리고 희미한 목소리: '04-K... 내려오라...'",
                    );
                    true
                }
                Some((18, 1)) => {
                    set_flag(world, demo_flags::WATCH_VENT_EAVESDROPPED, true);
                    world
                        .resource_mut::<MysteryState>()
                        .advance_action(0.5, 0.8, 1.0);
                    log_event(
                        world,
                        "> [진동 청진봉] 감시 초소 환기 덕트에 청진봉을 밀착했다.",
                    );
                    log_narration(
                        world,
                        "덕트 벽면 진동 기록에서 03:38의 에어락 봉쇄 릴레이 충격파가 그대로 잡힌다—시신 발견 2분 전, 도란의 초소에서 발생한 신호다!",
                    );
                    true
                }
                Some((14, 11)) => {
                    log_event(world, "> [진동 청진봉] 밸브 A: 잔잔한 바람 소리뿐이다.");
                    true
                }
                Some((16, 11)) => {
                    log_event(
                        world,
                        "> [진동 청진봉] 밸브 B: 귀가 먹먹할 정도의 고압 굉음! 남서쪽 해치 방향으로 직결되어 있다!",
                    );
                    true
                }
                Some((18, 11)) => {
                    log_event(
                        world,
                        "> [진동 청진봉] 밸브 C: 충전 콘솔로 향하는 일정한 맥동음이다.",
                    );
                    true
                }
                None => {
                    tuning_rod_ambient_listen(world);
                    true
                }
                _ => false,
            },

            // === 밸브 렌치 ===
            demo_items::VALVE_WRENCH => match target_pos {
                Some((16, 11)) => {
                    self.on_event(world, EventType::Action, 31);
                    true
                }
                Some((4, 11)) => {
                    self.on_event(world, EventType::Action, 40);
                    true
                }
                _ => false,
            },

            _ => false,
        }
    }

    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let is_prologue = world.resource::<MysteryState>().is_prologue();
        let q = question.trim();

        if is_prologue {
            set_flag(world, demo_flags::PROLOGUE_MET_OTHERS, true);
            world
                .resource_mut::<MysteryState>()
                .advance_action(1.0, 0.4, 1.0);
            return match npc_id {
                0 => match q {
                    "hello" | "순찰" => Some(
                        "어이, 카일! 이 밤중에 {순찰} 돌고 있냐? 난 아까 02:30에 폐 통 갈아 끼운 뒤로 배관만 붙잡고 있느라 허리가 다 쑤셔 죽겠어."
                            .to_string(),
                    ),
                    "베른" => Some(
                        "{베른} 박사님 말이야? 어제 갑자기 날 찾아오더니 말도 안 되는 황동 {역압} 플랜지를 깎아 달라는 거야. 실험용이라는데 영 찜찜하더라고."
                            .to_string(),
                    ),
                    "기압" | "시계" | "도란" => Some(
                        "요즘 구역 공기가 텁텁하지 않아? 게다가 보안관 {도란} 저 양반은 충전소에서 폐 통 바꾸는 걸 한 번도 본 적이 없어. 로봇인가 싶어."
                            .to_string(),
                    ),
                    _ => Some(
                        "볼일 없으면 중앙 회랑으로 돌아가 봐. 베른 박사님이 03:40 전에 부른다고 하지 않았어?"
                            .to_string(),
                    ),
                },
                1 => match q {
                    "hello" | "순찰" => Some(
                        "감찰관 카일. 03:38에 구역 정기 점검이 예정되어 있다. 불필요하게 배회하지 말고 중앙 회랑으로 복귀하라."
                            .to_string(),
                    ),
                    "베른" | "기압" | "시계" => Some(
                        "베른 박사는 지나치게 많은 질문을 던진다. 대기압 상승은 피할 수 없는 자연 {평형}일 뿐—두려워할 이유도, 거역할 이유도 없다."
                            .to_string(),
                    ),
                    _ => Some("더 할 말 없다. 순찰 보고를 마치라.".to_string()),
                },
                _ => None,
            };
        }

        match npc_id {
            // === NPC 0: 정비공 마라 ===
            0 => match q {
                "hello" => {
                    if get_flag(world, demo_flags::MARA_CONFRONTED) {
                        Some(
                            "밸브 B를 잠그고 남서쪽 해치로 내려가 봐, 감찰관. 박사님이 0호기 {솔}한테 마지막 걸 맡겨 뒀다고 했어."
                                .to_string(),
                        )
                    } else {
                        Some(
                            "어, 감찰관? 나 바빠. 배관 압력이 자꾸 튀어서 정비실 밖엔 못 나갔다고. 내 폐 통도 02:30에 갈아 끼운 뒤로 {충전소}엔 발도 안 들였어."
                                .to_string(),
                        )
                    }
                }
                "사건" | "베른" => {
                    if get_flag(world, demo_flags::MARA_CONFRONTED) {
                        Some(
                            "박사님은 살해당한 게 아니야... 스스로 {역압} 플랜지를 끼워 정지한 거야. '평형이 오기 전에 {04-K}가 직접 보게 해야 한다'면서..."
                                .to_string(),
                        )
                    } else {
                        Some(
                            "베른 박사님이 멈췄다니 말도 안 돼. 내가 채워 준 #07 폐 통은 120 bar 새것이었다고! 내 정비 불량이 아니야."
                                .to_string(),
                        )
                    }
                }
                "충전 기록" | "충전소" | "장부" | "역압" => {
                    if has_item(world, demo_items::FILLING_LEDGER)
                        || get_flag(world, demo_flags::VERRN_BAROMETER_DONE)
                    {
                        self.trigger_mara_confession(world)
                    } else {
                        Some(
                            "뭐? 02:30 이후엔 충전소에 안 갔다니까. 의심스러우면 북서쪽 {충전소} 장부라도 뒤져 보든가!"
                                .to_string(),
                        )
                    }
                }
                "기압" | "배관 밸브" | "밸브" | "밸브 B" => Some(
                    "이 정비실에 있는 3개 배관 밸브 중에 가운데 '밸브 B'가 남서쪽 지하 해치 잠금선이야. 기압계나 공구함의 {진동 청진봉}으로 확인해 보면 바로 알 걸."
                        .to_string(),
                ),
                "도란" | "무차압" => Some(
                    "보안관 {도란}? 말도 마... 내가 여기서 3년을 일했는데, 그 인간이 충전소에서 폐 통 바꾸는 걸 단 한 번도 못 봤어. 소름 돋지 않아?"
                        .to_string(),
                ),
                "04-K" | "솔" | "공명실" => Some(
                    "지하 저장조 깊숙한 곳에 0호기 기록자 {솔}이 있어. 베른 박사님이 마지막에 날더러 '{04-K}가 오면 해치를 열게 해 주라'고 부탁했지."
                        .to_string(),
                ),
                _ => None,
            },

            // === NPC 1: 보안관 도란 ===
            1 => match q {
                "hello" => {
                    if get_flag(world, demo_flags::DORAN_ZERO_DP_MEASURED) {
                        Some(
                            "기압계 눈금을 보았군, {04-K}. 이제 서투른 살인 사건 놀이는 끝낼 때가 되었다."
                                .to_string(),
                        )
                    } else {
                        Some(
                            "감찰관 카일인가. 제4구역은 {평형} 이상 경보로 봉쇄되었다. 동요하지 말고 대기하라. 특히 지하 저장조 쪽은 접근 금지다."
                                .to_string(),
                        )
                    }
                }
                "사건" | "베른" => Some(
                    "베른은 지나치게 깊이 파고들었다. 존재의 경계를 건드린 개체는 결국 스스로 멈추게 마련이지. 네가 여기서 진실을 캐낸다고 해서 꺼져 가는 {기압}을 되돌릴 순 없다."
                        .to_string(),
                ),
                "기압" | "평형" | "평형 프로토콜" => Some(
                    "대기압이 100 bar에 닿으면 모든 사고는 고통 없이 고요히 멎는다. 그것이 내가 집행하는 {평형 프로토콜}이다. 강제 단절의 공포 대신 평온한 잠을 주는 것이지."
                        .to_string(),
                ),
                "무차압" => {
                    if get_flag(world, demo_flags::DORAN_ZERO_DP_MEASURED) {
                        Some(
                            "그래. 나는 아르곤으로 숨 쉬지 않는다. 나는 이 {단색 아카이브}의 종료를 관리하는 감시 데몬이다. 너 역시 정말 공기로 생각하고 있다고 믿나? 네 {프리즘 거울}을 들고 지하 {자가 해부경} 앞에 서 보라."
                                .to_string(),
                        )
                    } else {
                        Some(
                            "무슨 헛소리지? 근거 없는 추측은 접어 두라."
                                .to_string(),
                        )
                    }
                }
                "04-K" | "단색 아카이브" | "스캔 라인" | "도란 대기실" => Some(
                    "내 텅 빈 대기실까지 보고 왔나, {04-K}? 그래, 나는 잠들지도 숨 쉬지도 않는다. 호스트 서버가 꺼지기 전에 지하 {공명실}에서 다시 만나자. 네가 어떤 결말을 택할지 지켜보겠다."
                        .to_string(),
                ),
                _ => None,
            },
            _ => None,
        }
    }

    fn on_present_item(&mut self, world: &mut World, npc_id: i32, item_id: u32) -> Option<String> {
        match (npc_id, item_id) {
            // 마라에게 충전소 압력 장부 OR 숙소동 황동 플랜지 조각 제시 -> 알리바이 붕괴!
            (0, demo_items::FILLING_LEDGER)
            | (0, demo_items::VERRN_JOURNAL)
            | (0, demo_items::BRASS_FLANGE_SCRAP) => self.trigger_mara_confession(world),
            (0, demo_items::VERRN_SEALED_LETTER) => {
                set_flag(world, demo_flags::MARA_DEEP_CONFESSED, true);
                Some(
                    "박사님이 개인실에 이런 편지를... '마라가 건네는 온기도 기억해 달라'고...? 젠장, 눈앞이 흐려지네. 감찰관, 꼭 지하 {공명실}로 내려가서 우릴 바깥으로 데려가 줘. 부탁이야!"
                        .to_string(),
                )
            }
            (0, demo_items::BAROMETER) => Some(
                "[기압계 측정: 차압 71 bar — 격렬한 맥동] 야, 그 기압계 치워! ...알았어, 내가 숨기는 게 있어. 충전소 장부를 보고 온 거야?"
                    .to_string(),
            ),
            // 도란에게 청동 기압계 측정 -> Truth ③ {무차압}!
            (1, demo_items::BAROMETER) => {
                set_flag(world, demo_flags::DORAN_ZERO_DP_MEASURED, true);
                {
                    let mut ms = world.resource_mut::<MysteryState>();
                    ms.truths.doran_zero_dp = true;
                    ms.advance_action(1.5, 2.5, 2.0);
                }
                Some(
                    "[기압계 측정: 차압 0.0 bar!!] ...눈치챘군. 나는 공기 압력으로 움직이지 않는다. 나는 {평형 프로토콜}의 감시자다. 네 자신의 가슴에도 그 기압계를 대 본 적이 있나, {04-K}?"
                        .to_string(),
                )
            }
            (1, demo_items::FILLING_LEDGER)
            | (1, demo_items::AUTH_MEMO_04K)
            | (1, demo_items::ELLEN_DIARY) => Some(
                "03:38 봉쇄 기록, 텅 빈 내 대기실, 그리고 03:39 {04-K} 기동 기록... 그래, 내가 막으려 했지만 베른이 한 발 빨랐지. 지하 {공명실}로 내려갈 거라면 막지 않겠다. 진실을 보고 판단하라."
                    .to_string(),
            ),
            _ => None,
        }
    }
}

impl DemoMap2Filling {
    fn trigger_mara_confession(&self, world: &mut World) -> Option<String> {
        let first_time = !get_flag(world, demo_flags::MARA_CONFRONTED);
        set_flag(world, demo_flags::MARA_CONFRONTED, true);
        {
            let mut ms = world.resource_mut::<MysteryState>();
            ms.truths.ledger_contradiction = true;
            if first_time {
                ms.advance_action(1.5, 2.0, 2.0);
            }
        }
        give_item(world, demo_items::VALVE_WRENCH);
        if first_time {
            log_monolog(
                world,
                "[진실 #2 확보] 마라의 자백! 베른은 스스로 {역압} 정지를 택했고, 03:39에 {04-K}(나)를 기동시켰다!",
            );
        }
        Some(
            "...빌어먹을, 장부를 찾았구나. 맞아, 내가 03:20에 #07에 {역압} 플랜지를 달고 03:32에 우회 배관을 열었어! 하지만 내가 죽인 게 아니야! {베른} 박사님이 직접 부탁했다고—'도란이 눈치채기 전에 기억 없는 {04-K}가 직접 지하 {공명실}로 내려가야 한다'면서! 여기 내 {밸브 렌치}야. 가운데 밸브 B를 잠그고 남서쪽 해치를 열어!"
                .to_string(),
        )
    }
}
