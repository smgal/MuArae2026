#![allow(dead_code)]
// Unused imports removed
use bevy::prelude::*;

/// 로그 메시지 색상 타입 (테마 연동용)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogColorType {
    #[default]
    Normal,
    Monolog,
    Event,
    Help,
}

/// 콘솔 메시지의 한 섹션 (텍스트 + 선택적 색상)
#[derive(Debug, Clone)]
pub struct ConsoleSection {
    pub text: String,
    pub color_type: LogColorType,
    pub color: Option<Color>, // 명시적 색상 지정 (있으면 color_type 무시)
}

/// 콘솔 메시지 (한 줄)
#[derive(Debug, Clone)]
pub struct ConsoleMessage {
    pub sections: Vec<ConsoleSection>,
}

/// 로그 데이터 (메시지 및 스크롤 상태 공용 구조체)
#[derive(Debug, Clone)]
pub struct LogData {
    pub messages: Vec<ConsoleMessage>,
    pub scroll_offset: f32, // 픽셀 단위 스크롤 오프셋 (현재는 사용 안함)
    pub auto_scroll_delay: Option<u32>, // 새 메시지 추가 시 하단으로 이동 (프레임 딜레이)
}

impl Default for LogData {
    fn default() -> Self {
        Self {
            messages: Vec::new(),
            scroll_offset: 0.0,
            auto_scroll_delay: None,
        }
    }
}

impl LogData {
    pub fn new() -> Self {
        Self::default()
    }

    /// 기본 색상을 사용하여 메시지 추가
    pub fn add_message(&mut self, msg: String, color_type: LogColorType, auto_scroll: bool) {
        self.messages.push(ConsoleMessage {
            sections: vec![ConsoleSection {
                text: msg.clone(),
                color_type,
                color: None,
            }],
        });
        if auto_scroll {
            self.auto_scroll_delay = Some(2);
        }
        self.trim_messages();
    }

    /// Rich Text 메시지 추가
    pub fn add_styled_message(&mut self, sections: Vec<ConsoleSection>, auto_scroll: bool) {
        if sections.is_empty() {
            return;
        }
        self.messages.push(ConsoleMessage { sections });
        if auto_scroll {
            self.auto_scroll_delay = Some(2);
        }
        self.trim_messages();
    }

