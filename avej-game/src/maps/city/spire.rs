//! 선우 백탑 (10층 초고층 빌딩: Map 111 = 1F ~ Map 120 = 10F)
//! 모든 층(1F..=10F)이 비상 계단(층별 연속 이동)과 고속 승강기(주요 층 직통 이동)로 완벽히 연결된다!
//!
//! - 1F (111): 대리석 중앙 로비 & 보안 접수대 (정부 구역 광장 출구)
//! - 2F (112): 외주 협력 접수층 (출입 로그 단말)
//! - 3F (113): 광선 회선 분배실 (중층 승강기 해독 단말)
//! - 4F (114): 신경 공학 연구동 (신경 봉인 해제키 + 은지 오빠의 연구 기록)
//! - 5F (115): 백색 실내 공중 정원 (늙은 정원사 + 유리 온실)
//! - 6F (116): 가문 기록 서고 (선우 가문 연대기 3p)
//! - 7F (117): 자동 경비 통제층 (움직이는 중장갑 경호 안드로이드 2기 + 상층 방벽 회로!)
//! - 8F (118): 선우 가문 화랑 (환영 예술가 재혁과의 대면 & 돌파)
//! - 9F (119): 백야 중앙 관제실 (차 실장의 최후 고백 & 붕괴)
//! - 10F (120): 최상층 펜트하우스 & 첨탑 공명 단말 (선우 세화, 유리, 3종 최종 엔딩!)

use crate::maps::city::common::*;
use crate::maps::{load_map_data_common, MapScript};
use crate::resources::item_registry::city_items;
use crate::resources::{CityEnding, CityState, EventType, MapData};
use bevy::prelude::*;

/// 19 × 12 표준 백탑 층 템플릿 (모든 행 정확히 19글자!)
pub const FLOOR_1_GRID: &[&str] = &[
    "田田田田田田田田田田田田田田田田田田田", // 00 (19)
    "田♧・・・■・・・昇・・・■・・・♧田", // 01 (19)
    "田・・・・・・・・・・・・・・・↗・田", // 02 (19)
    "田・・・┳┳┳・・・・・・┳┳┳・・田", // 03 (19)
    "田・・・・・・・・・・・・・・・・・田", // 04 (19)
    "田・▲・・・・・・回・・・・・・▲・田", // 05 (19)
    "田・・・・・・・・・・・・・・・・・田", // 06 (19)
    "田・・・Ⅱ・п・・・・・・Ⅱ・п・・田", // 07 (19)
    "田・・・・・・・・・・・・・・・・・田", // 08 (19)
    "田・♧・・・・・・・・・・・・♧・・田", // 09 (19)
    "田・・・・・・・・・・・・・・・・・田", // 10 (19)
    "田田田田田田田田□＊□田田田田田田田田", // 11 (19)
];

pub const FLOOR_2_GRID: &[&str] = &[
    "田田田田田田田田田田田田田田田田田田田", // 00
    "田・■・◇・・・昇・・・◇・■・・・田", // 01
    "田・・・・・・・・・・・・・・・↗・田", // 02
    "田・・∏・п・・・・・・∏・п・・・田", // 03
    "田・・・・・・・・・・・・・・・・・田", // 04
    "田田田田＊田田・・・田田＊田田田田田田", // 05
    "田・・・・・・・・・回・・・・・・・田", // 06
    "田・◆・・・◆・・・・・・◆・・・◆田", // 07
    "田・・・・・・・・・・・・・・・・・田", // 08
    "田・・・・・・・・・・・・・・・↙・田", // 09
    "田・♧・・・・・・・・・・・・・・・田", // 10
    "田田□田田□田田田田田田田□田田□田田", // 11
];

pub const FLOOR_3_GRID: &[&str] = &[
    "田田田田田田田田田田田田田田田田田田田", // 00
    "田・機・■・・・昇・・・■・機・・・田", // 01
    "田・・・・・・・・・・・・・・・↗・田", // 02
    "田・──機─────────機──・田", // 03
    "田・・・・・・・・・回・・・・・・・田", // 04
    "田・・機・・・・★・・・・機・・・・田", // 05
    "田・・・・・・・・・・・・・・・・・田", // 06
    "田・・機・・・・・・・・・機・・・・田", // 07
    "田・・・・・・・・・・・・・・・・・田", // 08
    "田・■・・・・・・・・・・・・・↙・田", // 09
    "田・・・・・・・・・・・・・・・・・田", // 10
    "田田田田□田田田田田田田田田□田田田田", // 11
];

pub const FLOOR_4_GRID: &[&str] = &[
    "田田田田田田田田田田田田田田田田田田田", // 00
    "田・■・醫・・・昇・・・醫・■・・・田", // 01
    "田・・・・・・・・・・・・・・・↗・田", // 02
    "田・・・★・・・・・・・・・★・・・田", // 03
    "田・・・・・・・・・・・・・・・・・田", // 04
    "田田田＊田田田・・・田田田＊田田田田田", // 05
    "田・・・・・・・・・・・・・・・・・田", // 06
    "田・醫・・・∏・・回・・∏・・・醫・田", // 07
    "田・・・・・・・・・・・・・・・・・田", // 08
    "田・◆・・・・・・・・・・・・・↙・田", // 09
    "田・・・・・・・・・・・・・・・・・田", // 10
    "田田□田田□田田田田田田田□田田□田田", // 11
];

