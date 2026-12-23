//! 우측 하단 스마트 컨텍스트 독 ([R3+R4]: 손에 든 것 / 키워드 대화 / 책 · 메모)
//! 모든 텍스트는 DungGeunMo.ttf 16px 고정을 준수한다.

use crate::components::{Inventory, Player};
use crate::core::config::{UI_FONT_PATH, UI_FONT_SIZE};
use crate::core::game_state::{ActiveCampaign, GameState};
use crate::resources::{
    BookReaderState, CityState, DialogueState, EquippedItem, ItemRegistry, MysteryState,
    ScreenColorMask,
};
use crate::ui::console::parse_keyword_sections;
use crate::ui::input::{ButtonAction, InputButton};
use crate::ui::layout::fixed_font;
use bevy::prelude::*;

/// 스마트 컨텍스트 독 3가지 탭
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContextTab {
    #[default]
    HeldItems,
    Dialogue,
    Book,
}

/// 스마트 컨텍스트 독 상태 리소스
#[derive(Resource)]
pub struct ContextDockState {
    pub active_tab: ContextTab,
    pub dirty: bool,
}

impl Default for ContextDockState {
    fn default() -> Self {
        Self {
            active_tab: ContextTab::HeldItems,
            dirty: true,
        }
    }
}

/// [R3] 탭 버튼 마커
#[derive(Component)]
pub struct ContextTabBtn(pub ContextTab);

/// [R4] 동적 컨텍스트 본문 컨테이너 마커
#[derive(Component)]
pub struct ContextDockBody;

/// GameState 전환 시 컨텍스트 탭 자동 동기화
pub fn sync_context_tab_on_state_system(
    state: Res<State<GameState>>,
    mut dock: ResMut<ContextDockState>,
) {
    if !state.is_changed() {
        return;
    }
    let desired = match state.get() {
        GameState::Dialogue => Some(ContextTab::Dialogue),
        GameState::BookReader => Some(ContextTab::Book),
        GameState::Exploring => Some(ContextTab::HeldItems),
        _ => None,
    };
    if let Some(tab) = desired {
        if dock.active_tab != tab {
            dock.active_tab = tab;
        }
        dock.dirty = true;
    }
}

/// 스마트 컨텍스트 독 탭 스타일 & 본문 렌더링 시스템
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn context_dock_render_system(
    mut commands: Commands,
    mut dock: ResMut<ContextDockState>,
    screen_color: Res<ScreenColorMask>,
    dialogue: Res<DialogueState>,
    book: Res<BookReaderState>,
    equipped: Res<EquippedItem>,
    item_registry: Res<ItemRegistry>,
    campaign: Res<ActiveCampaign>,
    mystery: Res<MysteryState>,
    city: Res<CityState>,
    inv_query: Query<(Ref<Inventory>,), With<Player>>,
    mut body_query: Query<(Entity, Option<&Children>, Option<&mut bevy::ui::ScrollPosition>), With<ContextDockBody>>,
    mut tab_btn_query: Query<(
        &ContextTabBtn,
        &mut BackgroundColor,
        &mut BorderColor,
        &Children,
    )>,
    mut tab_text_query: Query<&mut TextColor>,
    asset_server: Res<AssetServer>,
    mobile: Res<crate::ui::mobile::MobileLayout>,
) {
    let inv_changed = inv_query
        .iter()
        .next()
        .map(|(inv,)| inv.is_changed())
        .unwrap_or(false);

    let needs_rebuild = dock.dirty
        || screen_color.is_changed()
        || dialogue.is_changed()
        || book.is_changed()
        || equipped.is_changed()
        || mystery.is_changed()
        || city.is_changed()
        || campaign.is_changed()
        || inv_changed;

    if !needs_rebuild {
        return;
    }

    let pal = &screen_color.palette;

    // 1. 탭 헤더 3개 색상 갱신
    for (tab_btn, mut bg, mut border, children) in tab_btn_query.iter_mut() {
        let is_active = tab_btn.0 == dock.active_tab;
        bg.0 = if is_active {
            pal.primary
        } else {
            pal.panel_bg_alt
        };
        *border = BorderColor::from(if is_active { pal.primary } else { pal.border });
        for child in children.iter() {
            if let Ok(mut tc) = tab_text_query.get_mut(child) {
                tc.0 = if is_active {
                    pal.void_bg
                } else {
                    pal.primary_mid
                };
            }
        }
    }

    // 2. 본문 재구성
    let Ok((body_entity, children, scroll)) = body_query.single_mut() else {
        return;
    };
    if dock.active_tab == ContextTab::Book && book.is_changed() {
        if let Some(mut scroll) = scroll { scroll.0 = Vec2::ZERO; }
    }
    if let Some(children) = children {
        for child in children.iter() {
            commands.entity(child).despawn();
        }
    }

    let font = asset_server.load(UI_FONT_PATH);
    let inventory = inv_query.iter().next().map(|(inv,)| inv.into_inner());

    let (ending_title, dock_hint) = match *campaign {
        ActiveCampaign::DemoResidualPressure => (
            mystery.ending.map(|e| e.title()),
            format!(
                "[Z] 순환 · [A] 도구/책 사용 · 확보 진실 {}/5",
                mystery.truths.count()
            ),
        ),
        ActiveCampaign::MainCity => (
            city.ending.map(|e| e.title()),
            format!(
                "[Z] 순환 · [A] 사용 · 백탑 개방 {}F/10F · [F5] 저장",
                city.max_spire_floor
            ),
        ),
    };

    match dock.active_tab {
        ContextTab::HeldItems => {
            build_held_items_body(
                &mut commands,
                body_entity,
                inventory,
                &equipped,
                &item_registry,
                ending_title,
                &dock_hint,
                pal,
                &font,
            );
        }
        ContextTab::Dialogue => {
            build_dialogue_body(
                &mut commands,
                body_entity,
                &dialogue,
                inventory,
                &equipped,
                &item_registry,
                pal,
                &font,
                mobile.active,
            );
        }
        ContextTab::Book => {
            build_book_body(&mut commands, body_entity, &book, pal, &font, mobile.active);
        }
    }

    dock.dirty = false;
}

