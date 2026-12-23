//! Landscape touch layout for the web build. All gameplay actions share the desktop dispatch.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::ui::{CalculatedClip, Overflow, ScrollPosition, UiGlobalTransform};

use crate::components::FocusType;
use crate::core::{game_state::GameState, theme::ThemePalette};
use crate::resources::ScreenColorMask;
use crate::ui::console::{ConsoleScrollContainer, ConsoleViewport, LogRenderState};
use crate::ui::context_dock::ContextDockBody;
use crate::ui::input::{ButtonAction, InputButton, UiActionQueue};
use crate::ui::layout::{
    fixed_font, GameplayUiRoot, MapViewMarker, ThemedBg, ThemedBorder, ThemedText,
};
use crate::ui::status::{
    FocusModeBtn, FocusSummaryText, HeldItemSummaryText, PrimaryActionBtn, PrimaryActionText,
    StatusFooterStatsText, StatusTextHp, StatusTextName,
};

#[derive(Resource, Default, Clone, Copy)]
pub struct MobileLayout {
    pub active: bool,
}

impl MobileLayout {
    pub fn detect() -> Self {
        #[cfg(target_arch = "wasm32")]
        if let Some(window) = web_sys::window() {
            let query = window.location().search().unwrap_or_default();
            let forced = query
                .trim_start_matches('?')
                .split('&')
                .any(|s| s == "mobile=1");
            let touch_screen = window
                .match_media("(pointer: coarse)")
                .ok()
                .flatten()
                .is_some_and(|media| media.matches());
            return Self {
                active: forced || touch_screen,
            };
        }
        Self::default()
    }
}

#[derive(Resource, Default)]
pub struct MobileInput {
    pub movement: Vec2,
    pub log_scroll: f32,
    pub title_choice: Option<usize>,
}

#[derive(Component)]
pub(crate) struct MovementPad;

#[derive(Component)]
pub(crate) struct PadCell(Vec2);

#[derive(Component)]
pub(crate) struct ExploreOnly;

#[derive(Component)]
pub(crate) struct MobileContext;

#[derive(Component)]
pub(crate) struct MobileLog;

#[derive(Component)]
pub(crate) struct MobileReadingRow;

#[derive(Component)]
pub(crate) struct MobileRight;

#[derive(Component)]
pub(crate) struct MobileRail;

#[derive(Component)]
pub(crate) struct MobileHeld;

/// Scrollable Bevy UI content that accepts finger drags independently of action taps.
#[derive(Component)]
pub struct MobileScroll;

fn panel() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        min_width: Val::Px(0.0),
        min_height: Val::Px(0.0),
        border: UiRect::all(Val::Px(1.0)),
        ..default()
    }
}

fn text_label(label: &str, font: &Handle<Font>, color: Color) -> (Text, TextFont, TextColor) {
    (Text::new(label), fixed_font(font.clone()), TextColor(color))
}

fn button_node() -> Node {
    Node {
        flex_grow: 1.0,
        flex_basis: Val::Px(0.0),
        min_width: Val::Px(0.0),
        min_height: Val::Px(48.0),
        padding: UiRect::horizontal(Val::Px(4.0)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border: UiRect::all(Val::Px(1.0)),
        overflow: Overflow::clip(),
        ..default()
    }
}

pub fn spawn_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    action: ButtonAction,
    font: &Handle<Font>,
    pal: &ThemePalette,
) {
    parent
        .spawn((
            Button,
            button_node(),
            InputButton::standard(action),
            BackgroundColor(pal.void_bg),
            BorderColor::from(pal.border),
            ThemedBg::Void,
            ThemedBorder::Normal,
        ))
        .with_child((text_label(label, font, pal.primary), ThemedText::Primary));
}

fn row() -> Node {
    Node {
        width: Val::Percent(100.0),
        flex_direction: FlexDirection::Row,
        column_gap: Val::Px(4.0),
        flex_shrink: 0.0,
        ..default()
    }
}