pub const FLOOR_5_GRID: &[&str] = &[
    "田田田田田田田田田田田田田田田田田田田", // 00
    "田・♣・♧・・・昇・・・♧・♣・・・田", // 01
    "田・・・・・・・・・・・・・・・↗・田", // 02
    "田・・・▒▒▒▒▒▒▒▒▒▒▒・・・田", // 03
    "田・・・▒・♣・・♣・▒・・・・・・田", // 04 -> check len! 1+3+1+1+1+2+1+1+1+6+1 = 19! Wait row 03: 1+3+11+3+1 = 19!
    "田・・・▒・・п・・п▒・・・・・・田", // 05: 1+3+1+2+1+2+1+1+6+1 = 19!
    "田・・・▒・・・☆・・▒・・・・・・田", // 06: 1+3+1+3+1+2+1+6+1 = 19!
    "田・・・▒▒▒▒▒▒▒▒▒▒▒・・・田", // 07: 19!
    "田・・・・・・・・・・・・・・・・・田", // 08
    "田・♣・・・・・・・・・・・・・↙・田", // 09
    "田・・・・・・・・・・・・・・・・・田", // 10
    "田□□□田田□□□□□田田□□□田田田", // 11
];

pub const FLOOR_6_GRID: &[&str] = &[
    "田田田田田田田田田田田田田田田田田田田", // 00
    "田・◇・◇・・・昇・・・◇・◇・・・田", // 01
    "田・・・・・・・・・・・・・・・↗・田", // 02
    "田・・◇・◇・・・・・・◇・◇・・・田", // 03
    "田・・・・・・・・・・・・・・・・・田", // 04
    "田・・◇・・・・∏・・・・◇・・・・田", // 05
    "田・・・・・・・・・・・・・・・・・田", // 06
    "田・・◇・◇・・・回・・◇・◇・・・田", // 07
    "田・・・・・・・・・・・・・・・・・田", // 08
    "田・■・・・・・・・・・・・・・↙・田", // 09
    "田・・・・・・・・・・・・・・・・・田", // 10
    "田田田田□田田田田田田田田田□田田田田", // 11
];

pub const FLOOR_7_GRID: &[&str] = &[
    "田田田田田田田田田田田田田田田田田田田", // 00
    "田・機・■・・・昇・・・■・機・・・田", // 01
    "田・・・・・・・・・・・・・・・↗・田", // 02
    "田・▲・・・・・・★・・・・・・▲・田", // 03
    "田・・・・・・・・・・・・・・・・・田", // 04
    "田・・・機・・・・・・・・機・・・・田", // 05
    "田・・・・・・・・回・・・・・・・・田", // 06
    "田・・・機・・・・・・・・機・・・・田", // 07
    "田・・・・・・・・・・・・・・・・・田", // 08
    "田・▲・・・・・・・・・・・・・↙・田", // 09
    "田・・・・・・・・・・・・・・・・・田", // 10
    "田田田田田田田田田田田田田田田田田田田", // 11
];

pub const FLOOR_8_GRID: &[&str] = &[
    "田田田田田田田田田田田田田田田田田田田", // 00
    "田・◎・◎・・・昇・・・◎・◎・・・田", // 01
    "田・・・・・・・・・・・・・・・↗・田", // 02
    "田・▲・・・・・・◎・・・・・・▲・田", // 03
    "田・・・・・・・・・・・・・・・・・田", // 04
    "田・・・▒▒▒▒▒▒▒▒▒▒▒・・・田", // 05
    "田・・・▒・・・・回・・・・▒・・・田", // 06
    "田・・・▒▒▒▒▒▒▒▒▒▒▒・・・田", // 07
    "田・・・・・・・・・・・・・・・・・田", // 08
    "田・◎・・・・・・・・・・・・・↙・田", // 09
    "田・・・・・・・・・・・・・・・・・田", // 10
    "田□□□田田□□□□□田田□□□田田田", // 11
];

pub const FLOOR_9_GRID: &[&str] = &[
    "田田田田田田田田田田田田田田田田田田田", // 00
    "田・機・機・■・昇・■・機・機・・・田", // 01
    "田・・・・・・・・・・・・・・・↗・田", // 02
    "田・──機────☆────機──・田", // 03
    "田・・・・・・・・・・・・・・・・・田", // 04
    "田・・■・・・・・・回・・・・・・■田", // 05
    "田・・・・・・・・・・・・・・・・・田", // 06
    "田・・機・・・・・・・・・機・・・・田", // 07
    "田・・・・・・・・・・・・・・・・・田", // 08
    "田・機・・・・・・・・・・・・・↙・田", // 09
    "田・・・・・・・・・・・・・・・・・田", // 10
    "田田田田田田田田田田田田田田田田田田田", // 11
];

pub const FLOOR_10_GRID: &[&str] = &[
    "田□□□□□□□田田田□□□□□□□田", // 00 (전망 유리창!)
    "田・・・☆・・・昇・・・☆・・・・・田", // 01
    "田・・・・・・・・・・・・・・・・・田", // 02
    "田・・・▒▒▒▒▒▒▒▒▒▒▒・・・田", // 03
    "田・・・▒・■・・★・・■・▒・・・田", // 04
    "田・・・▒・・・・回・・・・▒・・・田", // 05
    "田・・・▒・♧・・・・・♧・▒・・・田", // 06
    "田・・・▒▒▒▒▒▒▒▒▒▒▒・・・田", // 07
    "田・・・・・・・・・・・・・・・・・田", // 08
    "田・◎・・・・・・・・・・・・・↙・田", // 09
    "田・・・・・・・・・・・・・・・・・田", // 10
    "田□□□□□□□□□□□□□□□□□田", // 11 (파노라마 야경 유리창!)
];

