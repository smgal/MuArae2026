//! SF 추리 데모 공용 플래그, 아이템/로그 헬퍼, 도구 기본 반응(기압계 레이더·거울·청진봉)

use crate::components::{Inventory, Item, Player, TilePosition};
use crate::resources::{EventFlags, ItemRegistry, MysteryState};
use crate::ui::console::{ActionLog, ConsoleLog};
use crate::ui::context_dock::ContextDockState;
use bevy::prelude::*;

/// 데모 전역 이벤트 플래그 ID
/// 프롤로그: 10번대 / 맵 1: 100번대 / 맵 2: 200번대 / 맵 3: 300번대 / 맵 4(숙소동): 400번대
#[allow(dead_code)]
pub mod demo_flags {
    // Prologue (03:25 ~ 03:37)
    pub const PROLOGUE_MET_VERRN: i32 = 10;
    pub const PROLOGUE_MET_ELLEN: i32 = 11;
    pub const PROLOGUE_MET_OTHERS: i32 = 12; // 마라, 도란, 또는 숙소동 방문
    pub const PROLOGUE_VERRN_BAROMETER: i32 = 13;
    pub const INCIDENT_TRIGGERED: i32 = 15;

    // Map 1: 4구역 중앙 회랑 · 해부실
    pub const LAB_DOOR_OPENED: i32 = 101;
    pub const VERRN_EXAMINED_BARE: i32 = 102;
    pub const VERRN_BAROMETER_DONE: i32 = 103;
    pub const VERRN_JOURNAL_TAKEN: i32 = 104;
    pub const LAB_VENT_EXAMINED: i32 = 105;
    pub const LAB_MIRROR_USED: i32 = 106;
    pub const WALL_CLOCK_CHECKED: i32 = 107;
    pub const ELLEN_TALKED: i32 = 110;
    pub const ELLEN_GAVE_KEYCARD: i32 = 111;
    pub const ELLEN_DEEP_CONFESSED: i32 = 114;
    pub const ARCHIVE_CABINET_OPENED: i32 = 112;
    pub const BLUEPRINT_VIEWED: i32 = 113;

    // Map 2: 충전소 · 기압 분배실
    pub const MAP2_VISITED: i32 = 200;
    pub const LEDGER_TAKEN: i32 = 201;
    pub const CANISTER_RACK_CHECKED: i32 = 202;
    pub const TUNING_ROD_TAKEN: i32 = 203;
    pub const MARA_CONFRONTED: i32 = 204;
    pub const MARA_DEEP_CONFESSED: i32 = 211;
    pub const VALVE_A_TESTED: i32 = 205;
    pub const VALVE_B_CLOSED: i32 = 206;
    pub const VALVE_C_TESTED: i32 = 207;
    pub const DORAN_ZERO_DP_MEASURED: i32 = 208;
    pub const WATCH_VENT_EAVESDROPPED: i32 = 209;
    pub const HATCH_UNLOCKED: i32 = 210;

    // Map 3: 지하 저압 코어 · 공명실
    pub const MAP3_VISITED: i32 = 300;
    pub const RESONATOR_DECODED: i32 = 301;
    pub const SELF_MIRROR_DONE: i32 = 302;
    pub const SOL_GAVE_CORE: i32 = 303;
    pub const DORAN_FINAL_TALKED: i32 = 304;

    // Map 4: 거주 숙소동 (개인실 4곳)
    pub const MAP4_VISITED: i32 = 400;
    pub const VERRN_ROOM_UNLOCKED: i32 = 401;
    pub const VERRN_LETTER_TAKEN: i32 = 402;
    pub const VERRN_BUFFER_MIRROR_SEEN: i32 = 403;
    pub const ELLEN_DIARY_TAKEN: i32 = 404;
    pub const ELLEN_VENT_CHECKED: i32 = 405;
    pub const MARA_FLANGE_TAKEN: i32 = 406;
    pub const MARA_LOCKER_00_FOUND: i32 = 407;
    pub const DORAN_ROOM_CHECKED: i32 = 408;
}

pub fn log_event(world: &mut World, msg: impl Into<String>) {
    if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
        console.add_event_message(msg.into());
    }
}

pub fn log_narration(world: &mut World, msg: impl Into<String>) {
    if let Some(mut console) = world.get_resource_mut::<ConsoleLog>() {
        console.add_message(msg.into());
    }
}

