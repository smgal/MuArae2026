//! 상태 바([L1]), 2단 포커스·액션 독([L3]), 우측 푸터([R5]) 동기화 시스템
//! SF 추리 데모 연동: 폐압 ΔP 10칸 게이지, 대기압/외부 시계, 손에 든 도구별 동적 [A] 버튼 라벨

use crate::components::{FocusCache, FocusType, Inventory, Player, PlayerParameter};
use crate::core::game_state::{ActiveCampaign, GameState};
use crate::resources::item_registry::{city_items, demo_items};
use crate::resources::{
    BookReaderState, CityState, DialogueState, EquippedItem, ItemRegistry, MapData, MysteryState,
    ScreenColorMask,
};
use bevy::prelude::*;

/// [L1] 플레이어 이름 · 위치 텍스트
#[derive(Component)]
pub struct StatusTextName;

/// [L1] 폐압 ΔP 수치 텍스트
#[derive(Component)]
pub struct StatusTextHp;

/// [L1] 10칸 픽셀 게이지 세그먼트 (0..10)
#[derive(Component)]
pub struct HpSegment(pub usize);

/// [R5] 우측 푸터 보조 상태 (대기압 · 외부 시계)
#[derive(Component)]
pub struct StatusFooterStatsText;

/// [L3-1] 현재 포커스 요약 텍스트
#[derive(Component)]
pub struct FocusSummaryText;

/// [L3-1] 현재 손에 든 물건 텍스트
#[derive(Component)]
pub struct HeldItemSummaryText;

/// [L3-2] 포커스 모드 버튼 ([Q] 보기 / [S] 찾기 / [W] 대화)
#[derive(Component)]
pub struct FocusModeBtn(pub FocusType);

/// [L3-2] 주 실행 버튼 ([A])
#[derive(Component)]
pub struct PrimaryActionBtn;

/// [L3-2] 주 실행 버튼 동적 라벨
#[derive(Component)]
pub struct PrimaryActionText;

fn map_display_name(map_data: &MapData, player_tile: Option<(u32, u32)>) -> String {
    if let Some((tx, ty)) = player_tile {
        let zoned = map_data.location_name_at(tx, ty);
        if !zoned.is_empty() {
            return zoned.to_string();
        }
    }
    if !map_data.location_name.is_empty() {
        return map_data.location_name.clone();
    }
    match map_data.map_id {
        1 => "4구역 중앙 회랑 · 해부실".to_string(),
        2 => "충전소 · 기압 분배실".to_string(),
        3 => "지하 저압 코어 · 공명실".to_string(),
        4 => "거주 숙소동 (개인실 구역)".to_string(),
        _ => "단색의 공간".to_string(),
    }
}

/// 상태 바([L1]) 및 푸터([R5]) 업데이트 시스템
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn status_update_system(
    mut player_query: Query<(
        &Player,
        &mut PlayerParameter,
        Option<&crate::components::TilePosition>,
    )>,
    campaign: Res<ActiveCampaign>,
    map_data: Res<MapData>,
    mystery: Res<MysteryState>,
    city: Res<CityState>,
    screen_color: Res<ScreenColorMask>,
    mut name_query: Query<
        &mut Text,
        (
            With<StatusTextName>,
            Without<StatusTextHp>,
            Without<StatusFooterStatsText>,
        ),
    >,
    mut hp_query: Query<
        &mut Text,
        (
            With<StatusTextHp>,
            Without<StatusTextName>,
            Without<StatusFooterStatsText>,
        ),
    >,
    mut footer_query: Query<
        &mut Text,
        (
            With<StatusFooterStatsText>,
            Without<StatusTextName>,
            Without<StatusTextHp>,
        ),
    >,
    mut seg_query: Query<(&HpSegment, &mut BackgroundColor)>,
) {
    let Some((player, mut params, tile_pos)) = player_query.iter_mut().next() else {
        return;
    };

    let (gauge_pct, hp_str, footer_str) = match *campaign {
        ActiveCampaign::DemoResidualPressure => {
            let lung_pct = mystery.lung_pressure.round().clamp(0.0, 100.0) as i32;
            (
                lung_pct,
                format!("잔압 {:>3}%", lung_pct),
                format!(
                    "대기 {:>2.0}bar · {}",
                    mystery.ambient_pressure,
                    mystery.formatted_clock()
                ),
            )
        }
        ActiveCampaign::MainCity => {
            let sync_pct = city.neural_sync.round().clamp(0.0, 100.0) as i32;
            if params.gold != city.credits as i32 {
                params.gold = city.credits as i32;
            }
            (
                sync_pct,
                format!("신경 {:>3}%", sync_pct),
                format!("{} Cr · {}", city.credits, city.formatted_clock()),
            )
        }
    };

    if params.hp != gauge_pct {
        params.hp = gauge_pct;
    }

    let loc = map_display_name(&map_data, tile_pos.map(|tp| (tp.x, tp.y)));
    let header_str = format!("{} · {}", player.name, loc);
    for mut text in name_query.iter_mut() {
        if text.0 != header_str {
            text.0 = header_str.clone();
        }
    }

    for mut text in hp_query.iter_mut() {
        if text.0 != hp_str {
            text.0 = hp_str.clone();
        }
    }

    for mut text in footer_query.iter_mut() {
        if text.0 != footer_str {
            text.0 = footer_str.clone();
        }
    }

    let filled = ((gauge_pct as f32 / 100.0) * 10.0).round() as usize;
    let pal = &screen_color.palette;
    for (seg, mut bg) in seg_query.iter_mut() {
        bg.0 = if seg.0 < filled {
            if gauge_pct <= 25 {
                pal.focus_accent
            } else {
                pal.primary
            }
        } else {
            pal.void_bg
        };
    }
}