#[allow(clippy::too_many_arguments)]
fn build_held_items_body(
    commands: &mut Commands,
    body_entity: Entity,
    inventory: Option<&Inventory>,
    equipped: &EquippedItem,
    item_registry: &ItemRegistry,
    ending_title: Option<&str>,
    dock_hint: &str,
    pal: &crate::core::theme::ThemePalette,
    font: &Handle<Font>,
) {
    commands.entity(body_entity).with_children(|parent| {
        // 엔딩 도달 시 컴팩트 1행 배너 + 타이틀로 돌아가기 버튼 표시
        if let Some(title) = ending_title {
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: Val::Px(8.0),
                        ..default()
                    },
                    BackgroundColor(pal.panel_bg_alt),
                    BorderColor::from(pal.focus_accent),
                ))
                .with_children(|banner| {
                    banner.spawn((
                        Text::new(title),
                        fixed_font(font.clone()),
                        TextColor(pal.focus_accent),
                    ));
                    spawn_dock_action_btn(
                        banner,
                        "[타이틀로]",
                        ButtonAction::ReturnToTitle,
                        true,
                        pal,
                        font,
                        false,
                    );
                });
        }

        // 2열 컴팩트 그리드 (맨손 + 인벤토리 최대 7개 = 8슬롯을 4행 안에 깔끔하게 수용)
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(5.0),
                ..default()
            })
            .with_children(|grid| {
                // 맨손 항목
                let bare_selected = equipped.index.is_none();
                spawn_equip_cell(
                    grid,
                    "맨손 (기본)",
                    bare_selected,
                    ButtonAction::SelectEquipped(None),
                    pal,
                    font,
                );

                if let Some(inv) = inventory {
                    let max_cells = if ending_title.is_some() { 5 } else { 7 };
                    for (idx, item) in inv.items.iter().take(max_cells).enumerate() {
                        let name = item_registry.get_name(item.item_id);
                        let is_selected = equipped.index == Some(idx);
                        spawn_equip_cell(
                            grid,
                            &name,
                            is_selected,
                            ButtonAction::SelectEquipped(Some(idx)),
                            pal,
                            font,
                        );
                    }
                    if inv.items.len() > max_cells {
                        grid.spawn((
                            Text::new(format!(
                                "  +{}개 ([Z] 순환 · [I] 가방)",
                                inv.items.len() - max_cells
                            )),
                            fixed_font(font.clone()),
                            TextColor(pal.primary_dim),
                        ));
                    }
                }
            });

        // 하단 안내 바
        parent
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    border: UiRect::top(Val::Px(1.0)),
                    padding: UiRect::top(Val::Px(5.0)),
                    ..default()
                },
                BorderColor::from(pal.primary_dim),
            ))
            .with_children(|hint| {
                hint.spawn((
                    Text::new(dock_hint.to_string()),
                    fixed_font(font.clone()),
                    TextColor(pal.primary_mid),
                ));
            });
    });
}