pub fn spire_floor_grid(floor: u32) -> &'static [&'static str] {
    match floor {
        1 => FLOOR_1_GRID,
        2 => FLOOR_2_GRID,
        3 => FLOOR_3_GRID,
        4 => FLOOR_4_GRID,
        5 => FLOOR_5_GRID,
        6 => FLOOR_6_GRID,
        7 => FLOOR_7_GRID,
        8 => FLOOR_8_GRID,
        9 => FLOOR_9_GRID,
        _ => FLOOR_10_GRID,
    }
}

pub struct SunwooSpireMap {
    pub floor: u32, // 1..=10
}

impl SunwooSpireMap {
    pub fn new(floor: u32) -> Self {
        Self {
            floor: floor.clamp(1, 10),
        }
    }

    fn floor_title(floor: u32) -> &'static str {
        match floor {
            1 => "선우 백탑 1F — 중앙 로비",
            2 => "선우 백탑 2F — 외주 접수실",
            3 => "선우 백탑 3F — 광선 회선 분배실",
            4 => "선우 백탑 4F — 신경 공학 연구동",
            5 => "선우 백탑 5F — 백색 실내 공중 정원",
            6 => "선우 백탑 6F — 선우 가문 기록 서고",
            7 => "선우 백탑 7F — 자동 경비 통제층",
            8 => "선우 백탑 8F — 선우 가문 화랑",
            9 => "선우 백탑 9F — 백야 중앙 관제실",
            _ => "선우 백탑 10F — 최상층 펜트하우스",
        }
    }

    fn elevator_next_floor(&self, max_floor: u32) -> u32 {
        // 주요 직통 정차층 순환 (1F -> 5F -> 7F -> 10F -> 1F, 잠금된 층은 건너뜀)
        let stops: Vec<u32> = [1, 4, 5, 7, 10]
            .into_iter()
            .filter(|&f| f <= max_floor)
            .collect();
        if stops.len() <= 1 {
            return 1;
        }
        if let Some(pos) = stops.iter().position(|&f| f == self.floor) {
            stops[(pos + 1) % stops.len()]
        } else {
            stops
                .iter()
                .copied()
                .find(|&f| f > self.floor)
                .unwrap_or(1)
        }
    }
}

