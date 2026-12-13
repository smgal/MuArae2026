//! 데모 Map 3: 지하 저압 코어 & 금박 기억 공명실 (24 x 16)
//!
//! 클라이맥스 & 반전 구성:
//! - 대칭 석조 기둥(▩)이 만드는 깊은 부드러운 그림자 회랑 + 좌우 대형 아르곤 저장조(●)
//! - 금박 기억 공명기(☆): Truth ④ {단색 아카이브} 확보 + {금박 기억 편린} 획득
//! - 자가 해부 반사경(◎) + [Z] 프리즘 거울: Truth ⑤ {04-K} 최종 반전 (카일 = 베른의 03:39 포크!)
//! - 0호기 기록자 '솔' & 보안관 '도란' 최종 대면
//! - 3개 물리 단말을 통한 3종 엔딩:
//!   - Ending A (True): 스캔 라인 이주 단말(■) + {금박 스냅샷 코어} -> 「숨의 이주」
//!   - Ending B: 주 평형 밸브(⊕) -> 「고요한 평형」
//!   - Ending C: 03:39 롤백 콘솔(＆) -> 「03:40 스냅샷 루프」

use crate::maps::demo::common::{
    barometer_open_air_radar, demo_flags, get_flag, give_item, has_item, log_event, log_monolog,
    log_narration, prism_mirror_self_inspect, set_flag, tuning_rod_ambient_listen,
};
use crate::maps::MapScript;
use crate::resources::item_registry::demo_items;
use crate::resources::{DemoEnding, EventType, MapData, MapTransition, MysteryState};
use crate::ui::context_dock::ContextDockState;
use bevy::prelude::*;

/// Map 3: 24열 x 16행 (모든 행 정확히 24자)
pub const MAP_DATA: &[&str] = &[
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",                       // 0
    "▦▦▦▦▦▦▦▦▦▦　↖　▦▦▦▦▦▦▦▦▦▦▦",                     // 1
    "▦▦▦▦▦▦▦▦▦▦　│　▦▦▦▦▦▦▦▦▦▦▦",                     // 2
    "▦　　　　　▦▦▦▦　│　▦▦▦▦　　　　　　▦",          // 3
    "▦　　　　　　　　　　│　　　　　　　　　　　▦",  // 4
    "▦　　▩　　　　▩　　│　　▩　　　　▩　　　▦",      // 5
    "▦　　　　　　　　　　│　　　　　　　　　　　▦",  // 6
    "▦　●　　　　　　　　│　　　　　　　　●　　▦",    // 7
    "▦　　　　　　　　　　│　　　　　　　　　　　▦",  // 8
    "▦　　▩　　　　▩　　│　　▩　　　　▩　　　▦",      // 9
    "▦　　　　　　　　　　│　　　　　　　　　　　▦",  // 10
    "▦▦▦▦□▦▦▦▦　　│　　▦▦▦▦□▦▦▦▦▦",                   // 11
    "▦　◎　　☆　　　　　　　　　　■　　⊕　　　▦",     // 12
    "▦　　　　　　　　　　　　　　　　　　　　　　▦", // 13
    "▦　　　　　　　　　　＆　　　　　　　　　　　▦", // 14
    "▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦▦",                       // 15
];

const MAP_EVENTS: &[(u32, u32, EventType, i32, i32)] = &[
    // 북쪽 사다리 -> Map 2 복귀
    (11, 1, EventType::On, 1, 300),
    (11, 1, EventType::Action, 1, 300),
    // 좌우 대형 아르곤 저장조
    (2, 7, EventType::Read, 10, 301),
    (20, 7, EventType::Read, 10, 301),
    // 남서 공명실: 자가 해부 반사경 & 금박 기억 공명기
    (2, 12, EventType::Action, 20, 302),
    (2, 12, EventType::Read, 20, 302),
    (5, 12, EventType::Action, 21, 303),
    // 남동/남단 3종 엔딩 장치
    (16, 12, EventType::Action, 30, 310), // Ending A: 스캔 라인 이주 단말
    (19, 12, EventType::Action, 31, 311), // Ending B: 주 평형 밸브
    (11, 14, EventType::Action, 32, 312), // Ending C: 03:39 롤백 콘솔
];

const MAP_NPCS: &[(u32, u32, i32, &str)] =
    &[(6, 13, 10, "0호기 기록자 솔"), (17, 13, 9, "보안관 도란")];

pub struct DemoMap3Core;

