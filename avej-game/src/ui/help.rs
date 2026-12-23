//! [F1] 조작 도움말 모달 오버레이 (640x420, DungGeunMo 16px 고정)

use crate::core::config::UI_FONT_PATH;
use crate::core::game_state::GameState;
use crate::resources::ScreenColorMask;
use crate::ui::input::{ButtonAction, InputButton};
use crate::ui::layout::fixed_font;
use bevy::prelude::*;

/// 도움말 모달 루트 마커
#[derive(Component)]
pub struct HelpModalRoot;

pub fn help_ui_system(
    mut commands: Commands,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    query_ui: Query<Entity, With<HelpModalRoot>>,
    screen_color: Res<ScreenColorMask>,
    asset_server: Res<AssetServer>,
    mobile: Res<crate::ui::mobile::MobileLayout>,
) {
    let is_open = *state.get() == GameState::HelpModal;
    if !is_open {
        for e in query_ui.iter() {
            commands.entity(e).despawn();
        }
        return;
    }

    if keyboard.just_pressed(KeyCode::Escape) || keyboard.just_pressed(KeyCode::F1) {
        next_state.set(GameState::Exploring);
        return;
    }

    if !query_ui.is_empty() && !screen_color.is_changed() {
        return;
    }

    for e in query_ui.iter() {
        commands.entity(e).despawn();
    }

    let font = asset_server.load(UI_FONT_PATH);
    let pal = &screen_color.palette;

    if mobile.active {
        spawn_mobile_menu(&mut commands, &font, pal);
        return;
    }

    let entries = [
        ("[방향키]", "캐릭터 이동 (시야·부드러운 그림자 실시간 갱신)"),
        ("[Q] 보기", "시야 내 관찰 대상 찾기 / 순환"),
        ("[S] 찾기", "주변 조사·조작 대상 찾기 / 순환"),
        ("[W] 대화", "시야 내 인물 찾기 / 순환 (대화 중 [제시] 가능)"),
        (
            "[A] 실행",
            "포커스 실행 · 손에 든 도구(기압계/거울/청진봉) 사용",
        ),
        (
            "[Z / Shift+Z]",
            "손에 든 물건 순환 (대화 중에도 증거 교체 가능)",
        ),
        ("[I] 가방", "소지품 상세 및 능력치 열기/닫기"),
        ("[F5] 저장", "현재 위치·인벤토리·진행도 저장 ('이어 하기'용)"),
        (
            "[F9] 맵편집",
            "인게임 실시간 타일 편집 모드 ON/OFF ([F8/Ctrl+S] 저장)",
        ),
        (
            "[F10] 지도",
            "전체 지도 / 현재 위치 확대 지도(64×64) 열기 ([Tab] 전환)",
        ),
        (
            "[F2] 색조",
            "단색 CRT 색감 순환 (Cyan/Green/Vermilion/White)",
        ),
        ("[Esc] 취소", "포커스 해제 / 대화·기록물·모달 닫기"),
    ];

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
            HelpModalRoot,
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Node {
                        width: Val::Px(640.0),
                        max_width: Val::Percent(92.0),
                        border: UiRect::all(Val::Px(2.0)),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                    BackgroundColor(pal.panel_bg),
                    BorderColor::from(pal.border_bright),
                ))
                .with_children(|modal| {
                    // 헤더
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
                                Text::new("[F1] 조작 도움말 · AVEJ"),
                                fixed_font(font.clone()),
                                TextColor(pal.void_bg),
                            ));
                            hdr.spawn((
                                Text::new("[Esc / F1] 닫기"),
                                fixed_font(font.clone()),
                                TextColor(pal.void_bg),
                            ));
                        });

                    // 키 가이드 본문
                    modal
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(18.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(10.0),
                            ..default()
                        })
                        .with_children(|body| {
                            for (key_label, desc) in entries {
                                body.spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_direction: FlexDirection::Row,
                                    column_gap: Val::Px(12.0),
                                    ..default()
                                })
                                .with_children(|row| {
                                    row.spawn((
                                        Node {
                                            width: Val::Px(140.0),
                                            ..default()
                                        },
                                        Text::new(key_label),
                                        fixed_font(font.clone()),
                                        TextColor(pal.focus_accent),
                                    ));
                                    row.spawn((
                                        Text::new(desc),
                                        fixed_font(font.clone()),
                                        TextColor(pal.primary),
                                    ));
                                });
                            }
                        });

                    // 하단 저장 / 타이틀 / 닫기 버튼
                    modal
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(12.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|foot| {
                            foot.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|left_btns| {
                                left_btns
                                    .spawn((
                                        Button,
                                        Node {
                                            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                                            border: UiRect::all(Val::Px(1.0)),
                                            ..default()
                                        },
                                        BackgroundColor(pal.void_bg),
                                        BorderColor::from(pal.border),
                                        InputButton::standard(ButtonAction::QuickSave),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((
                                            Text::new("[F5] 지금 저장"),
                                            fixed_font(font.clone()),
                                            TextColor(pal.primary),
                                        ));
                                    });
                                left_btns
                                    .spawn((
                                        Button,
                                        Node {
                                            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                                            border: UiRect::all(Val::Px(1.0)),
                                            ..default()
                                        },
                                        BackgroundColor(pal.void_bg),
                                        BorderColor::from(pal.border),
                                        InputButton::standard(ButtonAction::ReturnToTitle),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((
                                            Text::new("타이틀 화면으로"),
                                            fixed_font(font.clone()),
                                            TextColor(pal.focus_accent),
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
                                    Text::new("[Esc/F1] 닫기"),
                                    fixed_font(font.clone()),
                                    TextColor(pal.primary),
                                ));
                            });
                        });
                });
        });
}

fn spawn_mobile_menu(commands: &mut Commands, font: &Handle<Font>, pal: &crate::core::theme::ThemePalette) {
    use crate::ui::mobile::spawn_button;
    commands.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0),
        height: Val::Percent(100.0), align_items: AlignItems::Center,
        justify_content: JustifyContent::Center, ..default() },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.84)), GlobalZIndex(50), HelpModalRoot))
        .with_children(|root| {
            root.spawn((Node { width: Val::Px(520.0), max_width: Val::Percent(92.0),
                flex_direction: FlexDirection::Column, padding: UiRect::all(Val::Px(8.0)),
                row_gap: Val::Px(6.0), border: UiRect::all(Val::Px(1.0)), ..default() },
                BackgroundColor(pal.panel_bg), BorderColor::from(pal.primary)))
                .with_children(|menu| {
                    menu.spawn((Text::new("메뉴 · 터치 조작"), fixed_font(font.clone()), TextColor(pal.primary)));
                    menu.spawn((Text::new("방향 패드 또는 맵의 3×3 영역을 눌러 이동 · 중앙은 정지\n손에 든 물건을 터치해서 교체 · 기록은 위아래로 밀기"),
                        fixed_font(font.clone()), TextColor(pal.text_monolog)));
                    for items in [
                        [("저장", ButtonAction::QuickSave), ("불러오기", ButtonAction::QuickLoad)],
                        [("색조 전환", ButtonAction::CycleTheme), ("타이틀", ButtonAction::ReturnToTitle)],
                    ] {
                        menu.spawn(Node { width: Val::Percent(100.0), column_gap: Val::Px(6.0), ..default() })
                            .with_children(|row| for (label, action) in items { spawn_button(row, label, action, font, pal); });
                    }
                    menu.spawn(Node { width: Val::Percent(100.0), ..default() })
                        .with_children(|row| spawn_button(row, "닫기", ButtonAction::CloseModal, font, pal));
                });
        });
}
