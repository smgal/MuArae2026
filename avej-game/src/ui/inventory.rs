//! [I] 가방 (인벤토리 & 능력치) 모달 오버레이 (740x440, DungGeunMo 16px 고정)

use crate::components::{Inventory, Player, PlayerAbility, PlayerParameter};
use crate::core::config::UI_FONT_PATH;
use crate::core::game_state::GameState;
use crate::resources::{EquippedItem, ItemRegistry, ScreenColorMask};
use crate::ui::input::{ButtonAction, InputButton};
use crate::ui::layout::fixed_font;
use bevy::prelude::*;

/// 인벤토리 모달 루트 마커
#[derive(Component)]
pub struct InventoryUiRoot;

#[derive(Component)]
pub(crate) struct InventoryList;

/// 인벤토리 모달 내부 선택 커서 상태
#[derive(Resource, Default)]
pub struct InventoryModalState {
    pub selected_index: usize,
    pub dirty: bool,
}

/// 인벤토리 모달 키보드 네비게이션 및 실시간 렌더링 동기화 시스템
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn inventory_ui_system(
    mut commands: Commands,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut modal_state: ResMut<InventoryModalState>,
    mut equipped: ResMut<EquippedItem>,
    query_ui: Query<Entity, With<InventoryUiRoot>>,
    player_query: Query<(&Player, Ref<Inventory>, &PlayerAbility, &PlayerParameter), With<Player>>,
    item_registry: Res<ItemRegistry>,
    screen_color: Res<ScreenColorMask>,
    asset_server: Res<AssetServer>,
    mobile: Res<crate::ui::mobile::MobileLayout>,
    list_scroll: Query<&bevy::ui::ScrollPosition, With<InventoryList>>,
) {
    let is_modal_open = *state.get() == GameState::InventoryModal;

    if !is_modal_open {
        // 모달이 닫혔으면 기존 엔티티 정리
        for entity in query_ui.iter() {
            commands.entity(entity).despawn();
        }
        return;
    }

    let player_data = player_query.iter().next();
    let item_count = player_data
        .as_ref()
        .map(|(_, inv, _, _)| inv.items.len())
        .unwrap_or(0);

    // 커서 범위 보정
    if item_count == 0 {
        modal_state.selected_index = 0;
    } else if modal_state.selected_index >= item_count {
        modal_state.selected_index = item_count - 1;
    }

    // 키보드 조작 (↑↓ 이동, A/Enter 손에 들기, Esc/I 닫기)
    if keyboard.just_pressed(KeyCode::Escape) || keyboard.just_pressed(KeyCode::KeyI) {
        next_state.set(GameState::Exploring);
        return;
    }

    if item_count > 0 {
        if keyboard.just_pressed(KeyCode::ArrowUp) {
            modal_state.selected_index = if modal_state.selected_index == 0 {
                item_count - 1
            } else {
                modal_state.selected_index - 1
            };
            modal_state.dirty = true;
        } else if keyboard.just_pressed(KeyCode::ArrowDown) {
            modal_state.selected_index = (modal_state.selected_index + 1) % item_count;
            modal_state.dirty = true;
        } else if keyboard.just_pressed(KeyCode::Enter) || keyboard.just_pressed(KeyCode::KeyA) {
            equipped.index = Some(modal_state.selected_index);
            next_state.set(GameState::Exploring);
            return;
        }
    }

    let inv_changed = player_data
        .as_ref()
        .map(|(_, inv, _, _)| inv.is_changed())
        .unwrap_or(false);
    let ui_missing = query_ui.is_empty();

    if !ui_missing
        && !modal_state.dirty
        && !inv_changed
        && !screen_color.is_changed()
        && !equipped.is_changed()
    {
        return;
    }

    // 기존 모달 제거 후 최신 상태로 재구성
    for entity in query_ui.iter() {
        commands.entity(entity).despawn();
    }

    let font = asset_server.load(UI_FONT_PATH);
    let pal = &screen_color.palette;

    let scroll = if mobile.active { list_scroll.iter().next().map_or(Vec2::ZERO, |pos| pos.0) } else { Vec2::ZERO };
    spawn_inventory_modal(
        &mut commands,
        player_data.map(|(p, inv, ab, pr)| (p, inv.into_inner(), ab, pr)),
        &item_registry,
        &equipped,
        modal_state.selected_index,
        pal,
        &font,
        mobile.active,
        scroll,
    );
    modal_state.dirty = false;
}