    fn trim_messages(&mut self) {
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

/// 게임 내 콘솔 로그 (우측, 사용자 Action 결과용)
#[derive(Resource)]
pub struct ConsoleLog(pub LogData);

impl Default for ConsoleLog {
    fn default() -> Self {
        Self(LogData::default())
    }
}

impl ConsoleLog {
    pub fn new() -> Self {
        Self::default()
    }

    /// 일반 메시지 추가 (text_normal)
    pub fn add_message(&mut self, msg: String) {
        self.0.add_message(msg, LogColorType::Normal, true);
    }

    /// 이벤트/알림 메시지 추가 (text_event)
    pub fn add_event_message(&mut self, msg: String) {
        self.0.add_message(msg, LogColorType::Event, true);
    }

    pub fn add_styled_message(&mut self, sections: Vec<ConsoleSection>) {
        self.0.add_styled_message(sections, true);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// 시스템 액션 로그 (좌측 상단, 자동 발생 이벤트용) - 자동 스크롤 없음
#[derive(Resource)]
pub struct ActionLog(pub LogData);

impl Default for ActionLog {
    fn default() -> Self {
        Self(LogData::default())
    }
}

impl ActionLog {
    /// 일반 메시지 추가
    pub fn add_message(&mut self, msg: String) {
        self.0.add_message(msg, LogColorType::Monolog, false);
    }

    /// Monolog 스타일 메시지 추가
    pub fn add_monolog_message(&mut self, msg: String) {
        self.0.add_message(msg, LogColorType::Monolog, false);
    }

    /// Help 스타일 메시지 추가
    pub fn add_help_message(&mut self, msg: String) {
        self.0.add_message(msg, LogColorType::Help, false);
    }

    pub fn clear(&mut self) {
        self.0.clear();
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

/// ActionLog UI 스크롤 컨테이너 마커
#[derive(Component)]
pub struct ActionLogScrollContainer;

/// ActionLog UI 가시 영역(Viewport) 마커
#[derive(Component)]
pub struct ActionLogViewport;

/// 콘솔 UI 업데이트 시스템 (ConsoleLog 전용)
pub fn console_update_system(
    mut commands: Commands,
    log: Res<ConsoleLog>,
    screen_color: Res<crate::resources::screen_color::ScreenColorMask>,
    scroll_container_query: Query<(Entity, Option<&Children>), With<ConsoleScrollContainer>>,
    asset_server: Res<AssetServer>,
) {
    if log.is_changed() || screen_color.is_changed() {
        update_log_ui(
            &mut commands,
            &log.0,
            &screen_color,
            &scroll_container_query,
            &asset_server,
        );
    }
}

/// 액션 로그 UI 업데이트 시스템 (ActionLog 전용)
pub fn action_log_update_system(
    mut commands: Commands,
    log: Res<ActionLog>,
    screen_color: Res<crate::resources::screen_color::ScreenColorMask>,
    scroll_container_query: Query<(Entity, Option<&Children>), With<ActionLogScrollContainer>>,
    asset_server: Res<AssetServer>,
) {
    if log.is_changed() || screen_color.is_changed() {
        update_log_ui(
            &mut commands,
            &log.0,
            &screen_color,
            &scroll_container_query,
            &asset_server,
        );
    }
}

/// 로그 UI 업데이트 공통 로직
fn update_log_ui<T: Component>(
    commands: &mut Commands,
    log_data: &LogData,
    screen_color: &crate::resources::screen_color::ScreenColorMask,
    scroll_container_query: &Query<(Entity, Option<&Children>), With<T>>,
    asset_server: &Res<AssetServer>,
) {
    let font_handle = asset_server.load("fonts/NotoSansKR-Regular.ttf");

    for (container_entity, children_option) in scroll_container_query.iter() {
        if let Some(children) = children_option {
            for child in children.iter() {
                commands.entity(child).despawn();
            }
        }

        for message in &log_data.messages {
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
                            let color = if let Some(c) = section.color {
                                c
                            } else {
                                match section.color_type {
                                    LogColorType::Normal => screen_color.palette.text_normal,
                                    LogColorType::Monolog => screen_color.palette.text_monolog,
                                    LogColorType::Event => screen_color.palette.text_event,
                                    LogColorType::Help => screen_color.palette.text_help,
                                }
                            };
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

/// 테스트용 로그 추가 시스템 (임시)
pub fn test_log_system(
    mut log: ResMut<ConsoleLog>,
    mut action_log: ResMut<ActionLog>, // ActionLog 테스트용 추가
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    if keyboard.just_pressed(KeyCode::KeyL) {
        log.add_message(format!("Console Log: {:.2}", time.elapsed_secs()));
        action_log.add_message(format!("Action Log: {:.2}", time.elapsed_secs()));
    }
}

/// 콘솔 스크롤 시스템 (PageUp/PageDown)
pub fn console_scroll_system(
    mut container_query: Query<(&mut Node, &Children), With<ConsoleScrollContainer>>,
    node_query: Query<&ComputedNode>,
    viewport_query: Query<&ComputedNode, With<ConsoleViewport>>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    handle_scroll(
        &mut container_query,
        &node_query,
        &viewport_query,
        &keyboard,
    );
}

/// 액션 로그 스크롤 시스템 (PageUp/PageDown) - 필요하다면 키 분리 가능, 현재는 공유
pub fn action_log_scroll_system(
    mut container_query: Query<(&mut Node, &Children), With<ActionLogScrollContainer>>,
    node_query: Query<&ComputedNode>,
    viewport_query: Query<&ComputedNode, With<ActionLogViewport>>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    // ActionLog는 별도 키(예: Home/End)를 쓸 수도 있지만, 마우스 오버가 없으므로 일단 PageUp/Down 공유
    // 포커스 개념이 없어서 두 창이 동시에 스크롤 될 수 있음.
    // TODO: 마우스 호버 시에만 스크롤되도록 개선 필요. 일단은 기능 구현 우선.
    handle_scroll(
        &mut container_query,
        &node_query,
        &viewport_query,
        &keyboard,
    );
}

fn handle_scroll<T: Component, U: Component>(
    container_query: &mut Query<(&mut Node, &Children), With<T>>,
    node_query: &Query<&ComputedNode>,
    viewport_query: &Query<&ComputedNode, With<U>>,
    keyboard: &Res<ButtonInput<KeyCode>>,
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
            let mut content_height = 10.0;
            for child in children.iter() {
                if let Ok(computed) = node_query.get(child) {
                    content_height += computed.size().y;
                    content_height += 2.0;
                }
            }
            let max_scroll = (content_height - viewport_height).max(0.0);
            let current_top = match node.top {
                Val::Px(v) => v,
                _ => 0.0,
            };
            let mut new_top = current_top + scroll_delta;
            if new_top > 0.0 {
                new_top = 0.0;
            } else if new_top < -max_scroll {
                new_top = -max_scroll;
            }
            node.top = Val::Px(new_top);
        }
    }
}

/// 자동 스크롤 시스템: ConsoleLog (자동 스크롤 있음)
pub fn console_auto_scroll_system(
    mut log: ResMut<ConsoleLog>,
    viewport_query: Query<&ComputedNode, With<ConsoleViewport>>,
    mut container_query: Query<(&mut Node, &Children), With<ConsoleScrollContainer>>,
    node_query: Query<&ComputedNode>,
) {
    process_auto_scroll(
        &mut log.0,
        &viewport_query,
        &mut container_query,
        &node_query,
    );
}

/// 자동 스크롤 시스템: ActionLog (기본 없음, 필요 시 수동 호출 가능)
pub fn action_log_auto_scroll_system(
    mut log: ResMut<ActionLog>,
    viewport_query: Query<&ComputedNode, With<ActionLogViewport>>,
    mut container_query: Query<(&mut Node, &Children), With<ActionLogScrollContainer>>,
    node_query: Query<&ComputedNode>,
) {
    process_auto_scroll(
        &mut log.0,
        &viewport_query,
        &mut container_query,
        &node_query,
    );
}

fn process_auto_scroll<T: Component, U: Component>(
    log_data: &mut LogData,
    viewport_query: &Query<&ComputedNode, With<U>>,
    container_query: &mut Query<(&mut Node, &Children), With<T>>,
    node_query: &Query<&ComputedNode>,
) {
    if let Some(delay) = log_data.auto_scroll_delay {
        if delay > 0 {
            log_data.auto_scroll_delay = Some(delay - 1);
            return;
        }

        let viewport_height = viewport_query
            .iter()
            .next()
            .map(|n| n.size().y)
            .unwrap_or(0.0);

        for (mut node, children) in container_query.iter_mut() {
            let mut content_height = 10.0;
            for child in children.iter() {
                if let Ok(computed) = node_query.get(child) {
                    content_height += computed.size().y;
                    content_height += 2.0;
                }
            }
            let max_scroll = (content_height - viewport_height).max(0.0);
            node.top = Val::Px(-max_scroll);
        }
        log_data.auto_scroll_delay = None;
    }
}
