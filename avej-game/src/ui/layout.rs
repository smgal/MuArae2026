use bevy::prelude::*;
use bevy::ui::{FlexDirection, Node, Overflow, Val};
// Duplicate removed
use crate::ui::console::ConsoleScrollContainer;
use crate::ui::input::{ButtonAction, InputButton};
use crate::ui::status::{StatusTextHp, StatusTextMp, StatusTextName};

use crate::core::config::{UI_BG_COLOR, UI_BORDER_COLOR};

/// 맵 뷰 출력 영역 마커
#[derive(Component)]
pub struct MapViewMarker;

/// UI 레이아웃 설정 시스템
pub fn setup_ui_layout_system(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font_handle = asset_server.load("fonts/NotoSansKR-Regular.ttf"); // Using available font

    // Hack: Place camera far away so default frustum (far=1000) doesn't see Map Sprites at Z~0-100.
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 5000.0), // Move far away (Default far is 1000, so visibility is 4000~5000)
        IsDefaultUiCamera,
    ));

    // 1. Root Container (전체 화면 - 좌우 분할)
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            ..default()
        })
        .with_children(|root| {
            // 2. Left Column ( gameplay side - 50% width )
            root.spawn(Node {
                width: Val::Percent(50.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|left_col| {
                // 2a. Action Log (Top - 20% Height)
                left_col
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(20.0),
                            border: UiRect::all(Val::Px(2.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(UI_BG_COLOR),
                        BorderColor::from(UI_BORDER_COLOR),
                        crate::ui::console::ActionLogViewport,
                    ))
                    .with_children(|log_parent| {
                        log_parent.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Auto,
                                flex_direction: FlexDirection::Column,
                                padding: UiRect::all(Val::Px(5.0)),
                                position_type: PositionType::Absolute,
                                top: Val::Px(0.0),
                                left: Val::Px(0.0),
                                ..default()
                            },
                            crate::ui::console::ActionLogScrollContainer,
                            crate::ui::console::LogRenderState::default(),
                        ));
                    });

                // 2b. Map View (Middle - 60% Height)
                left_col.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(60.0),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    Transform::default(),
                    GlobalTransform::default(),
                    BorderColor::from(UI_BORDER_COLOR),
                    MapViewMarker,
                ));

                // 2c. Status (Bottom - 20% Height)
                left_col
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(20.0),
                            border: UiRect::all(Val::Px(2.0)),
                            padding: UiRect::all(Val::Px(5.0)),
                            flex_direction: FlexDirection::Column,
                            ..default()
                        },
                        BackgroundColor(UI_BG_COLOR),
                        BorderColor::from(UI_BORDER_COLOR),
                    ))
                    .with_children(|status_parent| {
                        // Player Name
                        status_parent.spawn((
                            Text::new("Player"),
                            TextFont {
                                font: font_handle.clone(),
                                font_size: 18.0,
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 1.0, 0.0)),
                            StatusTextName,
                        ));
                        // HP
                        status_parent.spawn((
                            Text::new("HP: ---"),
                            TextFont {
                                font: font_handle.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            StatusTextHp,
                        ));
                        // MP
                        status_parent.spawn((
                            Text::new("MP: ---"),
                            TextFont {
                                font: font_handle.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            StatusTextMp,
                        ));
                    });
            });

            // 3. Right Column ( information side - 50% width )
            root.spawn(Node {
                width: Val::Percent(50.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|right_col| {
                // 3a. Console / Event Log (Top - 80% Height)
                right_col
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(80.0),
                            border: UiRect::all(Val::Px(2.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(UI_BG_COLOR),
                        BorderColor::from(UI_BORDER_COLOR),
                        crate::ui::console::ConsoleViewport,
                    ))
                    .with_children(|log_parent| {
                        log_parent.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Auto,
                                flex_direction: FlexDirection::Column,
                                padding: UiRect::all(Val::Px(5.0)),
                                position_type: PositionType::Absolute,
                                top: Val::Px(0.0),
                                left: Val::Px(0.0),
                                ..default()
                            },
                            ConsoleScrollContainer,
                            crate::ui::console::LogRenderState::default(),
                        ));
                    });

                // 3b. Input / Buttons (Bottom - 20% Height)
                right_col
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(20.0),
                            border: UiRect::all(Val::Px(2.0)),
                            padding: UiRect::all(Val::Px(5.0)),
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceEvenly,
                            ..default()
                        },
                        BackgroundColor(UI_BG_COLOR),
                        BorderColor::from(UI_BORDER_COLOR),
                    ))
                    .with_children(|input_parent| {
                        let actions = [
                            ("액션", ButtonAction::Action),
                            ("보다", ButtonAction::Look),
                            ("대화", ButtonAction::Talk),
                            ("탐색", ButtonAction::Search),
                            ("인벤", ButtonAction::Inventory),
                            ("설정", ButtonAction::System),
                        ];

                        for (label, action) in actions {
                            input_parent
                                .spawn((
                                    Button,
                                    Node {
                                        width: Val::Px(80.0),
                                        height: Val::Px(40.0),
                                        border: UiRect::all(Val::Px(1.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        margin: UiRect::all(Val::Px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
                                    BorderColor::from(Color::srgb(0.4, 0.4, 0.4)),
                                    InputButton { action },
                                ))
                                .with_children(|btn| {
                                    btn.spawn((
                                        Text::new(label),
                                        TextFont {
                                            font: font_handle.clone(),
                                            font_size: 16.0,
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                });
                        }
                    });
            });
        });
}
