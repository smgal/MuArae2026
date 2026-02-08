#![allow(dead_code)]
// Unused imports removed
use bevy::prelude::*;

/// 콘솔 메시지의 한 섹션 (텍스트 + 선택적 색상)
#[derive(Debug, Clone)]
pub struct ConsoleSection {
    pub text: String,
    pub color: Option<Color>,
}

/// 콘솔 메시지 (한 줄)
#[derive(Debug, Clone)]
pub struct ConsoleMessage {
    pub sections: Vec<ConsoleSection>,
}

/// 게임 내 로그 메시지를 저장하는 리소스
#[derive(Resource)]
pub struct ConsoleLog {
    pub messages: Vec<ConsoleMessage>,
    pub scroll_offset: f32, // 픽셀 단위 스크롤 오프셋 (현재는 사용 안함)
    pub auto_scroll_delay: Option<u32>, // 새 메시지 추가 시 하단으로 이동 (프레임 딜레이)
}

impl Default for ConsoleLog {
    fn default() -> Self {
        Self {
            messages: Vec::new(),
            scroll_offset: 0.0,
            auto_scroll_delay: None,
        }
    }
}

impl ConsoleLog {
    pub fn new() -> Self {
        Self::default()
    }

    /// 기본 색상을 사용하여 메시지 추가
    pub fn add_message(&mut self, msg: String) {
        self.messages.push(ConsoleMessage {
            sections: vec![ConsoleSection {
                text: msg.clone(),
                color: None, // 시스템 기본 색상 사용
            }],
        });
        println!("[CONSOLE] {}", msg);
        self.auto_scroll_delay = Some(2); // UI 레이아웃 계산을 위해 2프레임 대기
        self.trim_messages();
    }

    /// Rich Text 메시지 추가
    pub fn add_styled_message(&mut self, sections: Vec<ConsoleSection>) {
        if sections.is_empty() {
            return;
        }

        // 콘솔 출력용 (단순 텍스트 결합)
        let combined_text: String = sections.iter().map(|s| s.text.as_str()).collect();
        println!("[CONSOLE] {}", combined_text);

        self.messages.push(ConsoleMessage { sections });
        self.auto_scroll_delay = Some(2); // UI 레이아웃 계산을 위해 2프레임 대기
        self.trim_messages();
    }

    fn trim_messages(&mut self) {
        // 최대 메시지 개수 제한 (예: 100개)
        if self.messages.len() > 100 {
            self.messages.remove(0);
        }
    }

    pub fn clear(&mut self) {
        self.messages.clear();
        self.scroll_offset = 0.0;
        self.auto_scroll_delay = None;
    }
}

/// 콘솔 UI 텍스트 마커 컴포넌트
#[allow(dead_code)]
#[derive(Component)]
pub struct ConsoleText;

/// 콘솔 UI 스크롤 컨테이너 마커
#[derive(Component)]
pub struct ConsoleScrollContainer;

/// 콘솔 UI 가시 영역(Viewport) 마커
#[derive(Component)]
pub struct ConsoleViewport;

// spawn_console_panel removed - inlined in layout.rs to avoid import issues

/// 콘솔 UI 업데이트 시스템
pub fn console_update_system(
    mut commands: Commands,
    log: Res<ConsoleLog>,
    screen_color: Res<crate::resources::screen_color::ScreenColorMask>, // 시스템 테마 색상 참조
    scroll_container_query: Query<(Entity, Option<&Children>), With<ConsoleScrollContainer>>,
    asset_server: Res<AssetServer>,
) {
    if log.is_changed() || screen_color.is_changed() {
        let font_handle = asset_server.load("fonts/NotoSansKR-Regular.ttf");
        let default_color = screen_color.palette.text_normal; // 현재 테마의 일반 텍스트 색상 사용

        for (container_entity, children_option) in scroll_container_query.iter() {
            // 기존 메시지들 제거
            if let Some(children) = children_option {
                for child in children.iter() {
                    commands.entity(child).despawn();
                }
            }

            // 메시지 다시 생성
            for message in &log.messages {
                // 한 줄(Row) 컨테이너
                commands.entity(container_entity).with_children(|parent| {
                    parent
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            height: Val::Auto,
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            margin: UiRect::bottom(Val::Px(2.0)),
                            ..default()
                        })
                        .with_children(|row| {
                            for section in &message.sections {
                                let color = section.color.unwrap_or(default_color);

                                row.spawn((
                                    Text::new(&section.text),
                                    TextFont {
                                        font: font_handle.clone(),
                                        font_size: 16.0,
                                        ..default()
                                    },
                                    TextColor(color),
                                ));
                            }
                        });
                });
            }
        }
    }
}