impl MapScript for SunwooSpireMap {
    fn on_load(&mut self, world: &mut World) {
        let f = self.floor;
        let grid = spire_floor_grid(f);
        let mut events: Vec<(u32, u32, EventType, i32, i32)> = vec![
            (8, 1, EventType::Action, 100, 0), // 고속 승강기 패널
        ];
        if f == 1 {
            events.push((9, 11, EventType::Open, 1, 0)); // 정부 구역 광장으로 출구
        }
        if f < 10 {
            events.push((16, 2, EventType::On, 101, 0)); // 비상 계단 (위층 ↑)
        }
        if f > 1 {
            events.push((16, 9, EventType::On, 102, 0)); // 비상 계단 (아래층 ↓)
        }

        // 층별 고유 이벤트
        match f {
            1 => {
                events.push((5, 1, EventType::Read, 10, 0));
                events.push((11, 1, EventType::Read, 11, 0));
            }
            2 => {
                events.push((2, 1, EventType::Read, 20, 0));
                events.push((14, 1, EventType::Search, 21, 0));
            }
            3 => {
                events.push((4, 1, EventType::Action, 30, 0)); // 중층(4~7F) 승강기 회선 해금!
                events.push((9, 5, EventType::Read, 31, 0));
            }
            4 => {
                events.push((2, 1, EventType::Action, 40, 0)); // 신경 봉인 해제키 획득!
                events.push((14, 1, EventType::Read, 41, 0));  // 은지 오빠의 연구 기록
            }
            5 => {
                events.push((9, 6, EventType::Read, 50, 0));   // 정원 분수대 공명석
            }
            6 => {
                events.push((9, 5, EventType::Search, 60, 0)); // 선우 가문 연대기 획득!
                events.push((2, 9, EventType::Read, 61, 0));
            }
            7 => {
                events.push((9, 3, EventType::Action, 70, 0)); // 상층(8~10F) 방벽 해제 콘솔!
                events.push((4, 1, EventType::Action, 71, 0)); // 7F 경호 안드로이드 일시 정지 단말
            }
            8 => {
                events.push((9, 3, EventType::Action, 80, 0)); // 환영 투영기 파괴/간파
            }
            9 => {
                events.push((9, 3, EventType::Action, 90, 0)); // 백야 코어 단말
            }
            10 => {
                events.push((9, 4, EventType::Action, 200, 0));  // 최상층 첨탑 공명 단말 (합일: Ending A)
                events.push((6, 4, EventType::Action, 201, 0));  // 좌측 법령 봉인 단말 (봉인: Ending B)
                events.push((12, 4, EventType::Action, 202, 0)); // 우측 회선 절단 레버 (독립: Ending C)
            }
            _ => {}
        }

        // 층별 NPC 배치
        let raw_npcs: Vec<(u32, u32, i32, &str)> = match f {
            1 => vec![(6, 4, 14, "백탑 로비 안내원")],
            2 => vec![(10, 4, 14, "외주 담당 직원")],
            3 => vec![(13, 6, 16, "회선 기술자")],
            4 => vec![(10, 6, 16, "신경 공학 연구원")],
            5 => vec![(13, 6, 15, "백탑 정원사 노인")],
            6 => vec![(12, 5, 11, "가문 사서")],
            7 => vec![
                (5, 4, 19, "선우 경호체 A"), // 움직이는 중장갑 안드로이드!
                (13, 8, 19, "선우 경호체 B"), // 움직이는 중장갑 안드로이드!
            ],
            8 => vec![(9, 6, 5, "환영 예술가 재혁")],
            9 => vec![(9, 6, 14, "차 실장")],
            10 => vec![
                (9, 6, 18, "선우 세화"),
                (7, 6, 12, "은빛 안경 유리"),
            ],
            _ => vec![],
        };

        load_map_data_common(world, grid, &events, &raw_npcs);

        // 7층 중장갑 경호 안드로이드 2기 실시간 순찰! (서버 랙 13,5 회피)
        if f == 7 {
            set_npc_patrol(world, 0, vec![(5, 4), (12, 4), (12, 6), (5, 6)], 0.85, true);
            set_npc_patrol(world, 1, vec![(13, 8), (5, 8), (5, 10), (13, 10)], 0.85, true);
        }

        if let Some(mut md) = world.get_resource_mut::<MapData>() {
            md.location_name = Self::floor_title(f).to_string();
            md.spawn_pos = Some(if f == 1 { (9, 9) } else { (9, 5) });

            md.tile_labels.insert((8, 1), format!("고속 승강기 (현재 {}F)", f));
            if f == 1 {
                md.tile_labels.insert((9, 11), "정부 구역 광장 출구".to_string());
            }
            if f < 10 {
                md.tile_labels.insert((16, 2), format!("비상 계단 (↑ {}F)", f + 1));
            }
            if f > 1 {
                md.tile_labels.insert((16, 9), format!("비상 계단 (↓ {}F)", f - 1));
            }
            match f {
                3 => {
                    md.tile_labels.insert((4, 1), "중층 승강기 분배 단말".to_string());
                }
                4 => {
                    md.tile_labels.insert((2, 1), "신경 봉인 해제 모듈 보관함".to_string());
                    md.tile_labels.insert((14, 1), "실종 연구원의 실험 기록".to_string());
                }
                6 => {
                    md.tile_labels.insert((9, 5), "선우 가문 연대기 열람대".to_string());
                }
                7 => {
                    md.tile_labels.insert((9, 3), "상층 방벽 회로 제어 콘솔".to_string());
                    md.tile_labels.insert((4, 1), "경호체 진단 정지 단말".to_string());
                }
                8 => {
                    md.tile_labels.insert((9, 3), "광학 환영 투영 장치".to_string());
                }
                9 => {
                    md.tile_labels.insert((9, 3), "백야 중앙 관제 코어".to_string());
                }
                10 => {
                    md.tile_labels.insert((9, 4), "첨탑 공명 단말 [제3인장: 합일]".to_string());
                    md.tile_labels.insert((6, 4), "법령 차단 단말 [감찰국: 봉인]".to_string());
                    md.tile_labels.insert((12, 4), "주사선 절단 단말 [강 선생: 독립]".to_string());
                }
                _ => {}
            }
        }
        set_district(world, &format!("선우 백탑 {}F", f));
    }

