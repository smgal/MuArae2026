//! 시안 4-3 (서사·열람 특화형 컨텍스트 터미널) 메인 화면 레이아웃 및 테마 동기화
//! 모든 UI 텍스트는 공식 폰트 DungGeunMo.ttf 16px 고정을 준수한다.

use bevy::prelude::*;
use bevy::ui::{FlexDirection, Node, Overflow, Val};

use crate::components::FocusType;
use crate::core::config::{UI_FONT_PATH, UI_FONT_SIZE};
use crate::resources::ScreenColorMask;
use crate::ui::console::{ConsoleScrollContainer, ConsoleViewport, LogRenderState};
use crate::ui::context_dock::{ContextDockBody, ContextTab, ContextTabBtn};
use crate::ui::input::{ButtonAction, InputButton};
use crate::ui::status::{
    FocusModeBtn, FocusSummaryText, HeldItemSummaryText, HpSegment, PrimaryActionBtn,
    PrimaryActionText, StatusFooterStatsText, StatusTextHp, StatusTextName,
};

/// 맵 뷰 출력 영역 마커 (`MainCamera.viewport` 동기화 대상)
#[derive(Component)]
pub struct MapViewMarker;

/// 인게임 메인 UI 루트 마커 (`GameState::TitleScreen` 중에는 숨김)
#[derive(Component)]
pub struct GameplayUiRoot;

/// 테마 색조 전환(`[F2]`) 시 자동 갱신되는 UI 배경 역할
#[derive(Component, Clone, Copy)]
pub enum ThemedBg {
    Void,
    Panel,
    PanelAlt,
    Primary,
}

/// 테마 색조 전환(`[F2]`) 시 자동 갱신되는 UI 테두리 역할
#[derive(Component, Clone, Copy)]
pub enum ThemedBorder {
    Normal,
    Bright,
    Primary,
}

/// 테마 색조 전환(`[F2]`) 시 자동 갱신되는 UI 텍스트 역할
#[derive(Component, Clone, Copy)]
pub enum ThemedText {
    Primary,
    PrimaryMid,
    Monolog,
    Focus,
    VoidOnPrimary,
}

/// 고정 16px DungGeunMo TextFont 헬퍼
pub fn fixed_font(font: Handle<Font>) -> TextFont {
    TextFont {
        font,
        font_size: UI_FONT_SIZE,
        ..default()
    }
}