/// 테스트용 로그 추가 시스템 (임시)
pub fn test_log_system(
    mut log: ResMut<ConsoleLog>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    if keyboard.just_pressed(KeyCode::KeyL) {
        log.add_message(format!("Test Log Message: {:.2}", time.elapsed_secs()));
    }
}

/// 콘솔 스크롤 시스템 (PageUp/PageDown 및 클램핑 처리)
/// 콘솔 스크롤 시스템 (PageUp/PageDown 및 클램핑 처리)
pub fn console_scroll_system(
    mut container_query: Query<(&mut Node, &Children), With<ConsoleScrollContainer>>,
    node_query: Query<&ComputedNode>,
    viewport_query: Query<&ComputedNode, With<ConsoleViewport>>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    let viewport_height = viewport_query
        .iter()
        .next()
        .map(|n| n.size().y)
        .unwrap_or(0.0);

    let mut scroll_delta = 0.0;
    if keyboard.pressed(KeyCode::PageUp) {
        scroll_delta += 20.0;
    }
    if keyboard.pressed(KeyCode::PageDown) {
        scroll_delta -= 20.0;
    }

    if scroll_delta != 0.0 {
        for (mut node, children) in container_query.iter_mut() {
            // 자식 노드들의 높이 합산 (정확한 컨텐츠 높이 계산)
            let mut content_height = 10.0; // Padding Top + Bottom (5.0 * 2)
            for child in children.iter() {
                if let Ok(computed) = node_query.get(child) {
                    content_height += computed.size().y;
                    content_height += 2.0; // Margin Bottom
                }
            }

            let max_scroll = (content_height - viewport_height).max(0.0);

            // 디버깅: 높이 계산 확인
            // println!("Viewport: {}, Content: {}, MaxScroll: {}", viewport_height, content_height, max_scroll);

            let current_top = match node.top {
                Val::Px(v) => v,
                _ => 0.0,
            };

            let mut new_top = current_top + scroll_delta;

            // 클램핑: 0.0 (가장 위) ~ -max_scroll (가장 아래)
            if new_top > 0.0 {
                new_top = 0.0;
            } else if new_top < -max_scroll {
                new_top = -max_scroll;
            }

            node.top = Val::Px(new_top);
        }
    }
}

/// 자동 스크롤 시스템: 새 메시지가 오면 바닥으로 이동 (프레임 딜레이 적용)
pub fn console_auto_scroll_system(
    mut log: ResMut<ConsoleLog>,
    viewport_query: Query<&ComputedNode, With<ConsoleViewport>>,
    mut container_query: Query<(&mut Node, &Children), With<ConsoleScrollContainer>>,
    node_query: Query<&ComputedNode>,
) {
    if let Some(delay) = log.auto_scroll_delay {
        // 프레임 대기 (UI 레이아웃 계산 시간 확보)
        if delay > 0 {
            log.auto_scroll_delay = Some(delay - 1);
            return;
        }

        // 대기 완료 -> 스크롤 실행
        let viewport_height = viewport_query
            .iter()
            .next()
            .map(|n| n.size().y)
            .unwrap_or(0.0);

        for (mut node, children) in container_query.iter_mut() {
            // 자식 노드들의 높이 합산
            let mut content_height = 10.0; // Padding Top + Bottom
            for child in children.iter() {
                if let Ok(computed) = node_query.get(child) {
                    content_height += computed.size().y;
                    content_height += 2.0; // Margin Bottom
                }
            }

            let max_scroll = (content_height - viewport_height).max(0.0);

            // 새 글이 추가되면 무조건 바닥(-max_scroll)으로 이동
            node.top = Val::Px(-max_scroll);
        }
        log.auto_scroll_delay = None; // 자동 스크롤 완료 후 플래그 해제
    }
}