pub fn spawn_gameplay(commands: &mut Commands, font: &Handle<Font>, pal: &ThemePalette) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(4.0)),
                row_gap: Val::Px(4.0),
                ..default()
            },
            GameplayUiRoot,
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    height: Val::Px(30.0),
                    width: Val::Percent(100.0),
                    flex_shrink: 0.0,
                    padding: UiRect::horizontal(Val::Px(6.0)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(8.0),
                    border: UiRect::all(Val::Px(1.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(pal.panel_bg),
                BorderColor::from(pal.border),
                ThemedBg::Panel,
                ThemedBorder::Normal,
            ))
            .with_children(|status| {
                status.spawn((
                    text_label("현재 위치", font, pal.primary),
                    ThemedText::Primary,
                    StatusTextName,
                ));
                status.spawn((
                    text_label("신경 100%", font, pal.text_monolog),
                    ThemedText::Monolog,
                    StatusTextHp,
                ));
                status.spawn((
                    text_label("", font, pal.text_monolog),
                    ThemedText::Monolog,
                    StatusFooterStatsText,
                ));
            });

            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(4.0),
                ..default()
            })
            .with_children(|body| {
                body.spawn((
                    Node {
                        width: Val::Px(144.0),
                        flex_shrink: 0.0,
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    },
                    ExploreOnly,
                    MobileRail,
                    BackgroundColor(pal.void_bg),
                    ThemedBg::Void,
                ))
                .with_children(|left| {
                    left.spawn(row()).with_children(|utility| {
                        spawn_button(utility, "가방", ButtonAction::ToggleInventory, font, pal);
                        spawn_button(utility, "지도", ButtonAction::ToggleMap, font, pal);
                    });
                    left.spawn((
                        Node {
                            width: Val::Px(144.0),
                            height: Val::Px(144.0),
                            flex_shrink: 0.0,
                            align_self: AlignSelf::Center,
                            flex_direction: FlexDirection::Column,
                            ..default()
                        },
                        MovementPad,
                    ))
                    .with_children(|pad| {
                        let labels = [["↖", "↑", "↗"], ["←", "·", "→"], ["↙", "↓", "↘"]];
                        for (y, labels) in labels.iter().enumerate() {
                            pad.spawn(Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0 / 3.0),
                                ..default()
                            })
                            .with_children(|line| {
                                for (x, label) in labels.iter().enumerate() {
                                    let direction = Vec2::new(x as f32 - 1.0, 1.0 - y as f32);
                                    line.spawn((
                                        Node {
                                            width: Val::Percent(100.0 / 3.0),
                                            height: Val::Percent(100.0),
                                            border: UiRect::all(Val::Px(1.0)),
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            ..default()
                                        },
                                        BackgroundColor(pal.void_bg),
                                        BorderColor::from(pal.border),
                                        ThemedBorder::Normal,
                                        PadCell(direction),
                                    ))
                                    .with_child((
                                        text_label(label, font, pal.primary),
                                        ThemedText::Primary,
                                    ));
                                }
                            });
                        }
                    });
                    left.spawn(row()).with_children(|utility| {
                        spawn_button(utility, "취소", ButtonAction::ClearFocus, font, pal);
                        spawn_button(utility, "메뉴", ButtonAction::ToggleHelp, font, pal);
                    });
                });

                body.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        min_width: Val::Px(0.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    MapViewMarker,
                    ExploreOnly,
                    BorderColor::from(pal.border),
                    ThemedBorder::Normal,
                ));

                body.spawn((
                    Node {
                        width: Val::Percent(44.0),
                        flex_shrink: 0.0,
                        min_width: Val::Px(0.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        ..default()
                    },
                    MobileRight,
                    BackgroundColor(pal.void_bg),
                    ThemedBg::Void,
                ))
                .with_children(|right| {
                    right
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                min_height: Val::Px(0.0),
                                flex_direction: FlexDirection::Column,
                                column_gap: Val::Px(4.0),
                                ..default()
                            },
                            MobileReadingRow,
                        ))
                        .with_children(|reading| {
                            reading
                                .spawn((
                                    Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        ..panel()
                                    },
                                    MobileLog,
                                    BackgroundColor(pal.panel_bg),
                                    BorderColor::from(pal.border),
                                    ThemedBg::Panel,
                                    ThemedBorder::Normal,
                                ))
                                .with_children(|log| {
                                    log.spawn((
                                        Node {
                                            height: Val::Px(25.0),
                                            flex_shrink: 0.0,
                                            padding: UiRect::horizontal(Val::Px(5.0)),
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                        BackgroundColor(pal.panel_bg_alt),
                                        ThemedBg::PanelAlt,
                                    ))
                                    .with_child((
                                        text_label("관찰 · 서사 기록", font, pal.primary),
                                        ThemedText::Primary,
                                    ));
                                    log.spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            flex_grow: 1.0,
                                            min_height: Val::Px(0.0),
                                            overflow: Overflow::clip(),
                                            ..default()
                                        },
                                        ConsoleViewport,
                                    ))
                                    .with_child((
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Auto,
                                            position_type: PositionType::Absolute,
                                            top: Val::Px(0.0),
                                            left: Val::Px(0.0),
                                            flex_direction: FlexDirection::Column,
                                            padding: UiRect::all(Val::Px(6.0)),
                                            row_gap: Val::Px(6.0),
                                            ..default()
                                        },
                                        ConsoleScrollContainer,
                                        LogRenderState::default(),
                                    ));
                                });
                            reading.spawn((
                                Node {
                                    display: Display::None,
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    padding: UiRect::all(Val::Px(6.0)),
                                    overflow: Overflow::scroll_y(),
                                    ..panel()
                                },
                                MobileContext,
                                MobileScroll,
                                ScrollPosition::default(),
                                ContextDockBody,
                                BackgroundColor(pal.panel_bg),
                                BorderColor::from(pal.border),
                                ThemedBg::Panel,
                                ThemedBorder::Normal,
                            ));
                        });

                    right
                        .spawn((
                            Node {
                                height: Val::Px(22.0),
                                width: Val::Percent(100.0),
                                flex_shrink: 0.0,
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            ExploreOnly,
                        ))
                        .with_child((
                            text_label("주변 탐색", font, pal.focus_accent),
                            ThemedText::Focus,
                            FocusSummaryText,
                        ));
                    right.spawn((row(), ExploreOnly)).with_children(|modes| {
                        for (label, mode, action) in [
                            ("보기", FocusType::Look, ButtonAction::Look),
                            ("찾기", FocusType::Search, ButtonAction::Search),
                            ("대화", FocusType::Talk, ButtonAction::Talk),
                        ] {
                            modes
                                .spawn((
                                    Button,
                                    button_node(),
                                    InputButton::standard(action),
                                    FocusModeBtn(mode),
                                    BackgroundColor(pal.void_bg),
                                    BorderColor::from(pal.border),
                                ))
                                .with_child(text_label(label, font, pal.primary));
                        }
                    });
                    right.spawn(row()).with_children(|actions| {
                        actions
                            .spawn((
                                Button,
                                button_node(),
                                MobileHeld,
                                InputButton::standard(ButtonAction::CycleEquippedNext),
                                BackgroundColor(pal.void_bg),
                                BorderColor::from(pal.border),
                                ThemedBorder::Normal,
                            ))
                            .with_child((
                                text_label("손: 맨손", font, pal.text_monolog),
                                ThemedText::Monolog,
                                HeldItemSummaryText,
                            ));
                        actions
                            .spawn((
                                Button,
                                button_node(),
                                InputButton::primary(ButtonAction::Action),
                                PrimaryActionBtn,
                                BackgroundColor(pal.primary),
                                BorderColor::from(pal.primary),
                                ThemedBorder::Primary,
                            ))
                            .with_child((
                                text_label("실행", font, pal.void_bg),
                                ThemedText::VoidOnPrimary,
                                PrimaryActionText,
                            ));
                    });
                });
            });
        });
}