/// 시안 4-3 메인 UI 레이아웃 생성 (Startup)
pub fn setup_ui_layout_system(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    screen_color: Res<ScreenColorMask>,
    mobile: Res<crate::ui::mobile::MobileLayout>,
) {
    let font_handle: Handle<Font> = asset_server.load(UI_FONT_PATH);
    let pal = &screen_color.palette;

    // UI 전용 카메라 (order 1, Z=5000으로 월드 스프라이트와 분리)
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 5000.0),
        IsDefaultUiCamera,
    ));

    if mobile.active {
        crate::ui::mobile::spawn_gameplay(&mut commands, &font_handle, pal);
        return;
    }

    // Root Container (100% × 100%, 투명! — [L2] 맵 뷰포트가 MainCamera(order 0)로 투과되어야 함)
    // 외곽 12px 여백과 중앙 12px 구분선은 별도 void_bg 스트립으로 그려 맵 구멍만 정확히 비운다.
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Visibility::Hidden,
            GameplayUiRoot,
        ))
        .with_children(|root| {
            // 상단 12px 외곽 프레임
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(12.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(pal.void_bg),
                ThemedBg::Void,
            ));

            // 중앙 메인 행 (투명 컨테이너)
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                flex_direction: FlexDirection::Row,
                ..default()
            })
            .with_children(|middle| {
                // 좌측 12px 외곽 프레임
                middle.spawn((
                    Node {
                        width: Val::Px(12.0),
                        height: Val::Percent(100.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(pal.void_bg),
                    ThemedBg::Void,
                ));

                // ==================== LEFT COLUMN (52%): L1 + L2(투명) + L3 ====================
                middle
                    .spawn(Node {
                        flex_grow: 0.52,
                        flex_basis: Val::Px(0.0),
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|left| {
                        // [L1] 래퍼 (하단 8px 간격 포함 불투명 void_bg)
                        left.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::bottom(Val::Px(8.0)),
                                flex_shrink: 0.0,
                                ..default()
                            },
                            BackgroundColor(pal.void_bg),
                            ThemedBg::Void,
                        ))
                        .with_children(|l1_wrap| {
                            // [L1] 좌측 상단 상태·위치 바 (40px)
                            l1_wrap
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(40.0),
                                        border: UiRect::all(Val::Px(1.0)),
                                        padding: UiRect::horizontal(Val::Px(12.0)),
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::SpaceBetween,
                                        ..default()
                                    },
                                    BackgroundColor(pal.panel_bg),
                                    BorderColor::from(pal.border),
                                    ThemedBg::Panel,
                                    ThemedBorder::Normal,
                                ))
                                .with_children(|l1| {
                                    // 좌측: 카일 · 현재 위치
                                    l1.spawn((
                                        Text::new("카일 · 4구역 중앙 회랑"),
                                        fixed_font(font_handle.clone()),
                                        TextColor(pal.primary),
                                        ThemedText::Primary,
                                        StatusTextName,
                                    ));

                                    // 우측: 잔압(폐 압력) 수치 + 10칸 픽셀 게이지
                                    l1.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(10.0),
                                        ..default()
                                    })
                                    .with_children(
                                        |hp_group| {
                                            hp_group.spawn((
                                                Text::new("잔압 100%"),
                                                fixed_font(font_handle.clone()),
                                                TextColor(pal.text_monolog),
                                                ThemedText::Monolog,
                                                StatusTextHp,
                                            ));

                                            // 10-segment pixel HP bar (146 x 14)
                                            hp_group
                                                .spawn((
                                                    Node {
                                                        width: Val::Px(146.0),
                                                        height: Val::Px(14.0),
                                                        border: UiRect::all(Val::Px(1.0)),
                                                        padding: UiRect::all(Val::Px(2.0)),
                                                        column_gap: Val::Px(2.0),
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Stretch,
                                                        ..default()
                                                    },
                                                    BackgroundColor(pal.void_bg),
                                                    BorderColor::from(pal.border),
                                                    ThemedBg::Void,
                                                    ThemedBorder::Normal,
                                                ))
                                                .with_children(|bar| {
                                                    for idx in 0..10usize {
                                                        bar.spawn((
                                                            Node {
                                                                flex_grow: 1.0,
                                                                height: Val::Percent(100.0),
                                                                ..default()
                                                            },
                                                            BackgroundColor(pal.primary),
                                                            HpSegment(idx),
                                                        ));
                                                    }
                                                });
                                        },
                                    );
                                });
                        });

                        // [L2] 맵 뷰포트 (flex_grow 1.0, 투명 배경 -> MainCamera 직접 투과!)
                        left.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                flex_grow: 1.0,
                                min_height: Val::Px(240.0),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BorderColor::from(pal.border),
                            ThemedBorder::Normal,
                            MapViewMarker,
                        ));

                        // [L3] 래퍼 (상단 8px 간격 포함 불투명 void_bg)
                        left.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::top(Val::Px(8.0)),
                                flex_shrink: 0.0,
                                ..default()
                            },
                            BackgroundColor(pal.void_bg),
                            ThemedBg::Void,
                        ))
                        .with_children(|l3_wrap| {
                            // [L3] 하단 2단 포커스 · 액션 독 (98px = 42px + 56px)
                            l3_wrap
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(98.0),
                                        border: UiRect::all(Val::Px(1.0)),
                                        flex_direction: FlexDirection::Column,
                                        ..default()
                                    },
                                    BackgroundColor(pal.panel_bg),
                                    BorderColor::from(pal.border),
                                    ThemedBg::Panel,
                                    ThemedBorder::Normal,
                                ))
                                .with_children(|dock| {
                                    // [L3-1] 1행: 포커스 요약 + [◀ ▶] + [Z] 손에 든 것 (42px)
                                    dock.spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Px(42.0),
                                            border: UiRect::bottom(Val::Px(1.0)),
                                            padding: UiRect::horizontal(Val::Px(10.0)),
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::SpaceBetween,
                                            ..default()
                                        },
                                        BackgroundColor(pal.panel_bg_alt),
                                        BorderColor::from(pal.border),
                                        ThemedBg::PanelAlt,
                                        ThemedBorder::Normal,
                                    ))
                                    .with_children(|row1| {
                                        // 좌측 그룹: 포커스 대상 + ◀ ▶ 순환 버튼
                                        row1.spawn(Node {
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(10.0),
                                            ..default()
                                        })
                                        .with_children(
                                            |fgroup| {
                                                fgroup.spawn((
                                                    Text::new("> 주변 탐색 대기"),
                                                    fixed_font(font_handle.clone()),
                                                    TextColor(pal.focus_accent),
                                                    ThemedText::Focus,
                                                    FocusSummaryText,
                                                ));

                                                // < / > 버튼 묶음
                                                fgroup
                                                    .spawn(Node {
                                                        flex_direction: FlexDirection::Row,
                                                        column_gap: Val::Px(4.0),
                                                        ..default()
                                                    })
                                                    .with_children(|cyc| {
                                                        spawn_compact_btn(
                                                            cyc,
                                                            "<",
                                                            32.0,
                                                            28.0,
                                                            ButtonAction::CycleFocusPrev,
                                                            &font_handle,
                                                            pal,
                                                        );
                                                        spawn_compact_btn(
                                                            cyc,
                                                            ">",
                                                            32.0,
                                                            28.0,
                                                            ButtonAction::CycleFocusNext,
                                                            &font_handle,
                                                            pal,
                                                        );
                                                    });
                                            },
                                        );

                                        // 우측: 클릭 가능한 [Z] 손에 든 물건 요약
                                        row1.spawn((
                                            Button,
                                            Node {
                                                padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                                                border: UiRect::all(Val::Px(1.0)),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(pal.void_bg),
                                            BorderColor::from(pal.border),
                                            ThemedBg::Void,
                                            ThemedBorder::Normal,
                                            InputButton::standard(ButtonAction::CycleEquippedNext),
                                        ))
                                        .with_children(
                                            |btn| {
                                                btn.spawn((
                                                    Text::new("[Z] 손: 맨손"),
                                                    fixed_font(font_handle.clone()),
                                                    TextColor(pal.text_monolog),
                                                    ThemedText::Monolog,
                                                    HeldItemSummaryText,
                                                ));
                                            },
                                        );
                                    });

                                    // [L3-2] 2행: 최소 액션 버튼 4개 ([Q] 보기 / [S] 찾기 / [W] 대화 / [A] 주 실행)
                                    dock.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_grow: 1.0,
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(8.0),
                                        ..default()
                                    })
                                    .with_children(|row2| {
                                        let modes = [
                                            ("[Q] 보기", FocusType::Look, ButtonAction::Look),
                                            ("[S] 찾기", FocusType::Search, ButtonAction::Search),
                                            ("[W] 대화", FocusType::Talk, ButtonAction::Talk),
                                        ];
                                        for (label, ftype, action) in modes {
                                            row2.spawn((
                                                Button,
                                                Node {
                                                    width: Val::Px(104.0),
                                                    height: Val::Px(38.0),
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(pal.void_bg),
                                                BorderColor::from(pal.border),
                                                InputButton::standard(action),
                                                FocusModeBtn(ftype),
                                            ))
                                            .with_children(|btn| {
                                                btn.spawn((
                                                    Text::new(label),
                                                    fixed_font(font_handle.clone()),
                                                    TextColor(pal.primary_mid),
                                                ));
                                            });
                                        }

                                        // 단일 역상 주 실행 버튼 ([A]) — 남은 폭 전체 확보
                                        row2.spawn((
                                            Button,
                                            Node {
                                                flex_grow: 1.0,
                                                height: Val::Px(38.0),
                                                border: UiRect::all(Val::Px(2.0)),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(pal.primary),
                                            BorderColor::from(pal.primary),
                                            ThemedBg::Primary,
                                            ThemedBorder::Primary,
                                            InputButton::primary(ButtonAction::Action),
                                            PrimaryActionBtn,
                                        ))
                                        .with_children(
                                            |btn| {
                                                btn.spawn((
                                                    Text::new("[A] 주변 확인"),
                                                    fixed_font(font_handle.clone()),
                                                    TextColor(pal.void_bg),
                                                    ThemedText::VoidOnPrimary,
                                                    PrimaryActionText,
                                                ));
                                            },
                                        );
                                    });
                                });
                        });
                    });

                // 중앙 12px 열 구분선 (불투명 void_bg)
                middle.spawn((
                    Node {
                        width: Val::Px(12.0),
                        height: Val::Percent(100.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(pal.void_bg),
                    ThemedBg::Void,
                ));

                // ==================== RIGHT COLUMN (48%): R1+R2 + R3+R4 + R5 ====================
                middle
                    .spawn((
                        Node {
                            flex_grow: 0.48,
                            flex_basis: Val::Px(0.0),
                            height: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(8.0),
                            ..default()
                        },
                        BackgroundColor(pal.void_bg),
                        ThemedBg::Void,
                    ))
                    .with_children(|right| {
                        // [R1+R2] 통합 서사 로그 (관찰 · 서사 기록, flex_grow 0.60 — 시선 비중 확대)
                        right
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    flex_grow: 0.60,
                                    flex_basis: Val::Px(0.0),
                                    border: UiRect::all(Val::Px(1.0)),
                                    flex_direction: FlexDirection::Column,
                                    ..default()
                                },
                                BackgroundColor(pal.panel_bg),
                                BorderColor::from(pal.border),
                                ThemedBg::Panel,
                                ThemedBorder::Normal,
                            ))
                            .with_children(|log_panel| {
                                // [R1] 헤더 (39px + 부모 상단 1px 테두리 = 40px, 좌측 [L1] 40px와 정확히 일치)
                                log_panel
                                    .spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Px(39.0),
                                            border: UiRect::bottom(Val::Px(1.0)),
                                            padding: UiRect::horizontal(Val::Px(12.0)),
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::SpaceBetween,
                                            ..default()
                                        },
                                        BackgroundColor(pal.panel_bg_alt),
                                        BorderColor::from(pal.border),
                                        ThemedBg::PanelAlt,
                                        ThemedBorder::Normal,
                                    ))
                                    .with_children(|hdr| {
                                        hdr.spawn((
                                            Text::new("관찰 · 서사 기록"),
                                            fixed_font(font_handle.clone()),
                                            TextColor(pal.primary),
                                            ThemedText::Primary,
                                        ));
                                        hdr.spawn((
                                            Text::new("PgUp/Dn·휠"),
                                            fixed_font(font_handle.clone()),
                                            TextColor(pal.primary_mid),
                                            ThemedText::PrimaryMid,
                                        ));
                                    });

                                // [R2] 스크롤 뷰포트
                                log_panel
                                    .spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            flex_grow: 1.0,
                                            overflow: Overflow::clip(),
                                            ..default()
                                        },
                                        ConsoleViewport,
                                    ))
                                    .with_children(|vp| {
                                        vp.spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Auto,
                                                flex_direction: FlexDirection::Column,
                                                padding: UiRect::all(Val::Px(10.0)),
                                                row_gap: Val::Px(12.0),
                                                position_type: PositionType::Absolute,
                                                top: Val::Px(0.0),
                                                left: Val::Px(0.0),
                                                ..default()
                                            },
                                            ConsoleScrollContainer,
                                            LogRenderState::default(),
                                        ));
                                    });
                            });

                        // [R3+R4] 스마트 컨텍스트 독 (flex_grow 0.40 — 2열 그리드·통합 툴바로 컴팩트 최적화)
                        right
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    flex_grow: 0.40,
                                    flex_basis: Val::Px(0.0),
                                    border: UiRect::all(Val::Px(1.0)),
                                    flex_direction: FlexDirection::Column,
                                    ..default()
                                },
                                BackgroundColor(pal.panel_bg),
                                BorderColor::from(pal.border_bright),
                                ThemedBg::Panel,
                                ThemedBorder::Bright,
                            ))
                            .with_children(|ctx| {
                                // [R3] 3등분 컨텍스트 탭 헤더 (32px)
                                ctx.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(32.0),
                                        border: UiRect::bottom(Val::Px(1.0)),
                                        flex_direction: FlexDirection::Row,
                                        ..default()
                                    },
                                    BorderColor::from(pal.border),
                                    ThemedBorder::Normal,
                                ))
                                .with_children(|tabs| {
                                    let defs = [
                                        ("손에 든 것", ContextTab::HeldItems),
                                        ("키워드 대화", ContextTab::Dialogue),
                                        ("책 · 메모", ContextTab::Book),
                                    ];
                                    for (idx, (label, tab)) in defs.into_iter().enumerate() {
                                        let is_active = idx == 0;
                                        tabs.spawn((
                                            Button,
                                            Node {
                                                flex_grow: 1.0,
                                                height: Val::Percent(100.0),
                                                border: if idx > 0 {
                                                    UiRect::left(Val::Px(1.0))
                                                } else {
                                                    UiRect::ZERO
                                                },
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(if is_active {
                                                pal.primary
                                            } else {
                                                pal.panel_bg_alt
                                            }),
                                            BorderColor::from(pal.border),
                                            InputButton::standard(ButtonAction::SwitchContextTab(
                                                tab,
                                            )),
                                            ContextTabBtn(tab),
                                        ))
                                        .with_children(
                                            |b| {
                                                b.spawn((
                                                    Text::new(label),
                                                    fixed_font(font_handle.clone()),
                                                    TextColor(if is_active {
                                                        pal.void_bg
                                                    } else {
                                                        pal.primary_mid
                                                    }),
                                                ));
                                            },
                                        );
                                    }
                                });

                                // [R4] 동적 컨텍스트 본문 컨테이너
                                ctx.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_grow: 1.0,
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::SpaceBetween,
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    ContextDockBody,
                                ));
                            });

                        // [R5] 우측 유틸리티 푸터 (38px)
                        right
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(38.0),
                                    border: UiRect::all(Val::Px(1.0)),
                                    padding: UiRect::horizontal(Val::Px(8.0)),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                },
                                BackgroundColor(pal.panel_bg),
                                BorderColor::from(pal.border),
                                ThemedBg::Panel,
                                ThemedBorder::Normal,
                            ))
                            .with_children(|footer| {
                                footer
                                    .spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(6.0),
                                        ..default()
                                    })
                                    .with_children(|btns| {
                                        spawn_compact_btn(
                                            btns,
                                            "[I] 가방",
                                            96.0,
                                            28.0,
                                            ButtonAction::ToggleInventory,
                                            &font_handle,
                                            pal,
                                        );
                                        spawn_compact_btn(
                                            btns,
                                            "[F2] 색조",
                                            98.0,
                                            28.0,
                                            ButtonAction::CycleTheme,
                                            &font_handle,
                                            pal,
                                        );
                                        spawn_compact_btn(
                                            btns,
                                            "[F1] 도움",
                                            98.0,
                                            28.0,
                                            ButtonAction::ToggleHelp,
                                            &font_handle,
                                            pal,
                                        );
                                    });

                                footer.spawn((
                                    Text::new("SP 40/40 · $120"),
                                    fixed_font(font_handle.clone()),
                                    TextColor(pal.text_monolog),
                                    ThemedText::Monolog,
                                    StatusFooterStatsText,
                                ));
                            });
                    });

                // 우측 12px 외곽 프레임
                middle.spawn((
                    Node {
                        width: Val::Px(12.0),
                        height: Val::Percent(100.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(pal.void_bg),
                    ThemedBg::Void,
                ));
            });

            // 하단 12px 외곽 프레임
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(12.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(pal.void_bg),
                ThemedBg::Void,
            ));
        });
}

