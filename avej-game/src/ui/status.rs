//! 상태 바([L1]), 2단 포커스·액션 독([L3]), 우측 푸터([R5]) 동기화 시스템

use crate::components::{FocusCache, FocusType, Inventory, Player, PlayerParameter};
use crate::core::game_state::GameState;
use crate::resources::{
    BookReaderState, DialogueState, EquippedItem, ItemRegistry, MapData, ScreenColorMask,
};
use bevy::prelude::*;

/// [L1] 플레이어 이름 · 위치 텍스트
#[derive(Component)]
pub struct StatusTextName;

/// [L1] HP 수치 텍스트
#[derive(Component)]
pub struct StatusTextHp;

/// [L1] 10칸 픽셀 HP 게이지 세그먼트 (0..10)
#[derive(Component)]
pub struct HpSegment(pub usize);

/// [R5] 우측 푸터 보조 스탯 (SP · $)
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

fn map_display_name(map_id: u32) -> &'static str {
    match map_id {
        1 => "4F 원룸 아파트",
        2 => "3F 복도",
        3 => "지하 창고",
        _ => "단색의 공간",
    }
}

/// 상태 바([L1]) 및 푸터([R5]) 업데이트 시스템
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn status_update_system(
    player_query: Query<(&Player, &PlayerParameter)>,
    map_data: Res<MapData>,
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
    let Some((player, params)) = player_query.iter().next() else {
        return;
    };

    let loc = map_display_name(map_data.map_id);
    let header_str = format!("{} · {}", player.name, loc);
    for mut text in name_query.iter_mut() {
        if text.0 != header_str {
            text.0 = header_str.clone();
        }
    }

    let hp_str = format!("HP {:>3}/100", params.hp.clamp(0, 100));
    for mut text in hp_query.iter_mut() {
        if text.0 != hp_str {
            text.0 = hp_str.clone();
        }
    }

    let footer_str = format!("SP {:>2}/40 · ${}", params.mp.clamp(0, 99), params.gold);
    for mut text in footer_query.iter_mut() {
        if text.0 != footer_str {
            text.0 = footer_str.clone();
        }
    }

    let filled = ((params.hp.clamp(0, 100) as f32 / 100.0) * 10.0).round() as usize;
    let pal = &screen_color.palette;
    for (seg, mut bg) in seg_query.iter_mut() {
        bg.0 = if seg.0 < filled {
            pal.primary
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
) {
    let pal = &screen_color.palette;

    // 장착 인덱스 범위 보정 및 현재 손에 든 물건 이름 조회
    let held_name = if let Some(inv) = inv_query.iter().next() {
        equipped.clamp_to(inv.items.len());
        equipped
            .index
            .and_then(|idx| inv.items.get(idx))
            .map(|item| item_registry.get_name(item.item_id))
    } else {
        None
    };

    let held_str = match &held_name {
        Some(name) => format!("[Z] 손: {}", name),
        None => "[Z] 손: 맨손".to_string(),
    };
    for mut text in held_text_q.iter_mut() {
        if text.0 != held_str {
            text.0 = held_str.clone();
        }
    }

    // 현재 상태 + 포커스 기준 [L3-1] 요약 & [L3-2] 주 실행 버튼 라벨 결정
    let (summary, primary_label, active_mode) = match state.get() {
        GameState::Dialogue => (
            format!("> 대화 중: {}", dialogue.npc_name),
            "[Enter] 질문 보내기".to_string(),
            Some(FocusType::Talk),
        ),
        GameState::BookReader => {
            let at_end = book.current_page + 1 >= book.page_count();
            (
                format!("> 열람 중: {}", book.title),
                if at_end {
                    "[Esc] 책 덮기".to_string()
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
            match focus_cache.focus_type {
                FocusType::Look => (
                    format!("> 포커스: {}", tname),
                    format!("[A] {} 자세히 보기", tname),
                    active,
                ),
                FocusType::Search => (
                    format!("> 포커스: {}", tname),
                    format!("[A] {} 조사하기", tname),
                    active,
                ),
                FocusType::Talk => (
                    format!("> 포커스: {}", tname),
                    format!("[A] {} 대화", tname),
                    active,
                ),
                FocusType::Open => (
                    format!("> 문 앞: {}", tname),
                    "[A] 문 열기 / 닫기".to_string(),
                    active,
                ),
                FocusType::Action => (
                    format!("> 포커스: {}", tname),
                    format!("[A] {} 조작", tname),
                    active,
                ),
                FocusType::None => {
                    let act = match &held_name {
                        Some(name) => format!("[A] {} 사용", name),
                        None => "[A] 주변 확인".to_string(),
                    };
                    ("> 주변 탐색 대기".to_string(), act, active)
                }
            }
        }
    };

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
