//! 본편 도시 캠페인(백야항) 공용 플래그, 헬퍼, 전자교란기(EMP) 현장 상호작용

use crate::components::{Inventory, Item, Npc, NpcId, NpcPatrol, Player, TilePosition};
use crate::resources::item_registry::city_items;
use crate::resources::{CityState, DialogueState, EventFlags, ItemRegistry, MapData, MapTransition};
use crate::ui::console::{ActionLog, ConsoleLog};
use crate::ui::context_dock::ContextDockState;
use bevy::prelude::*;

/// 본편 도시 전역 이벤트 플래그 ID (1000번대 — 데모 10..499와 완전 분리)
#[allow(dead_code)]
pub mod city_flags {
    // 빈민 거주 구역 (1000..1009)
    pub const MET_PARK_BARKEEP: i32 = 1000;
    pub const MET_YURI_SLUM: i32 = 1001;
    pub const MET_DOHOON: i32 = 1002;
    pub const DOHOON_RESOLVED: i32 = 1003;
    pub const FOUND_YEONHWA_CLUES: i32 = 1004;
    pub const MET_DR_HA: i32 = 1005;
    pub const NERVE_SEAL_KNOWN: i32 = 1006;

    // 상업 구역 (1010..1029)
    pub const MET_CHA_DIRECTOR: i32 = 1010;
    pub const MET_OLD_CHOI: i32 = 1011;
    pub const GOT_EMP_DISRUPTOR: i32 = 1012;
    pub const MET_JAEHYUK_LOUNGE: i32 = 1013;
    pub const MET_MINSU_BROKER: i32 = 1014;
    pub const GOT_KANG_IMPRINT: i32 = 1020;

    // 일반 거주 구역 & 지하 구역 (1025..1039)
    pub const MET_EUNJI: i32 = 1025;
    pub const MET_CARETAKER_JUNG: i32 = 1026;
    pub const ROOF_SIGNAL_DECODED: i32 = 1027;
    pub const MET_CHIEF_OH: i32 = 1030;
    pub const VAULT_B2_OPENED: i32 = 1031;
    pub const MET_MONGSANG_VOICE: i32 = 1032;

    // 정부 구역 & 감찰청 (1040..1049)
    pub const GOV_GATE_OPENED: i32 = 1040;
    pub const MET_INSPECTOR_HAN: i32 = 1041;
    pub const CHA_PAST_REVEALED: i32 = 1042;
    pub const GOT_AUDIT_SEAL: i32 = 1043;