pub fn update_layout(
    mobile: Res<MobileLayout>,
    state: Res<State<GameState>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut queries: ParamSet<(
        Query<&mut Node, With<ExploreOnly>>,
        Query<&mut Node, With<MobileContext>>,
        Query<&mut Node, With<MobileLog>>,
        Query<&mut Node, With<MobileReadingRow>>,
        Query<&mut Node, With<MobileRight>>,
        Query<&mut Node, With<MobileRail>>,
        Query<&mut Node, With<MovementPad>>,
        Query<&mut Node, With<MobileHeld>>,
    )>,
    mut scroll: Query<&mut ScrollPosition, With<MobileContext>>,
    input: Res<MobileInput>,
    screen_color: Res<ScreenColorMask>,
    mut cells: Query<(&PadCell, &mut BackgroundColor)>,
) {
    if !mobile.active {
        return;
    }
    if let Ok(window) = windows.single() {
        let pad_size = (window.height() - 146.0)
            .clamp(96.0, 144.0)
            .min(if window.width() < 720.0 { 120.0 } else { 144.0 });
        for mut node in &mut queries.p5() {
            node.width = Val::Px(pad_size);
        }
        for mut node in &mut queries.p6() {
            node.width = Val::Px(pad_size);
            node.height = Val::Px(pad_size);
        }
    }
    let pal = &screen_color.palette;
    for (cell, mut color) in &mut cells {
        color.0 = if cell.0 != Vec2::ZERO && cell.0 == input.movement {
            pal.primary.with_alpha(0.35)
        } else {
            pal.void_bg
        };
    }
    if !state.is_changed() {
        return;
    }
    let reading = matches!(state.get(), GameState::Dialogue | GameState::BookReader);
    for mut node in &mut queries.p0() {
        node.display = if reading {
            Display::None
        } else {
            Display::Flex
        };
    }
    for mut node in &mut queries.p1() {
        node.display = if reading {
            Display::Flex
        } else {
            Display::None
        };
    }
    for mut node in &mut queries.p2() {
        node.display = if *state.get() == GameState::BookReader {
            Display::None
        } else {
            Display::Flex
        };
    }
    for mut node in &mut queries.p3() {
        node.flex_direction = if reading {
            FlexDirection::Row
        } else {
            FlexDirection::Column
        };
    }
    for mut node in &mut queries.p4() {
        node.width = Val::Percent(if reading { 100.0 } else { 44.0 });
    }
    for mut node in &mut queries.p7() {
        node.display = if *state.get() == GameState::BookReader {
            Display::None
        } else {
            Display::Flex
        };
    }
    for mut pos in &mut scroll {
        pos.0 = Vec2::ZERO;
    }
}