pub fn log_monolog(world: &mut World, msg: impl Into<String>) {
    if let Some(mut action) = world.get_resource_mut::<ActionLog>() {
        action.add_monolog_message(msg.into());
    }
}

pub fn get_flag(world: &World, flag: i32) -> bool {
    world
        .get_resource::<EventFlags>()
        .is_some_and(|f| f.get_flag(flag))
}

pub fn set_flag(world: &mut World, flag: i32, value: bool) {
    if let Some(mut f) = world.get_resource_mut::<EventFlags>() {
        f.set_flag(flag, value);
    }
}

pub fn has_item(world: &mut World, item_id: u32) -> bool {
    world
        .query_filtered::<&Inventory, With<Player>>()
        .iter(world)
        .next()
        .is_some_and(|inv| inv.has_item(item_id))
}

/// 플레이어에게 아이템을 중복 없이 지급하고 로그에 안내
pub fn give_item(world: &mut World, item_id: u32) -> bool {
    if has_item(world, item_id) {
        return false;
    }
    let name = world.resource::<ItemRegistry>().get_name(item_id);
    let mut q = world.query_filtered::<&mut Inventory, With<Player>>();
    if let Some(mut inv) = q.iter_mut(world).next() {
        inv.add_item(Item::new(item_id, 0, 0));
    }
    if let Some(mut dock) = world.get_resource_mut::<ContextDockState>() {
        dock.dirty = true;
    }
    log_event(
        world,
        format!("> [획득] {{{}}} — [Z]로 손에 들 수 있다.", name),
    );
    true
}

pub fn player_tile_pos(world: &mut World) -> Option<(u32, u32)> {
    world
        .query_filtered::<&TilePosition, With<Player>>()
        .iter(world)
        .next()
        .map(|p| (p.x, p.y))
}

/// [청동 기압계] 빈 공간 사용: 현재 대기압/차압 계측 + 가장 가까운 기압 이상 방향 레이더
pub fn barometer_open_air_radar(world: &mut World, anomaly_pos: (u32, u32), anomaly_hint: &str) {
    let (ambient, dp, clock, factor) = {
        let mut ms = world.resource_mut::<MysteryState>();
        ms.advance_action(0.5, 0.5, 1.5);
        (
            ms.ambient_pressure,
            ms.effective_dp_bar(),
            ms.formatted_clock(),
            ms.time_dilation_factor(),
        )
    };

    let dir_text = if let Some((px, py)) = player_tile_pos(world) {
        let dx = anomaly_pos.0 as i32 - px as i32;
        let dy = anomaly_pos.1 as i32 - py as i32;
        let dist = ((dx * dx + dy * dy) as f32).sqrt().round() as i32;
        let ns = if dy < -1 {
            "북"
        } else if dy > 1 {
            "남"
        } else {
            ""
        };
        let ew = if dx < -1 {
            "서"
        } else if dx > 1 {
            "동"
        } else {
            ""
        };
        if dist <= 2 {
            "바로 코앞에서 강한 기압 이상이 감지된다!".to_string()
        } else {
            format!("{}{}쪽 약 {}타일 부근 — {}", ns, ew, dist, anomaly_hint)
        }
    } else {
        anomaly_hint.to_string()
    };

    log_event(
        world,
        format!(
            "> [청동 기압계] 주변 대기 {:.0} bar · 내 폐 잔압 {:.0} bar (시각 {})",
            ambient, dp, clock
        ),
    );
    log_narration(
        world,
        format!("기압 바늘이 미세하게 흔들린다: {}", dir_text),
    );
    if factor >= 2.0 {
        log_monolog(
            world,
            format!(
                "이상하다... 대기압이 오르면서 외부 시계가 체감보다 {:.0}배 빠르게 흐르고 있다.",
                factor
            ),
        );
    }
}

/// [프리즘 거울] 빈 공간 사용: 자기 자신을 비추어 복선 / 반전 확인
pub fn prism_mirror_self_inspect(world: &mut World) {
    let mirror_done = world.resource::<MysteryState>().truths.mirror_04k;
    world
        .resource_mut::<MysteryState>()
        .advance_action(0.5, 0.4, 1.0);
    if mirror_done {
        log_event(
            world,
            "> [프리즘 거울] 거울 속에 비친 나의 목덜미 각인: '04-K'.",
        );
        log_monolog(
            world,
            "베른이 03:39에 복제한 금박의 메아리. 하지만 지금 이 순간 생각하고 선택하는 것은 분명 나다.",
        );
    } else {
        log_event(
            world,
            "> [프리즘 거울] 작은 거울에 자신의 얼굴과 목덜미를 비춰 보았다.",
        );
        log_monolog(
            world,
            "단색 광택 아래 목덜미 금속 판에 희미한 각인 자국이 보인다... '04-'... 어두워서 끝 글자가 안 읽힌다. 밝은 {해부용 반사경} 앞이라면 선명히 볼 수 있겠다.",
        );
    }
}