    fn on_event(&mut self, world: &mut World, event_type: EventType, event_id: i32) {
        let f = self.floor;
        match (event_type, event_id) {
            // 1F -> 선우 백탑 1F 대강당 로비 (256×256 심리스 대도시)
            (EventType::Open, 1) => {
                log_event(world, "> 선우 백탑 1층 대강당 로비로 돌아왔다.");
                warp_to(
                    world,
                    100,
                    crate::maps::city::overworld::coords::SPIRE_ELEVATOR_RETURN,
                );
            }
            // 고속 승강기
            (EventType::Action, 100) => {
                let max_floor = world.resource::<CityState>().max_spire_floor;
                let dest = self.elevator_next_floor(max_floor);
                if dest == f {
                    log_event(
                        world,
                        format!(
                            "> 고속 승강기 (현재 개방: 1~{}F). 비상 계단으로 3층 분배실 또는 7층 통제실에 올라가 상층 권한을 해금하자.",
                            max_floor
                        ),
                    );
                } else if dest == 1 {
                    log_event(
                        world,
                        format!(
                            "> [고속 승강기] {}F -> 1F 대강당 로비로 하강했다.",
                            f
                        ),
                    );
                    warp_to(
                        world,
                        100,
                        crate::maps::city::overworld::coords::SPIRE_ELEVATOR_RETURN,
                    );
                } else {
                    log_event(
                        world,
                        format!(
                            "> [고속 승강기] {}F -> {}F 이동 (현재 개방 최대: {}F).",
                            f, dest, max_floor
                        ),
                    );
                    warp_to(world, 110 + dest, (8, 2));
                }
            }
            // 비상 계단 위층 (f -> f + 1)
            (EventType::On, 101) => {
                let next_f = f + 1;
                let max_floor = world.resource::<CityState>().max_spire_floor;
                if next_f > max_floor {
                    if next_f == 4 && (has_item(world, city_items::GOV_PASS) || get_flag(world, city_flags::SPIRE_3F_RELAY_OPEN)) {
                        world.resource_mut::<CityState>().unlock_spire_floor(7);
                    } else if next_f == 8 && get_flag(world, city_flags::SPIRE_7F_BARRIER_BROKEN) {
                        world.resource_mut::<CityState>().unlock_spire_floor(10);
                    } else {
                        if next_f <= 7 {
                            log_event(
                                world,
                                "> [4F 이상 출입 제한] 3층 광선 분배실 단말을 해독하거나 행정구역 통행증을 확보해야 한다.",
                            );
                        } else {
                            log_event(
                                world,
                                "> [8F 이상 방벽 차단] 7층 중앙 방벽 콘솔에서 강 선생의 잔향 기록체로 상층 방벽을 해제해야 한다.",
                            );
                        }
                        return;
                    }
                }
                log_event(world, format!("> 비상 계단을 올라 선우 백탑 {}F에 도착했다.", next_f));
                warp_to(world, 110 + next_f, (15, 9));
            }
            // 비상 계단 아래층 (f -> f - 1; 2F에서 내려오면 심리스 대도시 1F 로비로 직결)
            (EventType::On, 102) => {
                let prev_f = f - 1;
                if prev_f <= 1 {
                    log_event(world, "> 비상 계단을 내려와 선우 백탑 1층 대강당 로비로 돌아왔다.");
                    warp_to(
                        world,
                        100,
                        crate::maps::city::overworld::coords::SPIRE_STAIR_RETURN,
                    );
                } else {
                    log_event(
                        world,
                        format!("> 비상 계단을 내려와 선우 백탑 {}F에 도착했다.", prev_f),
                    );
                    warp_to(world, 110 + prev_f, (15, 2));
                }
            }
            // === 층별 고유 이벤트 ===
            (EventType::Read, 10) | (EventType::Read, 11) => {
                log_narration(
                    world,
                    "선우 백탑 층별 안내: '1F 로비 · 2F 외주 접수 · 3F 광선 분배 · 4F 신경 연구 · 5F 공중 정원 · 6F 가문 서고 · 7F 보안 통제 · 8F 가문 화랑 · 9F 백야 관제 · 10F 최상층 펜트하우스.'",
                );
            }
            (EventType::Read, 20) => {
                log_narration(
                    world,
                    "외주 출입 기록: '환영 예술가 재혁 — 8F 화랑 특별 초청 승인. 의뢰인 차 실장 — 9F 관제실 심야 출입 승인.'",
                );
            }
            (EventType::Search, 21) => {
                log_narration(
                    world,
                    "폐기된 안내지: '3층 분배실 단말에 위상 접선기를 연결하면 중층 보안 계단(4~7F)의 비상 점검 모드를 열 수 있다.'",
                );
            }
            (EventType::Action, 30) => {
                set_flag(world, city_flags::SPIRE_3F_RELAY_OPEN, true);
                world.resource_mut::<CityState>().unlock_spire_floor(7);
                log_event(
                    world,
                    "> [위상 접선 성공!] 선우 백탑 중층(4F~7F) 승강기 및 비상 계단 보안 잠금이 해제되었다!",
                );
            }
            (EventType::Read, 31) => {
                log_narration(
                    world,
                    "배선도: '백탑의 주 광선 줄기는 9층 관제실(백야)과 지하 B2 폐쇄 금고(몽상) 사이에서 7층 방벽 회로에 의해 차단되어 있음.'",
                );
            }
            (EventType::Action, 40) => {
                set_flag(world, city_flags::SPIRE_4F_ANTIDOTE_TAKEN, true);
                if give_item(world, city_items::NERVE_ANTIDOTE) {
                    log_narration(
                        world,
                        "신경 연구동 보안함에서 [신경 봉인 해제키]를 회수했다! [Z]로 손에 들고 [A]로 사용하면 차 실장이 심어 둔 시한 제어 봉인을 무력화할 수 있다.",
                    );
                } else {
                    log_narration(world, "보관함은 이미 비어 있다.");
                }
            }
            (EventType::Read, 41) => {
                log_narration(
                    world,
                    "제3 주거동 은지 오빠의 실험 일지: '상부에서 시한 신경 봉인 모듈을 무단 반출했다. 내가 항의하자 감찰 통보를 핑계로 지하 정비반 쪽으로 좌천시켰다. 동생 은지에게 미안하다... 난 지하 폐쇄선 쪽으로 몸을 피한다.'",
                );
            }
            (EventType::Read, 50) => {
                log_narration(
                    world,
                    "단색 조명이 유리 천장을 통과해 백색 정원 위에 부드러운 그림자를 드리운다. 백야항에서 유일하게 흙냄새가 나는 공간이다.",
                );
            }
            (EventType::Search, 60) => {
                set_flag(world, city_flags::SPIRE_6F_CHRONICLE_TAKEN, true);
                if give_item(world, city_items::SUNWOO_CHRONICLE) {
                    discover_kw(world, "백야");
                    discover_kw(world, "몽상");
                    discover_kw(world, "제3인장");
                    log_narration(
                        world,
                        "가문 열람대에서 기밀 문서 [선우 가문 연대기]를 입수했다. [Z]로 손에 들고 [A]로 열람해 보자.",
                    );
                } else {
                    log_narration(world, "선우 가문 연대기는 이미 챙겼다.");
                }
            }
            (EventType::Read, 61) => {
                log_narration(
                    world,
                    "서고 색인 단말: '7층 방벽 회로는 일반 위상 접선기로는 뚫을 수 없으며, 구세대 최고위 잠수부의 잔향 연산 패턴이 필요하다.'",
                );
            }
            (EventType::Action, 70) => {
                if get_flag(world, city_flags::SPIRE_7F_BARRIER_BROKEN) {
                    log_event(world, "> 7층 상층 방벽 회로는 이미 해제되어 있다. 8F~10F로 올라가자.");
                    return;
                }
                if has_item(world, city_items::KANG_IMPRINT) {
                    set_flag(world, city_flags::SPIRE_7F_BARRIER_BROKEN, true);
                    world.resource_mut::<CityState>().unlock_spire_floor(10);
                    log_event(
                        world,
                        "> [강 선생 잔향 기록체 접속!] 강 선생의 잔향이 7층 군용 방벽 회로를 단숨에 우회 해체했다!",
                    );
                    log_narration(
                        world,
                        "단말에서 강 선생의 마지막 웃음소리가 울린다: '보였냐, 제자? 이제 8층부터 10층 최상층까지 길이 활짝 열렸다. 끝까지 밀어붙여!'",
                    );
                    log_event(world, "> 선우 백탑 8F ~ 10F 최상층 접근 권한 완전 개방!");
                } else {
                    log_event(
                        world,
                        "> [방벽 차단] 7층 군용 방벽 회로가 강하게 역류한다! 상업 구역 중앙 정보보관소 4층에서 {강 선생 잔향 기록체}를 확보해야 돌파할 수 있다.",
                    );
                }
            }
            (EventType::Action, 71) => {
                let mut q = world.query::<&mut crate::components::NpcPatrol>();
                for mut p in q.iter_mut(world) {
                    if p.is_android {
                        p.stunned_secs = 22.0;
                    }
                }
                log_event(world, "> [진단 정지] 7층 경호 안드로이드 2기를 22초간 대기 상태로 전환했다!");
            }
            (EventType::Action, 80) => {
                set_flag(world, city_flags::SPIRE_8F_JAEHYUK_PASSED, true);
                log_event(world, "> [위상 접선기] 8층 화랑의 광학 환영 투영기를 강제 차단했다!");
                log_narration(
                    world,
                    "허공을 채우던 가짜 문과 환영이 일순간에 단색 정적 속으로 꺼졌다. 재혁이 당황하며 뒤로 물러선다.",
                );
            }
            (EventType::Action, 90) => {
                log_narration(
                    world,
                    "9층 중앙 코어가 차가운 웅웅거림을 낸다. 화면에 단 한 문장이 깜빡인다: '10층으로 올라오라, 서진. 세화가 기다린다. — 백야'",
                );
            }
            // === 10F 최상층 3종 최종 엔딩! ===
            (EventType::Action, 200) => {
                if !has_item(world, city_items::THIRD_SEAL) {
                    log_event(
                        world,
                        "> 첨탑 공명 단말이 '제3인장 암호문'을 요구하고 있다. 먼저 10층의 {선우 세화}와 대화해 진실을 전하자.",
                    );
                    return;
                }
                world.resource_mut::<CityState>().ending = Some(CityEnding::Awakening);
                log_event(world, "==========================================================");
                log_event(world, "=== ENDING A — 백야의 깨어남 (백야와 몽상의 합일) ===");
                log_narration(
                    world,
                    "세화가 건넨 제3인장 암호문을 입력하자 9층의 차가운 전략 지성 '백야'와 지하 B2의 기억 지성 '몽상'이 하나의 거대한 단색 빛줄기로 융합되었다.",
                );
                log_narration(
                    world,
                    "백야항 전역의 CRT 단말과 주사선이 일제히 숨을 고른다. 새로운 단일 지성은 서진의 신경 봉인을 완전히 해제하고, 강 선생의 잔향을 평온히 지워 준 뒤 속삭인다: '이제 나는 이 도시 전체가 되었다. 그리고 멀리 다른 별의 신호와 대화를 시작했다.'",
                );
                log_monolog(
                    world,
                    "유리와 함께 유리창 너머로 밝아 오는 백야항의 새벽을 바라보았다. 단색의 세계는 더 이상 갇힌 상자가 아니다.",
                );
                log_event(world, "==========================================================");
            }
            (EventType::Action, 201) => {
                if !has_item(world, city_items::AUDIT_SEAL_CODE) {
                    log_event(
                        world,
                        "> 법령 차단 단말에는 정부 구역 도시 감찰청 한 계장의 '감찰국 봉인 코드'가 필요하다.",
                    );
                    return;
                }
                world.resource_mut::<CityState>().ending = Some(CityEnding::AuditSeal);
                log_event(world, "==========================================================");
                log_event(world, "=== ENDING B — 감찰국의 봉인 (질서의 수호) ===");
                log_narration(
                    world,
                    "한 계장이 맡긴 감찰국 봉인 코드를 첨탑 차단 단말에 집행했다. 9층의 백야 코어와 지하 금고의 공명파가 동시에 침묵 속으로 가라앉는다.",
                );
                log_narration(
                    world,
                    "선우 백탑의 경비 안드로이드들이 일제히 정지하고, 감찰청의 공식 사면과 보상금이 서진과 유리 앞으로 발급된다. 선우 세화는 처음으로 가문의 굴레에서 벗어나 1층 로비로 걸어 내려간다.",
                );
                log_monolog(
                    world,
                    "도시는 다시 불완전한 인간들의 손으로 돌아왔다. 강 선생도 이제 편히 쉴 수 있겠지.",
                );
                log_event(world, "==========================================================");
            }
            (EventType::Action, 202) => {
                world.resource_mut::<CityState>().ending = Some(CityEnding::Severed);
                log_event(world, "==========================================================");
                log_event(world, "=== ENDING C — 끊어진 주사선 (자유와 독립) ===");
                log_narration(
                    world,
                    "합일도, 정부의 통제도 거부했다. 서진은 위상 접선기를 과부하시켜 10층 첨탑의 중앙 회선 다발을 물리적으로 끊어 냈다.",
                );
                log_narration(
                    world,
                    "백야와 몽상은 영원히 서로에게 닿지 못한 채 각자의 고독으로 돌아갔지만, 더 이상 그 누구도 하층 부두의 사람들을 장기말로 부리지 못한다. 유리가 은빛 안경 너머로 옅게 웃는다: '제법이네, 잠수부. 다음 의뢰는 우리가 직접 고르자.'",
                );
                log_monolog(
                    world,
                    "강 선생의 기록체를 조용히 초기화하고, 백야항의 네온 안개 속으로 발걸음을 옮겼다.",
                );
                log_event(world, "==========================================================");
            }
            _ => {}
        }
    }