fn spawn_inventory_modal(
    commands: &mut Commands,
    player_data: Option<(&Player, &Inventory, &PlayerAbility, &PlayerParameter)>,
    item_registry: &ItemRegistry,
    equipped: &EquippedItem,
    selected_idx: usize,
    pal: &crate::core::theme::ThemePalette,
    font: &Handle<Font>,
    mobile: bool,
    scroll: Vec2,
) {
    // 반투명 흑색 백드롭 (전체 화면 덮음)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.68)),
            GlobalZIndex(50),
            InventoryUiRoot,
        ))
        .with_children(|backdrop| {
            // 중앙 모달 박스 (740 x 440)
            backdrop
                .spawn((
                    Node {
                        width: Val::Px(740.0),
                        height: if mobile { Val::Percent(96.0) } else { Val::Px(440.0) },
                        max_width: Val::Percent(94.0),
                        max_height: Val::Percent(if mobile { 96.0 } else { 90.0 }),
                        border: UiRect::all(Val::Px(2.0)),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                    BackgroundColor(pal.panel_bg),
                    BorderColor::from(pal.border_bright),
                ))
                .with_children(|modal| {
                    // 모달 헤더 (역상 38px)
                    modal
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(38.0),
                                padding: UiRect::horizontal(Val::Px(14.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                ..default()
                            },
                            BackgroundColor(pal.primary),
                        ))
                        .with_children(|hdr| {
                            hdr.spawn((
                                Text::new("[I] 가방 · 소지품 및 능력치"),
                                fixed_font(font.clone()),
                                TextColor(pal.void_bg),
                            ));
                            hdr.spawn((
                                Text::new("[Esc / I] 닫기"),
                                fixed_font(font.clone()),
                                TextColor(pal.void_bg),
                            ));
                        });

                    // 중앙 2단 본문
                    modal
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_grow: 1.0,
                            min_height: Val::Px(0.0),
                            padding: UiRect::all(Val::Px(if mobile { 4.0 } else { 14.0 })),
                            column_gap: Val::Px(if mobile { 4.0 } else { 14.0 }),
                            flex_direction: FlexDirection::Row,
                            ..default()
                        })
                        .with_children(|body| {
                            // 좌측: 아이템 목록
                            body.spawn((
                                Node {
                                    width: Val::Percent(50.0),
                                    height: Val::Percent(100.0),
                                    border: UiRect::all(Val::Px(1.0)),
                                    padding: UiRect::all(Val::Px(if mobile { 4.0 } else { 10.0 })),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(6.0),
                                    overflow: if mobile { Overflow::scroll_y() } else { Overflow::clip() },
                                    ..default()
                                },
                                BackgroundColor(pal.void_bg),
                                BorderColor::from(pal.border),
                                crate::ui::mobile::MobileScroll,
                                InventoryList,
                                bevy::ui::ScrollPosition(scroll),
                            ))
                            .with_children(|list| {
                                if let Some((_, inv, _, _)) = player_data {
                                    if inv.items.is_empty() {
                                        list.spawn((
                                            Text::new("소지품이 비어 있습니다."),
                                            fixed_font(font.clone()),
                                            TextColor(pal.primary_mid),
                                        ));
                                    } else {
                                        for (idx, item) in inv.items.iter().enumerate() {
                                            let is_sel = idx == selected_idx;
                                            let is_eq = equipped.index == Some(idx);
                                            let name = item_registry.get_name(item.item_id);
                                            let prefix = if is_sel {
                                                "> "
                                            } else if is_eq {
                                                "* "
                                            } else {
                                                "  "
                                            };

                                            list.spawn((
                                                Button,
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    height: Val::Px(if mobile { 48.0 } else { 32.0 }),
                                                    flex_shrink: if mobile { 0.0 } else { 1.0 },
                                                    padding: UiRect::horizontal(Val::Px(8.0)),
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    justify_content: JustifyContent::SpaceBetween,
                                                    ..default()
                                                },
                                                BackgroundColor(if is_sel {
                                                    pal.primary
                                                } else {
                                                    Color::NONE
                                                }),
                                                InputButton::standard(
                                                    ButtonAction::InventorySelect(idx),
                                                ),
                                            ))
                                            .with_children(|row| {
                                                row.spawn((
                                                    Text::new(format!("{}{}", prefix, name)),
                                                    fixed_font(font.clone()),
                                                    TextColor(if is_sel {
                                                        pal.void_bg
                                                    } else if is_eq {
                                                        pal.focus_accent
                                                    } else {
                                                        pal.primary
                                                    }),
                                                ));
                                                if is_eq {
                                                    row.spawn((
                                                        Text::new("[장착]"),
                                                        fixed_font(font.clone()),
                                                        TextColor(if is_sel {
                                                            pal.void_bg
                                                        } else {
                                                            pal.focus_accent
                                                        }),
                                                    ));
                                                }
                                            });
                                        }
                                    }
                                }
                            });

                            // 우측: 상단 아이템 상세 + 하단 능력치
                            body.spawn(Node {
                                width: Val::Percent(50.0),
                                height: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(if mobile { 4.0 } else { 10.0 }),
                                ..default()
                            })
                            .with_children(|right| {
                                // 우측 상단: 선택 아이템 상세
                                right
                                    .spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            flex_grow: 0.62,
                                            border: UiRect::all(Val::Px(1.0)),
                                            padding: UiRect::all(Val::Px(if mobile { 4.0 } else { 12.0 })),
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(8.0),
                                            ..default()
                                        },
                                        BackgroundColor(pal.void_bg),
                                        BorderColor::from(pal.border),
                                    ))
                                    .with_children(|det| {
                                        let sel_item = player_data
                                            .and_then(|(_, inv, _, _)| inv.items.get(selected_idx));
                                        if let Some(item) = sel_item {
                                            let info = item_registry.get_info(item.item_id);
                                            let name = item_registry.get_name(item.item_id);
                                            let category =
                                                info.map(|i| i.category.as_str()).unwrap_or("일반");
                                            let desc = item_registry.get_description(item.item_id);

                                            det.spawn((
                                                Text::new(name),
                                                fixed_font(font.clone()),
                                                TextColor(pal.focus_accent),
                                            ));
                                            det.spawn((
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    height: Val::Px(1.0),
                                                    ..default()
                                                },
                                                BackgroundColor(pal.primary_dim),
                                            ));
                                            det.spawn((
                                                Text::new(format!("분류: {}", category)),
                                                fixed_font(font.clone()),
                                                TextColor(pal.text_monolog),
                                            ));
                                            det.spawn((
                                                Text::new(desc),
                                                fixed_font(font.clone()),
                                                TextColor(pal.primary),
                                            ));
                                        } else {
                                            det.spawn((
                                                Text::new("선택된 소지품이 없습니다."),
                                                fixed_font(font.clone()),
                                                TextColor(pal.primary_mid),
                                            ));
                                        }
                                    });

                                // 우측 하단: 캐릭터 전체 능력치 (STR/INT/DEX/CHA/LCK/$)
                                right
                                    .spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            flex_grow: 0.38,
                                            border: UiRect::all(Val::Px(1.0)),
                                            padding: UiRect::all(Val::Px(if mobile { 4.0 } else { 12.0 })),
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(6.0),
                                            ..default()
                                        },
                                        BackgroundColor(pal.panel_bg_alt),
                                        BorderColor::from(pal.border),
                                    ))
                                    .with_children(|stat| {
                                        if let Some((player, _, ab, pr)) = player_data {
                                            stat.spawn((
                                                Text::new(format!("능력치 · {}", player.name)),
                                                fixed_font(font.clone()),
                                                TextColor(pal.primary),
                                            ));
                                            stat.spawn((
                                                Text::new(format!(
                                                    "STR {:>2}   INT {:>2}   DEX {:>2}",
                                                    ab.strength, ab.intelligence, ab.dexterity
                                                )),
                                                fixed_font(font.clone()),
                                                TextColor(pal.text_monolog),
                                            ));
                                            stat.spawn((
                                                Text::new(format!(
                                                    "CHA {:>2}   LCK {:>2}   $ {:>4}",
                                                    ab.charisma, ab.luck, pr.gold
                                                )),
                                                fixed_font(font.clone()),
                                                TextColor(pal.text_monolog),
                                            ));
                                        }
                                    });
                            });
                        });

                    // 하단 액션 푸터 (52px)
                    modal
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(52.0),
                            padding: UiRect::horizontal(Val::Px(14.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        })
                        .with_children(|foot| {
                            foot.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(10.0),
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|left_btns| {
                                if !mobile { left_btns.spawn((
                                    Text::new("[↑↓] 항목 이동"),
                                    fixed_font(font.clone()),
                                    TextColor(pal.primary_mid),
                                )); }
                                left_btns
                                    .spawn((
                                        Button,
                                        Node {
                                            padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                            border: UiRect::all(Val::Px(1.0)),
                                            ..default()
                                        },
                                        BackgroundColor(pal.primary),
                                        BorderColor::from(pal.primary),
                                        InputButton::primary(ButtonAction::InventoryEquipSelected),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((
                                            Text::new("[A/Enter] 손에 들기"),
                                            fixed_font(font.clone()),
                                            TextColor(pal.void_bg),
                                        ));
                                    });
                            });

                            foot.spawn((
                                Button,
                                Node {
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(pal.void_bg),
                                BorderColor::from(pal.border),
                                InputButton::standard(ButtonAction::CloseModal),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("[Esc/I] 닫기"),
                                    fixed_font(font.clone()),
                                    TextColor(pal.primary),
                                ));
                            });
                        });
                });
        });
}