fn spawn_compact_btn(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    width: f32,
    height: f32,
    action: ButtonAction,
    font_handle: &Handle<Font>,
    pal: &crate::core::theme::ThemePalette,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                border: UiRect::all(Val::Px(1.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(pal.void_bg),
            BorderColor::from(pal.border),
            ThemedBg::Void,
            ThemedBorder::Normal,
            InputButton::standard(action),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label),
                fixed_font(font_handle.clone()),
                TextColor(pal.primary),
                ThemedText::Primary,
            ));
        });
}

/// `[F2]` 테마 색조 변경 시 모든 고정 UI 패널/테두리/텍스트 색상을 즉시 동기화
pub fn ui_theme_sync_system(
    screen_color: Res<ScreenColorMask>,
    mut bg_query: Query<(&ThemedBg, &mut BackgroundColor)>,
    mut border_query: Query<(&ThemedBorder, &mut BorderColor)>,
    mut text_query: Query<(&ThemedText, &mut TextColor)>,
) {
    if !screen_color.is_changed() {
        return;
    }
    let pal = &screen_color.palette;

    for (role, mut bg) in bg_query.iter_mut() {
        bg.0 = match role {
            ThemedBg::Void => pal.void_bg,
            ThemedBg::Panel => pal.panel_bg,
            ThemedBg::PanelAlt => pal.panel_bg_alt,
            ThemedBg::Primary => pal.primary,
        };
    }

    for (role, mut border) in border_query.iter_mut() {
        *border = BorderColor::from(match role {
            ThemedBorder::Normal => pal.border,
            ThemedBorder::Bright => pal.border_bright,
            ThemedBorder::Primary => pal.primary,
        });
    }

    for (role, mut tc) in text_query.iter_mut() {
        tc.0 = match role {
            ThemedText::Primary => pal.primary,
            ThemedText::PrimaryMid => pal.primary_mid,
            ThemedText::Monolog => pal.text_monolog,
            ThemedText::Focus => pal.focus_accent,
            ThemedText::VoidOnPrimary => pal.void_bg,
        };
    }
}

/// 타이틀 화면 진입/이탈 시 메인 게임 UI 가시성 동기화
pub fn sync_gameplay_ui_visibility_system(
    state: Res<State<crate::core::game_state::GameState>>,
    mut query: Query<&mut Visibility, With<GameplayUiRoot>>,
) {
    let desired = if *state.get() == crate::core::game_state::GameState::TitleScreen {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut vis in query.iter_mut() {
        if *vis != desired {
            *vis = desired;
        }
    }
}