#[derive(Clone, PartialEq, Eq)]
enum TapTarget {
    Action(ButtonAction),
    Title(usize),
}

#[derive(Clone, Copy)]
enum ScrollTarget {
    Log,
    Panel(Entity),
}

struct Finger {
    start: Vec2,
    last: Vec2,
    moved: bool,
    tap: Option<TapTarget>,
    scroll: Option<ScrollTarget>,
}

#[derive(Default)]
pub struct TouchTracking {
    fingers: HashMap<u64, Finger>,
    movement_touch: Option<(u64, Entity)>,
    mouse_region: Option<Entity>,
}

fn pad_direction(point: Vec2, center: Vec2, size: Vec2) -> Vec2 {
    let delta = (point - center) / size.max(Vec2::ONE) * 2.0;
    if delta.length() < 0.23 {
        return Vec2::ZERO;
    }
    // Eight sectors with equal angles; Y is inverted between screen and world space.
    let angle = (-delta.y).atan2(delta.x);
    let sector = (angle / std::f32::consts::FRAC_PI_4).round();
    let radians = sector * std::f32::consts::FRAC_PI_4;
    Vec2::new(radians.cos().round(), radians.sin().round())
}

/// The map has nine equal rectangular zones, regardless of the viewport aspect ratio.
/// The middle zone and points outside the map stop movement.
fn map_direction(point: Vec2, center: Vec2, size: Vec2) -> Vec2 {
    if size.x <= 0.0 || size.y <= 0.0 {
        return Vec2::ZERO;
    }
    let normalized = (point - center) / size + Vec2::splat(0.5);
    if normalized.min_element() < 0.0 || normalized.max_element() > 1.0 {
        return Vec2::ZERO;
    }
    let cell = (normalized * 3.0)
        .floor()
        .clamp(Vec2::ZERO, Vec2::splat(2.0));
    Vec2::new(cell.x - 1.0, 1.0 - cell.y)
}

fn hit(
    node: &ComputedNode,
    transform: &UiGlobalTransform,
    visible: &InheritedVisibility,
    clip: Option<&CalculatedClip>,
    point: Vec2,
    floor: u32,
) -> bool {
    visible.get()
        && node.stack_index() >= floor
        && !node.is_empty()
        && clip.is_none_or(|clip| clip.clip.contains(point))
        && node.contains_point(*transform, point)
}

