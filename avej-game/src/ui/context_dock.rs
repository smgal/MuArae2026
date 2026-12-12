//! 우측 하단 스마트 컨텍스트 독 ([R3+R4]: 손에 든 것 / 대화 입력 / 책 · 메모)
//! 모든 텍스트는 DungGeunMo.ttf 16px 고정을 준수한다.

use crate::components::{Inventory, Player};
use crate::core::config::{UI_FONT_PATH, UI_FONT_SIZE};
use crate::core::game_state::GameState;
use crate::resources::{
    BookReaderState, DialogueState, EquippedItem, ItemRegistry, ScreenColorMask,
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
                pal,
                &font,
            );
        }
        ContextTab::Dialogue => {
            build_dialogue_body(&mut commands, body_entity, &dialogue, pal, &font);
        }
        ContextTab::Book => {
            build_book_body(&mut commands, body_entity, &book, pal, &font);
        }
    }

    dock.dirty = false;
}

fn build_held_items_body(
    commands: &mut Commands,
    body_entity: Entity,
    inventory: Option<&Inventory>,
    equipped: &EquippedItem,
    item_registry: &ItemRegistry,
    pal: &crate::core::theme::ThemePalette,
    font: &Handle<Font>,
) {
    commands.entity(body_entity).with_children(|parent| {
        // 상단 아이템 목록 (맨손 + 인벤토리 항목 최대 5개 표시)
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|list| {
                // 맨손 항목
                let bare_selected = equipped.index.is_none();
                spawn_equip_row(
                    list,
                    "맨손 (문 열기 / 기본 액션)",
                    bare_selected,
                    ButtonAction::SelectEquipped(None),
                    pal,
                    font,
                );

                if let Some(inv) = inventory {
                    for (idx, item) in inv.items.iter().take(5).enumerate() {
                        let name = item_registry.get_name(item.item_id);
                        let is_selected = equipped.index == Some(idx);
                        spawn_equip_row(
                            list,
                            &name,
                            is_selected,
                            ButtonAction::SelectEquipped(Some(idx)),
                            pal,
                            font,
                        );
                    }
                    if inv.items.len() > 5 {
                        list.spawn((
                            Text::new(format!(
                                "  ... 외 {}개 ([I] 가방에서 전체 확인)",
                                inv.items.len() - 5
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
                    padding: UiRect::top(Val::Px(8.0)),
                    ..default()
                },
                BorderColor::from(pal.primary_dim),
            ))
            .with_children(|hint| {
                hint.spawn((
                    Text::new("[Z] / [Shift+Z] 순환 · 포커스 없을 때 [A]로 사용"),
                    fixed_font(font.clone()),
                    TextColor(pal.primary_mid),
                ));
            });
    });
}

fn spawn_equip_row(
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
                width: Val::Percent(100.0),
                height: Val::Px(32.0),
                padding: UiRect::horizontal(Val::Px(10.0)),
                border: UiRect::all(Val::Px(if selected { 1.0 } else { 0.0 })),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BackgroundColor(if selected {
                pal.primary.with_alpha(0.18)
            } else {
                Color::NONE
            }),
            BorderColor::from(if selected { pal.primary } else { Color::NONE }),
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
                    Text::new("[손에 듦]"),
                    fixed_font(font.clone()),
                    TextColor(pal.focus_accent),
                ));
            }
        });
}

fn build_dialogue_body(
    commands: &mut Commands,
    body_entity: Entity,
    dialogue: &DialogueState,
    pal: &crate::core::theme::ThemePalette,
    font: &Handle<Font>,
) {
    commands.entity(body_entity).with_children(|parent| {
        // 상단: 대상 안내 + 클릭 가능한 키워드 칩
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(|top| {
                let header_msg = if dialogue.is_open() {
                    format!(
                        "{}에게 물어볼 키워드 (클릭 또는 직접 입력)",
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
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|chips| {
                    for kw in &dialogue.discovered_keywords {
                        let is_bye = kw == "작별";
                        chips
                            .spawn((
                                Button,
                                Node {
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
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

        // 하단: > 프롬프트 입력창 + [Enter] 질문 / [Esc] 대화종료
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|bottom| {
                // 입력창
                bottom
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(38.0),
                            padding: UiRect::horizontal(Val::Px(10.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            align_items: AlignItems::Center,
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
                            "> (NPC 앞에서 [W] -> [A]로 대화를 시작하세요)".to_string()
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

                // 하단 버튼 행
                bottom
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            border: UiRect::top(Val::Px(1.0)),
                            padding: UiRect::top(Val::Px(6.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },
                        BorderColor::from(pal.primary_dim),
                    ))
                    .with_children(|btns| {
                        spawn_dock_action_btn(
                            btns,
                            "[Enter] 질문",
                            ButtonAction::DialogueSubmit,
                            true,
                            pal,
                            font,
                        );
                        spawn_dock_action_btn(
                            btns,
                            "[Esc] 대화종료",
                            ButtonAction::DialogueClose,
                            false,
                            pal,
                            font,
                        );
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
) {
    commands.entity(body_entity).with_children(|parent| {
        // 상단: 책 제목 + 페이지 번호 + 본문
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|top| {
                // 책 헤더
                top.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        border: UiRect::bottom(Val::Px(1.0)),
                        padding: UiRect::bottom(Val::Px(6.0)),
                        ..default()
                    },
                    BorderColor::from(pal.primary_dim),
                ))
                .with_children(|hdr| {
                    hdr.spawn((
                        Text::new(format!(
                            "{}  (#{} / {})",
                            book.title,
                            book.current_page + 1,
                            book.page_count()
                        )),
                        fixed_font(font.clone()),
                        TextColor(pal.focus_accent),
                    ));
                });

                // 본문 줄 렌더링 ({키워드} 파싱 포함)
                top.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|lines| {
                    for line in book.current_lines() {
                        if line.is_empty() {
                            lines.spawn(Node {
                                height: Val::Px(8.0),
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

        // 하단: 페이지 네비게이션
        parent
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    border: UiRect::top(Val::Px(1.0)),
                    padding: UiRect::top(Val::Px(8.0)),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                BorderColor::from(pal.primary_dim),
            ))
            .with_children(|nav| {
                nav.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|lr| {
                    spawn_dock_action_btn(
                        lr,
                        "[PgUp] 이전",
                        ButtonAction::BookPrevPage,
                        false,
                        pal,
                        font,
                    );
                    spawn_dock_action_btn(
                        lr,
                        "[PgDn] 다음",
                        ButtonAction::BookNextPage,
                        true,
                        pal,
                        font,
                    );
                });
                spawn_dock_action_btn(nav, "[Esc] 닫기", ButtonAction::BookClose, false, pal, font);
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
                padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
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