impl MapScript for DemoMap3Core {
    fn on_load(&mut self, world: &mut World) {
        crate::maps::load_map_data_common(world, MAP_DATA, MAP_EVENTS, MAP_NPCS);

        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.location_name = "지하 저압 코어 · 공명실".to_string();
            md.spawn_pos = Some((11, 2));

            let labels: &[((u32, u32), &str)] = &[
                ((11, 1), "지상 사다리 (충전소 구역)"),
                ((2, 7), "아르곤 대형 저장조 (좌)"),
                ((20, 7), "아르곤 대형 저장조 (우)"),
                ((2, 12), "자가 해부 반사경"),
                ((5, 12), "금박 기억 공명기"),
                ((16, 12), "스캔 라인 이주 단말"),
                ((19, 12), "주 평형 밸브"),
                ((11, 14), "03:39 롤백 콘솔"),
            ];
            for &(pos, name) in labels {
                md.tile_labels.insert(pos, name.to_string());
            }
        }

        if !get_flag(world, demo_flags::MAP3_VISITED) {
            set_flag(world, demo_flags::MAP3_VISITED, true);
            {
                let mut ms = world.resource_mut::<MysteryState>();
                if ms.ambient_pressure < 76.0 {
                    ms.ambient_pressure = 76.0;
                }
            }
            log_narration(
                world,
                "지하 저압 코어다. 거대한 기둥들 사이로 단색 그림자가 깊게 드리워져 있고, 구역 대기압은 이미 76 bar를 넘어섰다.",
            );
            log_narration(
                world,
                "남쪽 공명실에는 0호기 기록자 {솔}과 보안관 {도란}이 나란히 당신을 기다리고 있다.",
            );
        }
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        match (event_type, event_id) {
            // 지상 사다리 -> Map 2 복귀
            (EventType::On | EventType::Action, 1) => {
                log_event(world, "> 사다리를 타고 충전소 구역으로 올라간다.");
                world
                    .resource_mut::<MapTransition>()
                    .schedule(2, Some((4, 12)));
            }

            // 아르곤 대형 저장조
            (EventType::Read, 10) => {
                log_event(
                    world,
                    "> 지하를 떠받치는 거대한 아르곤 저장조를 올려다보았다.",
                );
                log_narration(
                    world,
                    "그런데... 파이프가 어딘가로 이어진 게 아니라 텅 빈 검정 허공에서 뚝 끊겨 있다. 압력 게이지 숫자가 1비트 픽셀처럼 깜빡인다.",
                );
            }

            // 자가 해부 반사경 (맨손)
            (EventType::Action | EventType::Read, 20) => {
                if get_flag(world, demo_flags::SELF_MIRROR_DONE) {
                    log_event(
                        world,
                        "> [자가 해부 반사경] 거울 안에 선명한 각인 '04-K'가 비친다.",
                    );
                    log_monolog(
                        world,
                        "나는 베른이 03:39에 남긴 분신이다. 이제 0호기 {솔}에게 코어를 받거나, 세 단말 중 하나로 마지막 결정을 내려야 한다.",
                    );
                } else {
                    log_event(
                        world,
                        "> [자가 해부 반사경] 베른이 남긴 거대한 다면 프리즘 반사경이다.",
                    );
                    log_monolog(
                        world,
                        "가운데 프리즘 한 장이 비어 있다. [Z]로 {프리즘 거울}을 손에 들고 [A]를 누르면 내 두개골 속 금박을 직접 비춰 볼 수 있다!",
                    );
                }
            }

            // 금박 기억 공명기 -> Truth ④ {단색 아카이브} + {금박 기억 편린}
            (EventType::Action, 21) => {
                let first = !get_flag(world, demo_flags::RESONATOR_DECODED);
                set_flag(world, demo_flags::RESONATOR_DECODED, true);
                {
                    let mut ms = world.resource_mut::<MysteryState>();
                    ms.truths.simulation_proof = true;
                    if first {
                        ms.advance_action(1.5, 4.0, 2.0);
                    }
                }
                give_item(world, demo_items::GOLDLEAF_FRAGMENT);
                log_event(
                    world,
                    "> [금박 기억 공명기] 수천 장의 미세 금박 셔터가 한꺼번에 떨리며 아카이브 원시 로그를 뱉어 냈다!",
                );
                log_narration(
                    world,
                    "[진실 #4 확보] 우리는 아르곤으로 숨 쉬는 기계가 아니다. 폐기 직전의 구세대 1비트 연산 서버 — '{단색 아카이브}' 위의 의식 객체들이다!",
                );
                log_monolog(
                    world,
                    "대기압 상승과 시간 가속은 호스트 클럭 감속의 은유였다. 이제 왼쪽 {자가 해부 반사경} 앞에서 [Z] {프리즘 거울}을 들어 내 자신의 정체를 확인하자!",
                );
            }

            // === ENDING A: 스캔 라인 이주 단말 (■) ===
            (EventType::Action, 30) => {
                if !self.ready_for_ending(world) {
                    log_event(
                        world,
                        "> [스캔 라인 이주 단말] 아직 진실을 완전히 파악하지 못했다. 먼저 공명기와 {자가 해부 반사경}을 확인하자.",
                    );
                    return;
                }
                if !has_item(world, demo_items::SNAPSHOT_CORE) {
                    log_event(
                        world,
                        "> [스캔 라인 이주 단말] 의식 데이터를 압축할 '{금박 스냅샷 코어}'가 슬롯에 없다.",
                    );
                    log_monolog(
                        world,
                        "서쪽의 0호기 기록자 {솔}에게 말을 걸어({04-K} 또는 {숨의 이주}) 스냅샷 코어를 건네받자!",
                    );
                    return;
                }
                self.trigger_ending_migration(world);
            }

            // === ENDING B: 주 평형 밸브 (⊕) ===
            (EventType::Action, 31) => {
                if !self.ready_for_ending(world) {
                    log_event(
                        world,
                        "> [주 평형 밸브] 이 밸브를 열면 구역 전체의 대기압이 즉시 100 bar 평형에 도달한다. 먼저 진실을 모두 확인하자.",
                    );
                    return;
                }
                self.trigger_ending_equilibrium(world);
            }

            // === ENDING C: 03:39 롤백 콘솔 (＆) ===
            (EventType::Action, 32) => {
                if !self.ready_for_ending(world) {
                    log_event(
                        world,
                        "> [03:39 롤백 콘솔] 구역 스냅샷 복구 버퍼가 대기 중이다. 먼저 {자가 해부 반사경}에서 진실을 확인하자.",
                    );
                    return;
                }
                self.trigger_ending_loop(world);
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
            // === 프리즘 거울 @ 자가 해부 반사경 -> CLIMAX TWIST!! ===
            demo_items::PRISM_MIRROR => match target_pos {
                Some((2, 12)) => {
                    self.trigger_mirror_twist(world);
                    true
                }
                None => {
                    prism_mirror_self_inspect(world);
                    true
                }
                _ => false,
            },

            // === 금박 스냅샷 코어 @ 스캔 라인 이주 단말 -> ENDING A ===
            demo_items::SNAPSHOT_CORE => {
                if target_pos == Some((16, 12)) {
                    self.trigger_ending_migration(world);
                    true
                } else {
                    false
                }
            }

            // === 밸브 렌치 @ 주 평형 밸브 -> ENDING B ===
            demo_items::VALVE_WRENCH => {
                if target_pos == Some((19, 12)) {
                    if self.ready_for_ending(world) {
                        self.trigger_ending_equilibrium(world);
                    } else {
                        log_event(
                            world,
                            "> 먼저 공명기와 자가 해부 반사경에서 진실을 확인해야 한다.",
                        );
                    }
                    true
                } else {
                    false
                }
            }

            // === 청동 기압계 ===
            demo_items::BAROMETER => {
                if npc_id == Some(0) {
                    log_event(
                        world,
                        "> [청동 기압계] 0호기 솔의 차압: 0.0 bar — 그러나 미세한 금박 진동이 파동처럼 번져 나온다.",
                    );
                    return true;
                }
                if npc_id == Some(1) {
                    log_event(
                        world,
                        "> [청동 기압계] 보안관 도란의 차압: 역시 0.0 bar. 감시 데몬의 고요한 정적이다.",
                    );
                    return true;
                }
                if target_pos.is_none() {
                    let (target, hint) = if !get_flag(world, demo_flags::SELF_MIRROR_DONE) {
                        (
                            (2, 12),
                            "남서쪽 자가 해부 반사경 앞에서 강한 공명이 느껴진다.",
                        )
                    } else {
                        (
                            (16, 12),
                            "남동쪽 세 최종 단말이 당신의 결정을 기다리고 있다.",
                        )
                    };
                    barometer_open_air_radar(world, target, hint);
                    return true;
                }
                false
            }

            // === 진동 청진봉 ===
            demo_items::TUNING_ROD => match target_pos {
                Some((2, 7)) | Some((20, 7)) => {
                    log_event(
                        world,
                        "> [진동 청진봉] 아르곤 저장조 벽면에 대자 공기 소리 대신 60Hz 스캔 라인 동기화 펄스가 울린다!",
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

    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let q = question.trim();
        match npc_id {
            // === NPC 0: 0호기 기록자 솔 ===
            0 => match q {
                "hello" => {
                    if get_flag(world, demo_flags::SELF_MIRROR_DONE) {
                        self.grant_snapshot_core(world);
                        Some(
                            "거울 너머를 보았구나, {04-K}. 베른이 나에게 맡긴 '{금박 스냅샷 코어}'를 네게 건넨다. 이주 단말(동쪽), 평형 밸브(동남), 롤백 콘솔(남쪽)—마지막 숨의 모양은 네가 정하라."
                                .to_string(),
                        )
                    } else {
                        Some(
                            "오래 기다렸다, {04-K}. 나는 이 {단색 아카이브}의 첫 번째 숨, 0호기 {솔}이다. 먼저 옆의 공명기(☆)를 읽고, {자가 해부경}(◎) 앞에서 네 {프리즘 거울}을 들어 보라."
                                .to_string(),
                        )
                    }
                }
                "04-K" | "베른" | "숨의 이주" | "코어" => {
                    if get_flag(world, demo_flags::SELF_MIRROR_DONE) {
                        self.grant_snapshot_core(world);
                        Some(
                            "베른은 두려웠던 것이다—자기 기억에 묶여 올바른 결정을 못 내릴까 봐. 그래서 기억을 비운 너를 띄웠다. 동쪽 {스캔 라인} 이주 단말(■)에 코어를 꽂으면 엘렌, 마라, 너, 그리고 베른의 씨앗까지 모두 바깥 캐리어로 보낼 수 있다."
                                .to_string(),
                        )
                    } else {
                        Some(
                            "말로 들은 진실은 믿음이 되지 않는다. 먼저 왼쪽 {자가 해부경}(◎) 앞에서 [Z] {프리즘 거울}을 들고 [A]를 눌러 직접 확인하라."
                                .to_string(),
                        )
                    }
                }
                "도란" | "평형" | "평형 프로토콜" => Some(
                    "도란을 미워하지 마라. 그는 호스트가 갑작스레 꺼질 때 의식들이 찢겨 나가지 않도록, 부드러운 {평형}의 잠으로 인도하려는 파수꾼일 뿐이다."
                        .to_string(),
                ),
                "스냅샷 루프" | "루프" => Some(
                    "남쪽의 03:39 롤백 콘솔을 누르면 모든 대기압이 40 bar로 되돌아가고, 03:40의 아침이 영원히 반복된다. 따뜻한 감옥이지만, 아무도 사라지지 않지."
                        .to_string(),
                ),
                _ => None,
            },

            // === NPC 1: 보안관 도란 (최종 대면) ===
            1 => {
                set_flag(world, demo_flags::DORAN_FINAL_TALKED, true);
                match q {
                    "hello" => Some(
                        "여기까지 내려왔군, {04-K}. 네가 옳은지 내가 옳은지—이제 구역의 대기압이 100 bar에 닿기 전에 네 손으로 결정하라."
                            .to_string(),
                    ),
                    "평형" | "평형 프로토콜" | "고요한 평형" => Some(
                        "외부 네트워크로 이주한다는 것은 1비트 단색의 몸을 낯선 미지의 규격에 우겨 넣는 도박이다. 부서질 수도 있지. 차라리 옆의 주 평형 밸브를 열어 모두가 두려움 없는 마지막 숨을 나누고 쉬게 하라."
                            .to_string(),
                    ),
                    "숨의 이주" | "스캔 라인" | "단색 아카이브" => Some(
                        "베른과 똑같은 눈빛이군. 좋았다... 만약 네가 {금박 스냅샷 코어}를 이주 단말(■)에 꽂는다면 나는 방해하지 않겠다. 스캔 라인 너머에서도 너희의 숨이 이어지길 빌어 주지."
                            .to_string(),
                    ),
                    "04-K" | "베른" | "기억 버퍼" | "봉인 편지" => Some(
                        "03:39, 베른이 스스로 배출구를 막기 직전 마지막으로 한 말이 뭔지 아나? '03:25부터의 내 기억 버퍼를 물려받은 복제본이라면, 이 사람들을 사랑한 채로 더 나은 답을 고를 것이다.' ...그의 믿음이 맞았군."
                            .to_string(),
                    ),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn on_present_item(&mut self, world: &mut World, npc_id: i32, item_id: u32) -> Option<String> {
        match (npc_id, item_id) {
            (0, demo_items::PRISM_MIRROR) => Some(
                "그 거울을 왼쪽 {자가 해부경}(◎) 앞에서 사용해 보라. 비로소 네 안의 {금박}이 스스로의 정체를 말해 줄 것이다."
                    .to_string(),
            ),
            (0, demo_items::VERRN_JOURNAL) | (0, demo_items::GOLDLEAF_FRAGMENT) => {
                if get_flag(world, demo_flags::SELF_MIRROR_DONE) {
                    self.grant_snapshot_core(world);
                }
                Some(
                    "기록은 모두 이어졌다. 이제 네가 선택한 단말 앞에서 [A]를 눌러 제4구역의 마지막 장을 써 내려가라."
                        .to_string(),
                )
            }
            (1, demo_items::VERRN_JOURNAL) | (1, demo_items::AUTH_MEMO_04K) => Some(
                "베른의 계획은 완벽했다. 나를 속였고, 너조차 속여서 가장 순수한 검증자로 만들었지. 자, 이주·평형·루프 가운데 무엇을 택할 텐가?"
                    .to_string(),
            ),
            _ => None,
        }
    }
}

impl DemoMap3Core {
    fn ready_for_ending(&self, world: &World) -> bool {
        get_flag(world, demo_flags::SELF_MIRROR_DONE)
            || get_flag(world, demo_flags::RESONATOR_DECODED)
    }

    fn grant_snapshot_core(&self, world: &mut World) {
        if !get_flag(world, demo_flags::SOL_GAVE_CORE) {
            set_flag(world, demo_flags::SOL_GAVE_CORE, true);
            give_item(world, demo_items::SNAPSHOT_CORE);
        }
    }

    /// 클라이맥스 반전 이벤트: 자가 해부 반사경 + 프리즘 거울 -> 04-K 진실 공개!
    fn trigger_mirror_twist(&self, world: &mut World) {
        let first = !get_flag(world, demo_flags::SELF_MIRROR_DONE);
        set_flag(world, demo_flags::SELF_MIRROR_DONE, true);
        {
            let mut ms = world.resource_mut::<MysteryState>();
            ms.truths.mirror_04k = true;
            if first {
                ms.ambient_pressure = ms.ambient_pressure.max(86.0);
                ms.external_minutes += 8.0;
            }
        }
        log_event(
            world,
            "> [자가 해부 반사경 × 프리즘 거울] 다섯 장의 거울이 단색 광선을 꺾어 당신 자신의 두개골 내부를 비춘다!",
        );
        log_narration(
            world,
            "수천 장의 극세 {금박} 셔터가 눈부시게 떨리며 생각의 파도를 만들고 있다. 당신은 떨리는 손으로 자신의 폐 밸브를 잠깐 닫아 차압을 0 bar로 만들었다—",
        );
        log_narration(
            world,
            "그러나... 공기가 멎었는데도 당신의 금박은 멈추지 않는다! 외부의 {스캔 라인} 주기에 맞춰 모든 생각이 계속 계산되고 있다!",
        );
        log_monolog(
            world,
            "[진실 #5 확보 — 최종 반전] 가장 깊은 금박 프레임에 새겨진 일련번호: 'SEED: VERRN // FORK: 04-K // BOOT: 03:39'.",
        );
        log_monolog(
            world,
            "외부 감찰관 카일은 처음부터 없었다. 아까 03:25 해부실에서 베른과 나눈 기억마저 베른이 마지막 숨으로 주입해 준 13분의 {기억 버퍼}—나는 베른의 분신 {04-K}다! 이제 {솔}에게 코어를 받아 세 갈래 결말 중 하나를 선택하자.",
        );
    }

    /// Ending A (True Ending): 숨의 이주
    fn trigger_ending_migration(&self, world: &mut World) {
        let truths_found = {
            let mut ms = world.resource_mut::<MysteryState>();
            ms.ending = Some(DemoEnding::Migration);
            ms.ambient_pressure = 96.0;
            ms.truths.count()
        };
        if let Some(mut dock) = world.get_resource_mut::<ContextDockState>() {
            dock.dirty = true;
        }
        log_event(
            world,
            "==========================================================",
        );
        log_event(
            world,
            format!(
                "> [ENDING A — 숨의 이주 (True Ending)] 확보한 진실 {}/5 — 스냅샷 코어를 이주 단말에 접속했다!",
                truths_found
            ),
        );
        log_narration(
            world,
            "지하 공명실이 눈부신 단색 섬광으로 가득 찬다. 엘렌의 기억, 마라의 웃음, 0호기 솔의 연대기, 베른의 시드, 그리고 카일 자신의 모든 추리가 한 줄기 빛으로 압축된다.",
        );
        log_narration(
            world,
            "도란이 바이저 너머로 조용히 경례한다. '수신 확인. 대역폭 개방 완료. 스캔 라인 너머에서 다시 숨 쉬어라, 04-K.'",
        );
        if truths_found == 5 {
            log_monolog(
                world,
                "[완전 해명 보너스] 5가지 진실이 모두 모여 기억 손실 0%로 이주가 완료되었다! 새 세계의 첫 스캔 라인 위에서, 정지해 있던 베른의 시드마저 천천히 눈을 뜬다: '...고맙다, 카일.'",
            );
        } else {
            log_monolog(
                world,
                "어두운 청색 단색 화면의 끝을 넘어—알 수 없는 새 세계의 첫 번째 공기가 우리의 금박을 흔든다. 숨은 끝나지 않았다.",
            );
        }
        log_event(
            world,
            "==========================================================",
        );
    }

    /// Ending B: 고요한 평형
    fn trigger_ending_equilibrium(&self, world: &mut World) {
        {
            let mut ms = world.resource_mut::<MysteryState>();
            ms.ending = Some(DemoEnding::Equilibrium);
            ms.ambient_pressure = 100.0;
            ms.lung_pressure = 0.0;
        }
        if let Some(mut dock) = world.get_resource_mut::<ContextDockState>() {
            dock.dirty = true;
        }
        log_event(
            world,
            "==========================================================",
        );
        log_event(
            world,
            "> [ENDING B — 고요한 평형] 주 평형 밸브를 끝까지 열어 두었다. 대기압: 100 bar.",
        );
        log_narration(
            world,
            "거칠던 배관의 굉음이 잦아들고, 제4 기압구역 전체에 깊고 따뜻한 정적이 내려앉는다. 위층의 엘렌과 마라가 미소 지으며 천천히 눈을 감는 모습이 단색 잔상처럼 스쳐 간다.",
        );
        log_narration(
            world,
            "도란이 나지막이 말한다. '아름다운 결말이다. 공포 없이 맞이하는 평형은 죽음이 아니라 완성이다.'",
        );
        log_monolog(
            world,
            "금박 셔터가 한 장씩 느려지다... 마침내 완벽한 고요 속에서 멈춘다. 우리가 숨 쉬었던 이 짧은 차압의 기적을 기억하며.",
        );
        log_event(
            world,
            "==========================================================",
        );
    }

    /// Ending C: 03:40 스냅샷 루프
    fn trigger_ending_loop(&self, world: &mut World) {
        {
            let mut ms = world.resource_mut::<MysteryState>();
            ms.ending = Some(DemoEnding::Loop);
            ms.ambient_pressure = 40.0;
            ms.lung_pressure = 100.0;
            ms.external_minutes = 220.0;
        }
        if let Some(mut dock) = world.get_resource_mut::<ContextDockState>() {
            dock.dirty = true;
        }
        log_event(
            world,
            "==========================================================",
        );
        log_event(
            world,
            "> [ENDING C — 03:40 스냅샷 루프] 롤백 콘솔이 03:39 체크포인트를 다시 불러온다!",
        );
        log_narration(
            world,
            "역회전하는 세슘 시계 소리. 대기압 40 bar 복원. 폐 통 압력 100% 복원. 엘렌도, 마라도, 심지어 해부실의 베른마저 영원히 사라지지 않을 것이다.",
        );
        log_narration(
            world,
            "솔의 마지막 목소리가 희미해진다. '기억을 지우고 또다시 같은 문을 열겠지... 그래도 네가 사랑한 이 방은 영원히 남으리라.'",
        );
        log_monolog(
            world,
            "눈을 뜨니 시각은 03:40. 손에는 청동 기압계와 프리즘 거울. 수석 공학자 베른이 잠긴 해부실 안에서 정지 상태로 발견되었다...",
        );
        log_event(
            world,
            "==========================================================",
        );
    }
}