/// 2단 포커스 · 액션 독([L3]) 동적 동기화 시스템
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn focus_dock_update_system(
    state: Res<State<GameState>>,
    focus_cache: Res<FocusCache>,
    dialogue: Res<DialogueState>,
    book: Res<BookReaderState>,
    mut equipped: ResMut<EquippedItem>,
    item_registry: Res<ItemRegistry>,
    screen_color: Res<ScreenColorMask>,
    inv_query: Query<&Inventory, With<Player>>,
    mut focus_text_q: Query<
        &mut Text,
        (
            With<FocusSummaryText>,
            Without<HeldItemSummaryText>,
            Without<PrimaryActionText>,
        ),
    >,
    mut held_text_q: Query<
        &mut Text,
        (
            With<HeldItemSummaryText>,
            Without<FocusSummaryText>,
            Without<PrimaryActionText>,
        ),
    >,
    mut primary_text_q: Query<
        &mut Text,
        (
            With<PrimaryActionText>,
            Without<FocusSummaryText>,
            Without<HeldItemSummaryText>,
        ),
    >,
    mut mode_btn_q: Query<
        (
            &FocusModeBtn,
            &mut BackgroundColor,
            &mut BorderColor,
            &Children,
        ),
        Without<PrimaryActionBtn>,
    >,
    mut btn_text_color_q: Query<&mut TextColor>,
    mobile: Res<crate::ui::mobile::MobileLayout>,
) {
    let pal = &screen_color.palette;

    // 장착 인덱스 범위 보정 및 현재 손에 든 물건 정보 조회
    // 주의: 범위를 벗어났을 때만 ResMut 역참조를 수행해 매 프레임 Changed<EquippedItem> 오염(깜박임)을 방지한다.
    let held_item = if let Some(inv) = inv_query.iter().next() {
        let needs_clamp = match (inv.items.len(), equipped.index) {
            (0, Some(_)) => true,
            (len, Some(idx)) if idx >= len => true,
            _ => false,
        };
        if needs_clamp {
            equipped.clamp_to(inv.items.len());
        }
        equipped
            .index
            .and_then(|idx| inv.items.get(idx))
            .map(|item| {
                (
                    item.item_id,
                    item_registry.get_name(item.item_id),
                    item_registry.is_tool(item.item_id),
                    item_registry.is_book(item.item_id),
                )
            })
    } else {
        None
    };

    let held_str = match &held_item {
        Some((_, name, _, _)) => format!("[Z] 손: {}", name),
        None => "[Z] 손: 맨손".to_string(),
    };
    let held_str = if mobile.active { held_str.trim_start_matches("[Z] ").to_string() } else { held_str };
    for mut text in held_text_q.iter_mut() {
        if text.0 != held_str {
            text.0 = held_str.clone();
        }
    }

    // 현재 상태 + 포커스 + 손에 든 도구 기준 [L3-1] 요약 & [L3-2] 주 실행 버튼 라벨 결정
    let (summary, primary_label, active_mode) = match state.get() {
        GameState::Dialogue => (
            format!("> 대화 중: {}", dialogue.npc_name),
            "[Esc] 대화 마치기".to_string(),
            Some(FocusType::Talk),
        ),
        GameState::BookReader => {
            let at_end = book.current_page + 1 >= book.page_count();
            (
                format!("> 열람 중: {}", book.title),
                if at_end {
                    "[Esc] 기록 닫기".to_string()
                } else {
                    "[PgDn] 다음 페이지".to_string()
                },
                None,
            )
        }
        _ => {
            let active = focus_cache.manual_mode.or(match focus_cache.focus_type {
                FocusType::Look | FocusType::Search | FocusType::Talk => {
                    Some(focus_cache.focus_type)
                }
                _ => None,
            });
            let tname = if focus_cache.target_name.is_empty() {
                "대상".to_string()
            } else {
                focus_cache.target_name.clone()
            };

            // 도구 보유 시 포커스 대상에 맞춘 직관적 라벨 표시 (단 [W] 수동 대화 모드에서는 대화 우선)
            let tool_verb: Option<&str> = match (&held_item, focus_cache.manual_mode) {
                (Some((id, _, true, _)), m) if m != Some(FocusType::Talk) => match *id {
                    demo_items::BAROMETER => Some("기압 측정"),
                    demo_items::PRISM_MIRROR => Some("거울 반사"),
                    demo_items::TUNING_ROD => Some("청진 청취"),
                    demo_items::ARCHIVE_KEYCARD => Some("키카드 사용"),
                    demo_items::VALVE_WRENCH => Some("렌치 조작"),
                    demo_items::SNAPSHOT_CORE => Some("코어 접속"),
                    city_items::PHASE_TERMINAL => Some("회선 접속"),
                    city_items::EMP_DISRUPTOR => Some("전자 교란"),
                    city_items::KANG_IMPRINT => Some("잔향 해독"),
                    city_items::GOV_PASS => Some("통행증 인증"),
                    city_items::HOSTEL_PASS => Some("카드 인증"),
                    city_items::BOILER_KEY => Some("열쇠 사용"),
                    city_items::THIRD_SEAL => Some("제3인장 입력"),
                    city_items::AUDIT_SEAL_CODE => Some("봉인 집행"),
                    city_items::NERVE_ANTIDOTE => Some("봉인 해제"),
                    _ => Some("도구 사용"),
                },
                _ => None,
            };

            match focus_cache.focus_type {
                FocusType::Look => {
                    let act = match tool_verb {
                        Some(v) => format!("[A] {}: {}", v, tname),
                        None => format!("[A] {} 살펴보기", tname),
                    };
                    (format!("> 포커스: {}", tname), act, active)
                }
                FocusType::Search => {
                    let act = match tool_verb {
                        Some(v) => format!("[A] {}: {}", v, tname),
                        None => format!("[A] {} 조사하기", tname),
                    };
                    (format!("> 포커스: {}", tname), act, active)
                }
                FocusType::Talk => {
                    let act = match (held_item.as_ref().map(|x| x.0), focus_cache.manual_mode) {
                        (Some(demo_items::BAROMETER), m) if m != Some(FocusType::Talk) => {
                            format!("[A] 기압 측정: {}", tname)
                        }
                        (Some(city_items::EMP_DISRUPTOR), m) if m != Some(FocusType::Talk) => {
                            format!("[A] 전자 교란: {}", tname)
                        }
                        _ => format!("[A] {} 대화", tname),
                    };
                    (format!("> 대상: {}", tname), act, active)
                }
                FocusType::Open => {
                    let act = match held_item.as_ref().map(|x| x.0) {
                        Some(demo_items::TUNING_ROD) => format!("[A] 청진 청취: {}", tname),
                        Some(demo_items::BAROMETER) if tname.contains("에어락") => {
                            format!("[A] 기압 측정: {}", tname)
                        }
                        _ => "[A] 문 열기 / 닫기".to_string(),
                    };
                    (format!("> 문 앞: {}", tname), act, active)
                }
                FocusType::Action => {
                    let act = match tool_verb {
                        Some(v) => format!("[A] {}: {}", v, tname),
                        None => format!("[A] {} 조작", tname),
                    };
                    (format!("> 포커스: {}", tname), act, active)
                }
                FocusType::None => {
                    let act = match &held_item {
                        Some((demo_items::BAROMETER, _, _, _)) => {
                            "[A] 대기압·기류 측정".to_string()
                        }
                        Some((demo_items::PRISM_MIRROR, _, _, _)) => {
                            "[A] 거울로 자신 비추기".to_string()
                        }
                        Some((demo_items::TUNING_ROD, _, _, _)) => "[A] 바닥 진동 청취".to_string(),
                        Some((_, name, _, true)) => format!("[A] {} 열람", name),
                        Some((_, name, _, _)) => format!("[A] {} 사용", name),
                        None => "[A] 주변 확인".to_string(),
                    };
                    ("> 주변 탐색 대기".to_string(), act, active)
                }
            }
        }
    };

    let primary_label = if mobile.active {
        primary_label.split_once("] ").map_or(primary_label.as_str(), |(_, action)| action).to_string()
    } else { primary_label };
    for mut text in focus_text_q.iter_mut() {
        if text.0 != summary {
            text.0 = summary.clone();
        }
    }
    for mut text in primary_text_q.iter_mut() {
        if text.0 != primary_label {
            text.0 = primary_label.clone();
        }
    }

    // [Q] 보기 / [S] 찾기 / [W] 대화 버튼 활성 강조 동기화
    for (mode_btn, mut bg, mut border, children) in mode_btn_q.iter_mut() {
        let is_active = active_mode == Some(mode_btn.0);
        bg.0 = if is_active {
            pal.panel_bg_alt
        } else {
            pal.void_bg
        };
        *border = BorderColor::from(if is_active {
            pal.focus_accent
        } else {
            pal.border
        });
        for child in children.iter() {
            if let Ok(mut tc) = btn_text_color_q.get_mut(child) {
                tc.0 = if is_active {
                    pal.focus_accent
                } else {
                    pal.primary_mid
                };
            }
        }
    }
}