fn spawn_equip_cell(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    selected: bool,
    action: ButtonAction,
    pal: &crate::core::theme::ThemePalette,
    font: &Handle<Font>,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Percent(48.5),
                height: Val::Px(28.0),
                padding: UiRect::horizontal(Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(if selected {
                pal.primary.with_alpha(0.18)
            } else {
                pal.void_bg
            }),
            BorderColor::from(if selected { pal.primary } else { pal.border }),
            if selected {
                InputButton::selected(action)
            } else {
                InputButton::standard(action)
            },
        ))
        .with_children(|row| {
            let prefix = if selected { "> " } else { "  " };
            row.spawn((
                Text::new(format!("{}{}", prefix, label)),
                fixed_font(font.clone()),
                TextColor(if selected {
                    pal.primary
                } else {
                    pal.primary_mid
                }),
            ));
            if selected {
                row.spawn((
                    Text::new("[듦]"),
                    fixed_font(font.clone()),
                    TextColor(pal.focus_accent),
                ));
            }
        });
}

#[allow(clippy::too_many_arguments)]
fn build_dialogue_body(
    commands: &mut Commands,
    body_entity: Entity,
    dialogue: &DialogueState,
    inventory: Option<&Inventory>,
    equipped: &EquippedItem,
    item_registry: &ItemRegistry,
    pal: &crate::core::theme::ThemePalette,
    font: &Handle<Font>,
    mobile: bool,
) {
    let held_info = equipped.index.and_then(|idx| {
        inventory
            .and_then(|inv| inv.items.get(idx))
            .map(|it| (it.item_id, item_registry.get_name(it.item_id)))
    });

    commands.entity(body_entity).with_children(|parent| {
        // 상단: 대상 안내 + 클릭 가능한 키워드 칩 + [제시: 손에 든 물건] 칩
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                flex_shrink: if mobile { 0.0 } else { 1.0 },
                ..default()
            })
            .with_children(|top| {
                // 상단 헤더 + 인라인 [Esc] 닫기 버튼 (직접 입력창 제거 -> 키워드 칩 전용 공간 확대!)
                top.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        border: UiRect::bottom(Val::Px(1.0)),
                        padding: UiRect::bottom(Val::Px(5.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: Val::Px(8.0),
                        ..default()
                    },
                    BorderColor::from(pal.primary_dim),
                ))
                .with_children(|hdr| {
                    let header_msg = if mobile && dialogue.is_open() {
                        format!("{} — 키워드 선택", dialogue.npc_name)
                    } else if dialogue.is_open() {
                        format!("{} — 키워드 선택 ([Tab] 증거 교체)", dialogue.npc_name)
                    } else {
                        "수집된 대화 키워드 (NPC와 [W]→[A]로 대화)".to_string()
                    };
                    hdr.spawn((
                        Text::new(header_msg),
                        fixed_font(font.clone()),
                        TextColor(pal.text_monolog),
                    ));
                    if dialogue.is_open() && !mobile {
                        spawn_dock_action_btn(
                            hdr,
                            "[Esc] 닫기",
                            ButtonAction::DialogueClose,
                            false,
                            pal,
                            font,
                            false,
                        );
                    }
                });

                // 키워드 칩 랩 컨테이너
                top.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|chips| {
                    // 대화 중 손에 든 물건이 있으면 [제시] 또는 [기압 측정] 강조 칩을 맨 앞에 노출
                    if dialogue.is_open() {
                        if let Some((item_id, ref name)) = held_info {
                            let chip_label = if item_id
                                == crate::resources::item_registry::demo_items::BAROMETER
                            {
                                format!("[측정: {}]", name)
                            } else {
                                format!("[제시: {}]", name)
                            };
                            chips
                                .spawn((
                                    Button,
                                    Node {
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                        min_height: Val::Px(if mobile { 48.0 } else { 0.0 }),
                                        border: UiRect::all(Val::Px(1.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(pal.focus_accent.with_alpha(0.18)),
                                    BorderColor::from(pal.focus_accent),
                                    InputButton::standard(ButtonAction::DialoguePresentEquipped),
                                ))
                                .with_children(|btn| {
                                    btn.spawn((
                                        Text::new(chip_label),
                                        fixed_font(font.clone()),
                                        TextColor(pal.focus_accent),
                                    ));
                                });
                        }
                    }

                    for kw in &dialogue.discovered_keywords {
                        let is_bye = kw == "작별";
                        chips
                            .spawn((
                                Button,
                                Node {
                                    padding: UiRect::axes(Val::Px(9.0), Val::Px(5.0)),
                                    min_height: Val::Px(if mobile { 48.0 } else { 0.0 }),
                                    border: UiRect::all(Val::Px(1.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(pal.void_bg),
                                BorderColor::from(if is_bye {
                                    pal.border
                                } else {
                                    pal.text_keyword
                                }),
                                InputButton::standard(ButtonAction::DialogueKeyword(kw.clone())),
                            ))
                            .with_children(|btn| {
                                btn.spawn((
                                    Text::new(kw.clone()),
                                    fixed_font(font.clone()),
                                    TextColor(if is_bye {
                                        pal.primary_mid
                                    } else {
                                        pal.text_keyword
                                    }),
                                ));
                            });
                    }
                });
            });
    });
}

fn build_book_body(
    commands: &mut Commands,
    body_entity: Entity,
    book: &BookReaderState,
    pal: &crate::core::theme::ThemePalette,
    font: &Handle<Font>,
    mobile: bool,
) {
    commands.entity(body_entity).with_children(|parent| {
        // 상단: 책 제목 + 인라인 페이지 네비게이션 + 본문 (컴팩트 최적화)
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                flex_shrink: if mobile { 0.0 } else { 1.0 },
                ..default()
            })
            .with_children(|top| {
                // 책 헤더 + 인라인 페이지 버튼 ([<] [>] [Esc])
                top.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        border: UiRect::bottom(Val::Px(1.0)),
                        padding: UiRect::bottom(Val::Px(5.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    },
                    BorderColor::from(pal.primary_dim),
                ))
                .with_children(|hdr| {
                    hdr.spawn((
                        Text::new(format!(
                            "{} (#{} / {})",
                            book.title,
                            book.current_page + 1,
                            book.page_count()
                        )),
                        fixed_font(font.clone()),
                        TextColor(pal.focus_accent),
                    ));
                    hdr.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|nav| {
                        spawn_dock_action_btn(
                            nav,
                            "< 이전",
                            ButtonAction::BookPrevPage,
                            false,
                            pal,
                            font,
                            mobile,
                        );
                        spawn_dock_action_btn(
                            nav,
                            "다음 >",
                            ButtonAction::BookNextPage,
                            true,
                            pal,
                            font,
                            mobile,
                        );
                        spawn_dock_action_btn(
                            nav,
                            "닫기",
                            ButtonAction::BookClose,
                            false,
                            pal,
                            font,
                            mobile,
                        );
                    });
                });

                // 본문 줄 렌더링 ({키워드} 파싱 포함)
                top.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.0),
                    ..default()
                })
                .with_children(|lines| {
                    for line in book.current_lines() {
                        if line.is_empty() {
                            lines.spawn(Node {
                                height: Val::Px(5.0),
                                ..default()
                            });
                            continue;
                        }
                        let (sections, _) = parse_keyword_sections(
                            line,
                            crate::ui::console::LogColorType::Normal,
                            None,
                        );
                        lines
                            .spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                flex_wrap: FlexWrap::Wrap,
                                ..default()
                            })
                            .with_children(|row| {
                                let multi = sections.len() > 1;
                                for sec in sections {
                                    if sec.is_keyword {
                                        row.spawn((
                                            Node {
                                                padding: UiRect::horizontal(Val::Px(3.0)),
                                                border: UiRect::bottom(Val::Px(1.0)),
                                                ..default()
                                            },
                                            BackgroundColor(pal.text_keyword.with_alpha(0.18)),
                                            BorderColor::from(pal.text_keyword),
                                        ))
                                        .with_children(
                                            |kw| {
                                                kw.spawn((
                                                    Text::new(sec.text),
                                                    TextFont {
                                                        font: font.clone(),
                                                        font_size: UI_FONT_SIZE,
                                                        ..default()
                                                    },
                                                    TextColor(pal.text_keyword),
                                                ));
                                            },
                                        );
                                    } else if multi {
                                        for word in sec.text.split_inclusive(' ') {
                                            row.spawn((
                                                Text::new(word),
                                                TextFont {
                                                    font: font.clone(),
                                                    font_size: UI_FONT_SIZE,
                                                    ..default()
                                                },
                                                TextColor(pal.primary),
                                            ));
                                        }
                                    } else {
                                        row.spawn((
                                            Text::new(sec.text),
                                            TextFont {
                                                font: font.clone(),
                                                font_size: UI_FONT_SIZE,
                                                ..default()
                                            },
                                            TextColor(pal.primary),
                                        ));
                                    }
                                }
                            });
                    }
                });
            });
    });
}

fn spawn_dock_action_btn(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    action: ButtonAction,
    highlight: bool,
    pal: &crate::core::theme::ThemePalette,
    font: &Handle<Font>,
    mobile: bool,
) {
    parent
        .spawn((
            Button,
            Node {
                padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                min_height: Val::Px(if mobile { 48.0 } else { 0.0 }),
                border: UiRect::all(Val::Px(1.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(if highlight {
                pal.panel_bg_alt
            } else {
                pal.void_bg
            }),
            BorderColor::from(if highlight { pal.primary } else { pal.border }),
            InputButton::standard(action),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label),
                fixed_font(font.clone()),
                TextColor(if highlight {
                    pal.primary
                } else {
                    pal.primary_mid
                }),
            ));
        });
}