    // 선우 백탑 1F..10F (1050..1070)
    pub const SPIRE_3F_RELAY_OPEN: i32 = 1053;
    pub const SPIRE_4F_ANTIDOTE_TAKEN: i32 = 1054;
    pub const SPIRE_5F_GARDENER_TALKED: i32 = 1055;
    pub const SPIRE_6F_CHRONICLE_TAKEN: i32 = 1056;
    pub const SPIRE_7F_BARRIER_BROKEN: i32 = 1060;
    pub const SPIRE_8F_JAEHYUK_PASSED: i32 = 1062;
    pub const SPIRE_9F_CHA_CONFESSED: i32 = 1064;
    pub const SPIRE_10F_MET_SEHWA: i32 = 1066;
    pub const SPIRE_10F_GOT_THIRD_SEAL: i32 = 1068;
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

pub fn discover_kw(world: &mut World, kw: &str) {
    if let Some(mut dlg) = world.get_resource_mut::<DialogueState>() {
        dlg.discover_keyword(kw);
    }
}

pub fn has_item(world: &mut World, item_id: u32) -> bool {
    world
        .query_filtered::<&Inventory, With<Player>>()
        .iter(world)
        .next()
        .is_some_and(|inv| inv.has_item(item_id))
}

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

pub fn add_credits(world: &mut World, delta: i32) {
    if let Some(mut city) = world.get_resource_mut::<CityState>() {
        if delta >= 0 {
            city.credits = city.credits.saturating_add(delta as u32);
        } else {
            city.credits = city.credits.saturating_sub(delta.unsigned_abs());
        }
    }
}

pub fn set_district(world: &mut World, name: &str) {
    if let Some(mut city) = world.get_resource_mut::<CityState>() {
        city.current_district = name.to_string();
    }
}

pub fn warp_to(world: &mut World, target_map_id: u32, pos: (u32, u32)) {
    if let Some(mut tr) = world.get_resource_mut::<MapTransition>() {
        tr.schedule(target_map_id, Some(pos));
    }
}

/// 맵 로드 후 특정 NPC 인덱스에 순찰 웨이포인트 부여
pub fn set_npc_patrol(
    world: &mut World,
    npc_idx: usize,
    waypoints: Vec<(u32, u32)>,
    interval: f32,
    is_android: bool,
) {
    if let Some(mut md) = world.get_resource_mut::<MapData>() {
        if let Some(npc) = md.npcs.get_mut(npc_idx) {
            npc.patrol_waypoints = waypoints;
            npc.patrol_interval = interval;
            npc.is_android = is_android;
        }
    }
}

/// 현장 장비 [전자교란기] 사용 공통 처리 — 순찰 안드로이드(또는 인접 안드로이드) 일시 정지!
pub fn try_use_emp_on_android(
    world: &mut World,
    item_id: u32,
    npc_id: Option<u32>,
) -> bool {
    if item_id != city_items::EMP_DISRUPTOR {
        return false;
    }

    let player_tile = world
        .query_filtered::<&TilePosition, With<Player>>()
        .iter(world)
        .next()
        .map(|p| (p.x, p.y));

    let mut stunned_name: Option<(String, (u32, u32))> = None;
    let mut q = world.query::<(&Npc, &NpcId, &TilePosition, &mut NpcPatrol)>();
    for (npc, nid, tp, mut patrol) in q.iter_mut(world) {
        if !patrol.is_android {
            continue;
        }
        let matched = if let Some(target_nid) = npc_id {
            nid.0 == target_nid
        } else if let Some((px, py)) = player_tile {
            let d = (tp.x as i32 - px as i32).abs() + (tp.y as i32 - py as i32).abs();
            d <= 3
        } else {
            false
        };
        if matched {
            patrol.stunned_secs = 14.0;
            stunned_name = Some((npc.name.clone(), (tp.x, tp.y)));
            break;
        }
    }

    if let Some((name, (tx, ty))) = stunned_name {
        if let Some(mut pulse) =
            world.get_resource_mut::<crate::systems::telemetry_fx::TelemetryPulseQueue>()
        {
            pulse.push(
                tx,
                ty,
                crate::systems::telemetry_fx::PulseKind::Acoustic,
            );
        }
        log_event(
            world,
            format!(
                "> [전자교란기] {}에게 단거리 펄스 방출! (약 14초간 순찰 정지)",
                name
            ),
        );
        log_narration(
            world,
            format!(
                "{}의 광학 센서가 불꽃을 튀며 일시 멈춰 섰다. 별도의 교전 없이 조용히 지나갈 수 있다.",
                name
            ),
        );
        true
    } else {
        log_event(
            world,
            "> [전자교란기] 펄스를 시험 발사했지만 반경 안에 교란할 안드로이드가 없다.".to_string(),
        );
        true
    }
}

/// 공통 도구 기본 사용 반응 (위상 접선기 / 신경 봉인 해제키 등)
pub fn handle_common_city_tool(
    world: &mut World,
    item_id: u32,
    npc_id: Option<u32>,
) -> bool {
    if item_id == city_items::EMP_DISRUPTOR {
        return try_use_emp_on_android(world, item_id, npc_id);
    }
    if item_id == city_items::NERVE_ANTIDOTE {
        if let Some(mut city) = world.get_resource_mut::<CityState>() {
            city.neural_sync = 100.0;
        }
        log_event(
            world,
            "> [신경 봉인 해제키] 목덜미 단자에 해제 코드를 주입했다 — 신경 안정도 100%!".to_string(),
        );
        log_monolog(
            world,
            "혈관과 시신경을 옥죄던 차가운 압박감이 씻은 듯 사라졌다. 이제 차 실장의 협박은 통하지 않는다.",
        );
        return true;
    }
    if item_id == city_items::PHASE_TERMINAL {
        log_event(
            world,
            "> [위상 접선기] 주변 광선망 파형을 스캔했다. 보안 단말이나 서버 랙 앞에서 사용하면 회선에 접속할 수 있다."
                .to_string(),
        );
        return true;
    }
    false
}