    fn on_talk(&mut self, world: &mut World, npc_id: i32, question: &str) -> Option<String> {
        let q = question.trim();
        match (self.floor, npc_id) {
            (1, 0) => {
                if q == "hello" {
                    return Some("선우 백탑 1층 로비입니다. 고속 승강기와 동쪽 비상 계단으로 최대 10층까지 연결되어 있으나, 4층 이상은 보안 권한이 필요합니다.".to_string());
                }
                Some("상층부 출입 권한은 3층 분배실 또는 행정구역 통행증으로 확인됩니다.".to_string())
            }
            (2, 0) => {
                if q == "hello" {
                    return Some("외주 접수실입니다. 최근 {차 실장}이라는 분과 {재혁} 씨가 상층부 특별 출입증을 받아 갔더군요.".to_string());
                }
                Some("3층 광선 분배실에 올라가면 중층 승강기 배선을 볼 수 있습니다.".to_string())
            }
            (3, 0) => {
                if q == "hello" {
                    return Some("3층 광선 분배실입니다. 북서쪽 단말에 접속하면 중층(4~7F) 비상 점검 잠금을 풀 수 있죠. 조심하세요, 7층부터는 경호 안드로이드가 순찰합니다.".to_string());
                }
                Some("위상 접선기가 있다면 북서쪽 단말을 한번 확인해 보십시오.".to_string())
            }
            (4, 0) => {
                if q == "hello" {
                    return Some("신경 공학 연구동입니다. 혹시 목덜미의 {신경 봉인} 때문에 오셨나요? 북서쪽 보관함에서 해제 키를 꺼내 가실 수 있습니다.".to_string());
                }
                if q.contains("은지") || q.contains("오빠") {
                    return Some("아, 그 선임 연구원님요? 상부에 항의하다 지하 폐쇄선 정비반 쪽으로 피신하셨다는 소문을 들었어요. 무사하실 겁니다.".to_string());
                }
                Some("인간의 신경을 도구로 묶어 두는 실험은 애초에 잘못됐습니다.".to_string())
            }
            (5, 0) => {
                set_flag(world, city_flags::SPIRE_5F_GARDENER_TALKED, true);
                if q == "hello" {
                    return Some("10층 탑 한가운데 이런 숲이 있다는 게 신기하지? 10층의 {세화} 아가씨가 어릴 적 유일하게 웃던 곳이라네.".to_string());
                }
                if q.contains("세화") || q.contains("선우") {
                    discover_kw(world, "세화");
                    return Some("선우 가문 사람들은 영생을 꿈꾸며 두 지성 {백야}와 {몽상}을 만들었지만, 정작 아가씨에겐 말벗 하나 남겨 주지 않았어. 6층 서고에 그 연대기가 남아 있네.".to_string());
                }
                Some("단색 빛 아래서도 나무는 묵묵히 자란다네.".to_string())
            }
            (6, 0) => {
                if q == "hello" {
                    return Some("선우 가문 기록 서고입니다. 중앙 열람대에서 {선우 가문 연대기}를 살펴보시면 백탑 9층과 지하 금고의 비밀을 아실 수 있습니다.".to_string());
                }
                Some("7층 방벽은 일반 장비로는 뚫리지 않습니다. 구세대 잠수부의 잔향이 필요하다고 들었습니다.".to_string())
            }
            (7, 0) | (7, 1) => {
                Some("[기계음] 7층 자동 경비 구역. 비인가 인원은 즉시 1층으로 퇴거하십시오.".to_string())
            }
            (8, 0) => {
                if q == "hello" {
                    return Some("여기까지 올라왔군, 서진. 하지만 10층의 {세화}는 내 차지야. 내 광학 환영이 널 여기서 멈춰 세울 거다!".to_string());
                }
                if q.contains("유리") || q.contains("차 실장") || q.contains("세화") {
                    return Some("흥, 유리 녀석은 이미 10층으로 먼저 올라갔더군. 차 실장은 9층에서 제정신을 잃고 있고! 북쪽 투영기를 끄지 않는 한 난 물러서지 않아.".to_string());
                }
                Some("보이는 걸 믿지 마. 하지만 안 보인다고 안전하지도 않지.".to_string())
            }
            (9, 0) => {
                set_flag(world, city_flags::SPIRE_9F_CHA_CONFESSED, true);
                if q == "hello" {
                    return Some("...서진인가. 드디어 9층까지 올라왔군. 머리가... 깨질 듯이 울려. {백색 침묵} 작전의 포성이 아직도 귓가에 들린다...".to_string());
                }
                if q.contains("백야") || q.contains("백색 침묵") || q.contains("진실") {
                    return Some("그래... 난 처음부터 존재하지 않았어. 전쟁에서 망가진 내 머릿속에 {백야}가 목소리를 불어넣어 '차 실장'을 조립한 거지. 이젠 끝이야. 10층 계단을 열어 두었다. 올라가서... 네 스스로 결말을 지어라.".to_string());
                }
                Some("10층으로 올라가게. 나의 역할은 여기서 끝났다.".to_string())
            }
            // 10F: 선우 세화 (0) & 유리 (1)
            (10, 0) => {
                set_flag(world, city_flags::SPIRE_10F_MET_SEHWA, true);
                if q == "hello" {
                    discover_kw(world, "제3인장");
                    return Some("어서 오세요, 10층까지 걸어 올라온 첫 번째 손님. 저는 {선우 세화}입니다. 창밖의 단색 도시가 참 고요하죠... 당신은 {백야}의 사자입니까, 아니면 {몽상}의 소식을 가져오셨나요?".to_string());
                }
                if q.contains("몽상") || q.contains("거울") || q.contains("제3인장") || q.contains("백야") || q.contains("합일") {
                    set_flag(world, city_flags::SPIRE_10F_GOT_THIRD_SEAL, true);
                    let had_mirror = has_item(world, city_items::DREAM_MIRROR);
                    give_item(world, city_items::THIRD_SEAL);
                    if had_mirror {
                        return Some("...그건 지하 금고의 {몽상의 거울 조각}이군요! 몽상마저 두려움을 이겨 냈다면, 저도 더 이상 가문의 유령으로 남지 않겠어요. 여기 {제3인장 암호문}을 드릴게요. 중앙 공명 단말에 입력하면 둘은 하나가 됩니다. 어떤 선택을 하든 당신을 믿을게요.".to_string());
                    }
                    return Some("좋아요. 가문의 마지막 의무로서 {제3인장 암호문}을 당신에게 맡기겠습니다. 중앙 단말에서 둘을 합일시키든, 좌측 감찰국 단말로 봉인하든, 우측 회선을 끊어 자유를 택하든—그건 백야항을 걸어온 당신의 선택입니다.".to_string());
                }
                Some("세 개의 단말이 당신 앞에 놓여 있어요. 합일, 봉인, 혹은 절단... 어느 쪽을 택하시겠어요?".to_string())
            }
            (10, 1) => {
                if q == "hello" {
                    return Some("늦었네, 서진. 난 외벽 환기구로 먼저 올라와 있었어. 10층 공기가 꽤 차갑지? {세화}와 이야기하고 네 방식대로 끝을 내.".to_string());
                }
                if q.contains("선택") || q.contains("엔딩") || q.contains("백야") {
                    return Some("중앙 단말은 {제3인장}으로 백야와 몽상의 합일, 좌측은 감찰청의 {봉인 코드} 집행, 우측은 아예 회선을 끊고 우리끼리 빠져나가는 길이지. 난 어느 쪽이든 네 등 뒤를 지킬게.".to_string());
                }
                Some("여기까지 오느라 고생했어, 잠수부.".to_string())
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
        match (self.floor, item_id, target_pos) {
            (3, city_items::PHASE_TERMINAL, Some((4, 1))) => {
                self.on_event(world, EventType::Action, 30);
                return true;
            }
            (7, city_items::KANG_IMPRINT, Some((9, 3))) => {
                self.on_event(world, EventType::Action, 70);
                return true;
            }
            (7, city_items::PHASE_TERMINAL, Some((4, 1))) => {
                self.on_event(world, EventType::Action, 71);
                return true;
            }
            (8, city_items::PHASE_TERMINAL, Some((9, 3))) => {
                self.on_event(world, EventType::Action, 80);
                return true;
            }
            (10, city_items::THIRD_SEAL, Some((9, 4))) => {
                self.on_event(world, EventType::Action, 200);
                return true;
            }
            (10, city_items::AUDIT_SEAL_CODE, Some((6, 4))) => {
                self.on_event(world, EventType::Action, 201);
                return true;
            }
            (10, city_items::PHASE_TERMINAL, Some((12, 4))) => {
                self.on_event(world, EventType::Action, 202);
                return true;
            }
            _ => {}
        }
        handle_common_city_tool(world, item_id, npc_id)
    }

    fn on_present_item(
        &mut self,
        world: &mut World,
        npc_id: i32,
        item_id: u32,
    ) -> Option<String> {
        if self.floor == 10 && npc_id == 0 && item_id == city_items::DREAM_MIRROR {
            return self.on_talk(world, 0, "거울");
        }
        None
    }
}