/// Finger ownership is retained from touch down to release. Dragging a log never activates a keyword.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn handle_touch_input(
    mobile: Res<MobileLayout>,
    state: Res<State<GameState>>,
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    overlay: Res<crate::ui::map_overlay::MapOverlayState>,
    movement_regions: Query<
        (
            Entity,
            &ComputedNode,
            &UiGlobalTransform,
            &InheritedVisibility,
            Option<&CalculatedClip>,
            Has<MapViewMarker>,
        ),
        Or<(With<MovementPad>, With<MapViewMarker>)>,
    >,
    buttons: Query<
        (
            &ComputedNode,
            &UiGlobalTransform,
            &InheritedVisibility,
            Option<&CalculatedClip>,
            Option<&InputButton>,
            Option<&crate::ui::title::TitleMenuButton>,
        ),
        Or<(With<InputButton>, With<crate::ui::title::TitleMenuButton>)>,
    >,
    modal_roots: Query<
        (&ComputedNode, &InheritedVisibility),
        Or<(
            With<crate::ui::help::HelpModalRoot>,
            With<crate::ui::inventory::InventoryUiRoot>,
            With<crate::ui::map_overlay::MapOverlayRoot>,
            With<crate::ui::title::TitleScreenRoot>,
        )>,
    >,
    scroll_nodes: Query<
        (
            Entity,
            &ComputedNode,
            &UiGlobalTransform,
            &InheritedVisibility,
            Option<&CalculatedClip>,
            Has<ConsoleViewport>,
        ),
        Or<(With<MobileScroll>, With<ConsoleViewport>)>,
    >,
    mut scroll_positions: Query<&mut ScrollPosition, With<MobileScroll>>,
    mut tracking: Local<TouchTracking>,
    mut input: ResMut<MobileInput>,
    mut queue: ResMut<UiActionQueue>,
) {
    input.movement = Vec2::ZERO;
    if !mobile.active {
        return;
    }
    let Ok(window) = window.single() else {
        return;
    };
    if !window.focused {
        *tracking = TouchTracking::default();
        return;
    }
    let scale = window.scale_factor();
    let floor = modal_roots
        .iter()
        .filter(|(_, vis)| vis.get())
        .map(|(node, _)| node.stack_index())
        .max()
        .unwrap_or(0);
    let movement_enabled = *state.get() == GameState::Exploring && !overlay.open;
    if !movement_enabled {
        tracking.movement_touch = None;
        tracking.mouse_region = None;
    }
    if tracking
        .movement_touch
        .is_some_and(|(id, _)| touches.get_pressed(id).is_none())
    {
        tracking.movement_touch = None;
    }
    let find_movement_region = |position: Vec2| {
        if !movement_enabled {
            return None;
        }
        movement_regions
            .iter()
            .filter(|(_, node, transform, vis, clip, _)| {
                hit(node, transform, vis, *clip, position * scale, floor)
            })
            .max_by_key(|(_, node, ..)| node.stack_index())
            .map(|(entity, ..)| entity)
    };
    let movement_direction = |region: Entity, position: Vec2| {
        let (_, node, transform, vis, clip, is_map) = movement_regions.get(region).ok()?;
        if !movement_enabled || !vis.get() || node.is_empty() || node.stack_index() < floor {
            return None;
        }
        let point = position * scale;
        if is_map {
            if !hit(node, transform, vis, clip, point, floor) {
                return Some(Vec2::ZERO);
            }
            Some(map_direction(point, transform.translation, node.size()))
        } else {
            Some(pad_direction(point, transform.translation, node.size()))
        }
    };
    let find_button = |position: Vec2| {
        buttons
            .iter()
            .filter(|(node, transform, vis, clip, _, _)| {
                hit(node, transform, vis, *clip, position * scale, floor)
            })
            .max_by_key(|(node, ..)| node.stack_index())
            .and_then(|(_, _, _, _, action, title)| {
                action
                    .map(|button| TapTarget::Action(button.action.clone()))
                    .or_else(|| title.map(|button| TapTarget::Title(button.0)))
            })
    };
    for touch in touches.iter_just_pressed() {
        let point = touch.position();
        if let Some(region) = find_movement_region(point) {
            // Keep the original movement finger while a second finger uses the action controls.
            if tracking.movement_touch.is_none() {
                tracking.movement_touch = Some((touch.id(), region));
            }
            continue;
        }
        let scroll = scroll_nodes
            .iter()
            .filter(|(_, node, transform, vis, clip, _)| {
                hit(node, transform, vis, *clip, point * scale, floor)
            })
            .max_by_key(|(_, node, ..)| node.stack_index())
            .map(|(entity, _, _, _, _, log)| {
                if log {
                    ScrollTarget::Log
                } else {
                    ScrollTarget::Panel(entity)
                }
            });
        tracking.fingers.insert(
            touch.id(),
            Finger {
                start: point,
                last: point,
                moved: false,
                tap: find_button(point),
                scroll,
            },
        );
    }
    for touch in touches.iter() {
        if let Some(finger) = tracking.fingers.get_mut(&touch.id()) {
            let point = touch.position();
            if point.distance(finger.start) > 8.0 {
                finger.moved = true;
            }
            if finger.moved {
                let delta = point.y - finger.last.y;
                match finger.scroll {
                    Some(ScrollTarget::Log) => input.log_scroll += delta,
                    Some(ScrollTarget::Panel(entity)) => {
                        if let Ok(mut pos) = scroll_positions.get_mut(entity) {
                            pos.y = (pos.y - delta).max(0.0);
                        }
                    }
                    None => {}
                }
            }
            finger.last = point;
        }
    }
    for touch in touches.iter_just_released() {
        if let Some(finger) = tracking.fingers.remove(&touch.id()) {
            if !finger.moved
                && touch.position().distance(finger.start) <= 8.0
                && finger.tap == find_button(touch.position())
            {
                match finger.tap {
                    Some(TapTarget::Action(action)) => queue.actions.push(action),
                    Some(TapTarget::Title(choice)) => input.title_choice = Some(choice),
                    None => {}
                }
            }
        }
    }
    for touch in touches.iter_just_canceled() {
        tracking.fingers.remove(&touch.id());
    }
    tracking
        .fingers
        .retain(|id, _| touches.get_pressed(*id).is_some());
    if !movement_enabled {
        return;
    }
    let mouse_point = window.cursor_position();
    if !mouse.pressed(MouseButton::Left) || touches.iter().next().is_some() {
        tracking.mouse_region = None;
    } else if mouse.just_pressed(MouseButton::Left) {
        tracking.mouse_region = mouse_point.and_then(find_movement_region);
    }
    if let Some((id, region)) = tracking.movement_touch {
        if let Some(direction) = touches
            .get_pressed(id)
            .and_then(|touch| movement_direction(region, touch.position()))
        {
            input.movement = direction;
        } else {
            tracking.movement_touch = None;
        }
    } else if let Some(region) = tracking.mouse_region {
        if let Some(direction) = mouse_point.and_then(|point| movement_direction(region, point)) {
            input.movement = direction;
        } else {
            tracking.mouse_region = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_has_a_dead_zone_and_eight_directions() {
        let size = Vec2::splat(144.0);
        assert_eq!(
            pad_direction(Vec2::new(5.0, 5.0), Vec2::ZERO, size),
            Vec2::ZERO
        );
        assert_eq!(
            pad_direction(Vec2::new(60.0, -5.0), Vec2::ZERO, size),
            Vec2::X
        );
        assert_eq!(
            pad_direction(Vec2::new(-40.0, -40.0), Vec2::ZERO, size),
            Vec2::new(-1.0, 1.0)
        );
        assert_eq!(
            pad_direction(Vec2::new(0.0, 90.0), Vec2::ZERO, size),
            Vec2::NEG_Y
        );
    }

    #[test]
    fn rectangular_map_has_nine_equal_zones_and_stops_outside() {
        let center = Vec2::new(400.0, 200.0);
        let size = Vec2::new(300.0, 180.0);
        for y in 0..3 {
            for x in 0..3 {
                let point = center + Vec2::new((x as f32 - 1.0) * 100.0, (y as f32 - 1.0) * 60.0);
                assert_eq!(
                    map_direction(point, center, size),
                    Vec2::new(x as f32 - 1.0, 1.0 - y as f32)
                );
            }
        }
        assert_eq!(
            map_direction(center + Vec2::new(49.0, -29.0), center, size),
            Vec2::ZERO
        );
        assert_eq!(
            map_direction(center + Vec2::new(51.0, -29.0), center, size),
            Vec2::X
        );
        assert_eq!(
            map_direction(center + Vec2::new(151.0, 0.0), center, size),
            Vec2::ZERO
        );
    }

    #[test]
    fn map_finger_moves_drags_stops_and_leaves_action_finger_independent() {
        use bevy::input::touch::{TouchInput, TouchPhase};
        use bevy::window::{PrimaryWindow, WindowResolution};

        let mut app = App::new();
        app.add_plugins((bevy::input::InputPlugin, bevy::state::app::StatesPlugin))
            .insert_state(GameState::Exploring)
            .insert_resource(MobileLayout { active: true })
            .init_resource::<MobileInput>()
            .init_resource::<UiActionQueue>()
            .init_resource::<crate::ui::map_overlay::MapOverlayState>()
            .add_systems(
                PreUpdate,
                handle_touch_input.after(bevy::input::InputSystems),
            );

        let window = app
            .world_mut()
            .spawn((
                Window {
                    focused: true,
                    resolution: WindowResolution::new(1200, 800).with_scale_factor_override(2.0),
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        app.world_mut().spawn((
            MapViewMarker,
            ComputedNode {
                size: Vec2::new(600.0, 480.0),
                ..default()
            },
            UiGlobalTransform::from_xy(600.0, 300.0),
            InheritedVisibility::VISIBLE,
        ));
        app.world_mut().spawn((
            InputButton::standard(ButtonAction::Action),
            ComputedNode {
                size: Vec2::splat(96.0),
                ..default()
            },
            UiGlobalTransform::from_xy(1040.0, 320.0),
            InheritedVisibility::VISIBLE,
        ));

        let touch = |app: &mut App, id, phase, position| {
            app.world_mut().write_message(TouchInput {
                id,
                phase,
                position,
                window,
                force: None,
            });
            app.update();
            app.world().resource::<MobileInput>().movement
        };

        assert_eq!(
            touch(&mut app, 1, TouchPhase::Started, Vec2::new(180.0, 50.0)),
            Vec2::new(-1.0, 1.0)
        );
        assert_eq!(
            touch(&mut app, 1, TouchPhase::Moved, Vec2::new(300.0, 150.0)),
            Vec2::ZERO
        );
        assert_eq!(
            touch(&mut app, 1, TouchPhase::Moved, Vec2::new(440.0, 260.0)),
            Vec2::new(1.0, -1.0)
        );
        assert_eq!(
            touch(&mut app, 1, TouchPhase::Moved, Vec2::new(470.0, 260.0)),
            Vec2::ZERO
        );
        assert_eq!(
            touch(&mut app, 1, TouchPhase::Moved, Vec2::new(300.0, 50.0)),
            Vec2::Y
        );

        assert_eq!(
            touch(&mut app, 2, TouchPhase::Started, Vec2::new(520.0, 160.0)),
            Vec2::Y
        );
        assert_eq!(
            touch(&mut app, 2, TouchPhase::Ended, Vec2::new(520.0, 160.0)),
            Vec2::Y
        );
        assert_eq!(
            app.world().resource::<UiActionQueue>().actions,
            vec![ButtonAction::Action]
        );

        app.world_mut()
            .resource_mut::<crate::ui::map_overlay::MapOverlayState>()
            .open = true;
        app.update();
        assert_eq!(app.world().resource::<MobileInput>().movement, Vec2::ZERO);
        app.world_mut()
            .resource_mut::<crate::ui::map_overlay::MapOverlayState>()
            .open = false;
        app.update();
        assert_eq!(app.world().resource::<MobileInput>().movement, Vec2::ZERO);

        assert_eq!(
            touch(&mut app, 1, TouchPhase::Ended, Vec2::new(300.0, 50.0)),
            Vec2::ZERO
        );
        assert_eq!(
            touch(&mut app, 3, TouchPhase::Started, Vec2::new(440.0, 260.0)),
            Vec2::new(1.0, -1.0)
        );
        assert_eq!(
            touch(&mut app, 3, TouchPhase::Canceled, Vec2::new(440.0, 260.0)),
            Vec2::ZERO
        );
    }
}