/// 프롤로그 순찰 조건(베른 면담 + 엘렌 또는 타 구역 순찰 완료)을 만족했는지 확인
pub fn is_prologue_ready_for_incident(world: &World) -> bool {
    if !world.resource::<MysteryState>().is_prologue() {
        return false;
    }
    let met_verrn = get_flag(world, demo_flags::PROLOGUE_MET_VERRN);
    let met_ellen = get_flag(world, demo_flags::PROLOGUE_MET_ELLEN);
    let met_others = get_flag(world, demo_flags::PROLOGUE_MET_OTHERS);
    met_verrn && (met_ellen || met_others)
}

/// 프롤로그(03:25) -> 본편 수사(03:40) 극적 사건 전환 실행!
/// 중앙 회랑으로 리로드하여 살아 있던 베른을 정지 동체(†)로 교체하고 경보 로그를 출력한다.
pub fn trigger_0340_incident(world: &mut World) {
    if !world.resource::<MysteryState>().is_prologue() {
        return;
    }
    set_flag(world, demo_flags::INCIDENT_TRIGGERED, true);
    set_flag(world, demo_flags::LAB_DOOR_OPENED, false);
    world
        .resource_mut::<MysteryState>()
        .transition_to_investigation();

    // 수사 시작용 핵심 키워드 자동 추가
    if let Some(mut dlg) = world.get_resource_mut::<crate::resources::DialogueState>() {
        dlg.discover_keyword("사건");
        dlg.discover_keyword("도란");
    }

    log_event(
        world,
        "==========================================================",
    );
    log_event(
        world,
        "> [03:38 경보] ── 경고: 제4 기압구역 출구 에어락 수동 봉쇄 ──",
    );
    log_narration(
        world,
        "갑작스런 저주파 진동과 함께 복도의 단색 CRT 조명이 한 차례 크게 깜빡인다! 세슘 벽시계의 바늘이 순식간에 03:40으로 뛰어오른다—방금 몇 분이 통째로 사라진 것 같은 현기증.",
    );
    log_narration(
        world,
        "남서쪽 휴게실에서 서기관 엘렌의 다급한 비명이 울려 퍼진다: \"카일 감찰관님!! {베른} 박사님이... 해부실 문이 잠긴 채 안에서 전혀 움직이지 않아요!!\"",
    );
    log_monolog(
        world,
        "방금 전까지 살아 숨 쉬며 이야기를 나누던 베른 박사가...? 지금 즉시 북서쪽 해부실로 가서 무슨 일이 벌어졌는지 확인하자!",
    );
    log_event(
        world,
        "==========================================================",
    );

    // Map 1 중앙 회랑(11, 7)으로 전환(리로드)하여 살아 있던 베른 NPC를 정지 동체(†)로 교체
    world
        .resource_mut::<crate::resources::MapTransition>()
        .schedule(1, Some((11, 7)));
}

/// [진동 청진봉] 기본 청취 반응
pub fn tuning_rod_ambient_listen(world: &mut World) {
    let (ambient, factor) = {
        let mut ms = world.resource_mut::<MysteryState>();
        ms.advance_action(0.5, 0.4, 1.0);
        (ms.ambient_pressure, ms.time_dilation_factor())
    };
    log_event(
        world,
        format!(
            "> [진동 청진봉] 바닥 배관에 귀를 기울였다 (주변 {:.0} bar).",
            ambient
        ),
    );
    if factor >= 2.0 {
        log_narration(
            world,
            "지하 깊은 곳에서 거대한 아르곤 저장조가 웅웅거린다... 기계 진동 주기가 내 호흡보다 훨씬 빠르게 울린다.",
        );
    } else {
        log_narration(
            world,
            "발밑 배관을 따라 압축 아르곤이 서서히 스며드는 쉬익 소리가 들린다. 벽이나 잠긴 문에 대고 사용하면 너머의 소리를 들을 수 있다.",
        );
    }
}
