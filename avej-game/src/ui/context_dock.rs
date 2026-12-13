//! 우측 하단 스마트 컨텍스트 독 ([R3+R4]: 손에 든 것 / 대화 입력 / 책 · 메모)
//! 모든 텍스트는 DungGeunMo.ttf 16px 고정을 준수한다.

use crate::components::{Inventory, Player};
use crate::core::config::{UI_FONT_PATH, UI_FONT_SIZE};
use crate::core::game_state::GameState;
use crate::resources::{
    BookReaderState, DialogueState, EquippedItem, ItemRegistry, MysteryState, ScreenColorMask,
};
use crate::ui::console::parse_keyword_sections;
use crate::ui::input::{ButtonAction, InputButton};
use crate::ui::layout::fixed_font;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::ButtonState;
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

/// 대화 모드(`GameState::Dialogue`) 키보드 텍스트 입력 처리 (한글/영문 IME 텍스트 + Backspace + Enter)
pub fn dialogue_text_input_system(
    state: Res<State<GameState>>,
    mut key_reader: MessageReader<KeyboardInput>,
    mut dialogue: ResMut<DialogueState>,
    mut dock: ResMut<ContextDockState>,
) {
    if *state.get() != GameState::Dialogue {
        // 대화 모드가 아니면 이벤트만 비움
        key_reader.clear();
        return;
    }

    for ev in key_reader.read() {
        if ev.state != ButtonState::Pressed {
            continue;
        }
        match &ev.logical_key {
            Key::Backspace => {
                if dialogue.input_text.pop().is_some() {
                    dock.dirty = true;
                }
            }
            Key::Enter => {
                let text = dialogue.input_text.trim().to_string();
                if !text.is_empty() {
                    dialogue.pending_submit = Some(text);
                    dialogue.input_text.clear();
                    dock.dirty = true;
                }
            }
            Key::Space => {
                if dialogue.input_text.chars().count() < 24 {
                    dialogue.input_text.push(' ');
                    dock.dirty = true;
                }
            }
            _ => {
                if let Some(txt) = &ev.text {
                    for ch in txt.chars() {
                        if !ch.is_control() && dialogue.input_text.chars().count() < 24 {
                            dialogue.input_text.push(ch);
                            dock.dirty = true;
                        }
                    }
                }
            }
        }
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
    mystery: Res<MysteryState>,
    inv_query: Query<(Ref<Inventory>,), With<Player>>,
    body_query: Query<(Entity, Option<&Children>), With<ContextDockBody>>,
    mut tab_btn_query: Query<(
        &ContextTabBtn,
        &mut BackgroundColor,
        &mut BorderColor,
        &Children,
    )>,
    mut tab_text_query: Query<&mut TextColor>,
    asset_server: Res<AssetServer>,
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
    let Ok((body_entity, children)) = body_query.single() else {
        return;
    };
    if let Some(children) = children {
        for child in children.iter() {
            commands.entity(child).despawn();
        }
    }

    let font = asset_server.load(UI_FONT_PATH);
    let inventory = inv_query.iter().next().map(|(inv,)| inv.into_inner());

    match dock.active_tab {
        ContextTab::HeldItems => {
            build_held_items_body(
                &mut commands,
                body_entity,
                inventory,
                &equipped,
                &item_registry,
                &mystery,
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
            );
        }
        ContextTab::Book => {
            build_book_body(&mut commands, body_entity, &book, pal, &font);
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
    mystery: &MysteryState,
    pal: &crate::core::theme::ThemePalette,
    font: &Handle<Font>,
) {
    commands.entity(body_entity).with_children(|parent| {
        // 엔딩 도달 시 컴팩트 1행 배너 + 다시 시작 버튼 표시
        if let Some(ending) = mystery.ending {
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
                        Text::new(ending.title()),
                        fixed_font(font.clone()),
                        TextColor(pal.focus_accent),
                    ));
                    spawn_dock_action_btn(
                        banner,
                        "[다시 플레이]",
                        ButtonAction::RestartDemo,
                        true,
                        pal,
                        font,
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
                    let max_cells = if mystery.ending.is_some() { 5 } else { 7 };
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
                    Text::new(format!(
                        "[Z] 순환 · [A] 도구/책 사용 · 확보 진실 {}/5",
                        mystery.truths.count()
                    )),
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
            InputButton::standard(action),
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
                ..default()
            })
            .with_children(|top| {
                let header_msg = if dialogue.is_open() {
                    format!(
                        "{}에게 질문 또는 증거 제시 ([Tab]으로 증거 교체)",
                        dialogue.npc_name
                    )
                } else {
                    "수집된 대화 키워드 (NPC와 대화 시 질문 가능)".to_string()
                };
                top.spawn((
                    Text::new(header_msg),
                    fixed_font(font.clone()),
                    TextColor(pal.text_monolog),
                ));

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

        // 하단 통합 1행 툴바: > 프롬프트 입력창 + [Enter] + [Esc] (세로 50px 절약!)
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|toolbar| {
                // 입력창 (남은 폭 차지)
                toolbar
                    .spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            height: Val::Px(32.0),
                            padding: UiRect::horizontal(Val::Px(8.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            align_items: AlignItems::Center,
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(pal.void_bg),
                        BorderColor::from(if dialogue.is_open() {
                            pal.primary
                        } else {
                            pal.border
                        }),
                    ))
                    .with_children(|inp| {
                        let prompt = if dialogue.is_open() {
                            format!("> {}_", dialogue.input_text)
                        } else {
                            "> (NPC 앞에서 [W]->[A] 대화 시작)".to_string()
                        };
                        inp.spawn((
                            Text::new(prompt),
                            fixed_font(font.clone()),
                            TextColor(if dialogue.is_open() {
                                pal.primary
                            } else {
                                pal.primary_dim
                            }),
                        ));
                    });

                spawn_dock_action_btn(
                    toolbar,
                    "[Enter]",
                    ButtonAction::DialogueSubmit,
                    true,
                    pal,
                    font,
                );
                spawn_dock_action_btn(
                    toolbar,
                    "[Esc]",
                    ButtonAction::DialogueClose,
                    false,
                    pal,
                    font,
                );
            });
    });
}

fn build_book_body(
    commands: &mut Commands,
    body_entity: Entity,
    book: &BookReaderState,
    pal: &crate::core::theme::ThemePalette,
    font: &Handle<Font>,
) {
    commands.entity(body_entity).with_children(|parent| {
        // 상단: 책 제목 + 인라인 페이지 네비게이션 + 본문 (컴팩트 최적화)
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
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
                        );
                        spawn_dock_action_btn(
                            nav,
                            "다음 >",
                            ButtonAction::BookNextPage,
                            true,
                            pal,
                            font,
                        );
                        spawn_dock_action_btn(
                            nav,
                            "닫기",
                            ButtonAction::BookClose,
                            false,
                            pal,
                            font,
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
) {
    parent
        .spawn((
            Button,
            Node {
                padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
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
