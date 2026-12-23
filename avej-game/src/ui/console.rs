#![allow(dead_code)]
//! 통합 서사·관찰·대화 로그 ([R1+R2] 관찰 · 서사 기록)
//! 기존 맵 스크립트 호환성을 위해 `ConsoleLog`와 `ActionLog` API를 유지하되,
//! 단일 `UnifiedLog` 스트림으로 통합해 좌측 3px 시맨틱 컬러 바 + `{키워드}` 하이라이트로 렌더링한다.

use crate::core::config::{UI_FONT_PATH, UI_FONT_SIZE};
use crate::core::game_state::GameState;
use crate::resources::{DialogueState, ScreenColorMask};
use crate::ui::input::{ButtonAction, InputButton};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

/// 로그 메시지 색상 타입 (테마 연동용)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogColorType {
    #[default]
    Normal,
    Monolog,
    Event,
    Help,
    Keyword,
}

/// 콘솔 메시지의 한 섹션 (텍스트 + 선택적 색상)
#[derive(Debug, Clone)]
pub struct ConsoleSection {
    pub text: String,
    pub color_type: LogColorType,
    pub color: Option<Color>,
    pub is_keyword: bool,
}

/// 콘솔 메시지 (한 줄)
#[derive(Debug, Clone)]
pub struct ConsoleMessage {
    pub sections: Vec<ConsoleSection>,
    pub bar_type: LogColorType,
}

/// 로그 데이터 (메시지 및 스크롤 상태 공용 구조체)
#[derive(Debug, Clone, Default)]
pub struct LogData {
    pub messages: Vec<ConsoleMessage>,
    pub scroll_offset: f32,
    pub auto_scroll_delay: Option<u32>,
    pub total_pushed: u64,
}

impl LogData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_message(&mut self, msg: String, color_type: LogColorType, auto_scroll: bool) {
        self.messages.push(ConsoleMessage {
            sections: vec![ConsoleSection {
                text: msg,
                color_type,
                color: None,
                is_keyword: false,
            }],
            bar_type: color_type,
        });
        self.total_pushed += 1;
        if auto_scroll {
            self.auto_scroll_delay = Some(2);
        }
        self.trim_messages();
    }

    pub fn add_styled_message(&mut self, sections: Vec<ConsoleSection>, auto_scroll: bool) {
        if sections.is_empty() {
            return;
        }
        let bar_type = sections[0].color_type;
        self.messages.push(ConsoleMessage { sections, bar_type });
        self.total_pushed += 1;
        if auto_scroll {
            self.auto_scroll_delay = Some(2);
        }
        self.trim_messages();
    }

    fn trim_messages(&mut self) {
        while self.messages.len() > 100 {
            self.messages.remove(0);
        }
    }

    pub fn clear(&mut self) {
        self.messages.clear();
        self.scroll_offset = 0.0;
        self.auto_scroll_delay = None;
    }
}

/// 사용자 액션·대화 결과 로그 (맵 스크립트 호환용)
#[derive(Resource, Default)]
pub struct ConsoleLog(pub LogData);

impl ConsoleLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_message(&mut self, msg: String) {
        self.0.add_message(msg, LogColorType::Normal, true);
    }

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

/// 독백·진입 이벤트·도움말 로그 (맵 스크립트 호환용)
#[derive(Resource, Default)]
pub struct ActionLog(pub LogData);

impl ActionLog {
    pub fn add_message(&mut self, msg: String) {
        self.0.add_message(msg, LogColorType::Monolog, false);
    }

    pub fn add_monolog_message(&mut self, msg: String) {
        self.0.add_message(msg, LogColorType::Monolog, false);
    }

    pub fn add_help_message(&mut self, msg: String) {
        self.0.add_message(msg, LogColorType::Help, false);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// 시안 4-3 단일 통합 서사 로그 ([R1+R2])
#[derive(Resource, Default)]
pub struct UnifiedLog {
    pub data: LogData,
    pub last_console_total: u64,
    pub last_action_total: u64,
}

/// 로그 컨테이너의 증분 렌더링 진행 상태
#[derive(Component, Default)]
pub struct LogRenderState {
    pub last_total: u64,
}

/// 통합 로그 스크롤 컨테이너 마커
#[derive(Component)]
pub struct ConsoleScrollContainer;

/// 통합 로그 가시 영역(Viewport) 마커
#[derive(Component)]
pub struct ConsoleViewport;

/// `{키워드}` 패턴을 파싱하여 섹션 리스트로 분리하고 발견된 키워드를 반환
pub fn parse_keyword_sections(
    text: &str,
    base_type: LogColorType,
    explicit_color: Option<Color>,
) -> (Vec<ConsoleSection>, Vec<String>) {
    let mut sections = Vec::new();
    let mut found_keywords = Vec::new();
    let mut rest = text;

    while let Some(open) = rest.find('{') {
        let before = &rest[..open];
        if !before.is_empty() {
            sections.push(ConsoleSection {
                text: before.to_string(),
                color_type: base_type,
                color: explicit_color,
                is_keyword: false,
            });
        }
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find('}') {
            let kw = &after_open[..close];
            if !kw.is_empty() {
                found_keywords.push(kw.to_string());
                sections.push(ConsoleSection {
                    text: kw.to_string(),
                    color_type: LogColorType::Keyword,
                    color: None,
                    is_keyword: true,
                });
            }
            rest = &after_open[close + 1..];
        } else {
            sections.push(ConsoleSection {
                text: rest[open..].to_string(),
                color_type: base_type,
                color: explicit_color,
                is_keyword: false,
            });
            rest = "";
            break;
        }
    }

    if !rest.is_empty() {
        sections.push(ConsoleSection {
            text: rest.to_string(),
            color_type: base_type,
            color: explicit_color,
            is_keyword: false,
        });
    }

    (sections, found_keywords)
}

/// ActionLog + ConsoleLog -> UnifiedLog 병합 및 `{키워드}` 자동 수집 시스템
pub fn sync_unified_log_system(
    action_log: Res<ActionLog>,
    console_log: Res<ConsoleLog>,
    mut unified: ResMut<UnifiedLog>,
    mut dialogue: ResMut<DialogueState>,
) {
    // 1. ActionLog 신규 항목 병합
    if action_log.0.total_pushed > unified.last_action_total {
        let new_count = (action_log.0.total_pushed - unified.last_action_total)
            .min(action_log.0.messages.len() as u64) as usize;
        let start = action_log.0.messages.len().saturating_sub(new_count);
        for msg in &action_log.0.messages[start..] {
            push_parsed_message(&mut unified.data, msg, &mut dialogue);
        }
        unified.last_action_total = action_log.0.total_pushed;
    }

    // 2. ConsoleLog 신규 항목 병합
    if console_log.0.total_pushed > unified.last_console_total {
        let new_count = (console_log.0.total_pushed - unified.last_console_total)
            .min(console_log.0.messages.len() as u64) as usize;
        let start = console_log.0.messages.len().saturating_sub(new_count);
        for msg in &console_log.0.messages[start..] {
            push_parsed_message(&mut unified.data, msg, &mut dialogue);
        }
        unified.last_console_total = console_log.0.total_pushed;
    }
}

fn push_parsed_message(target: &mut LogData, msg: &ConsoleMessage, dialogue: &mut DialogueState) {
    // 빈 줄은 구분 여백으로 유지
    if msg.sections.iter().all(|s| s.text.trim().is_empty()) {
        target.add_message(" ".to_string(), msg.bar_type, true);
        return;
    }

    let mut out_sections = Vec::new();
    for sec in &msg.sections {
        let (parsed, kws) = parse_keyword_sections(&sec.text, sec.color_type, sec.color);
        for kw in kws {
            dialogue.discover_keyword(&kw);
        }
        out_sections.extend(parsed);
    }

    if !out_sections.is_empty() {
        target.messages.push(ConsoleMessage {
            sections: out_sections,
            bar_type: msg.bar_type,
        });
        target.total_pushed += 1;
        target.auto_scroll_delay = Some(3);
        target.trim_messages();
    }
}

/// 통합 로그 UI 렌더링 시스템 (증분 추가 + 색조 변경 시 전체 재구축)
pub fn console_update_system(
    mut commands: Commands,
    unified: Res<UnifiedLog>,
    screen_color: Res<ScreenColorMask>,
    mut scroll_container_query: Query<
        (Entity, Option<&Children>, &mut LogRenderState),
        With<ConsoleScrollContainer>,
    >,
    asset_server: Res<AssetServer>,
) {
    if !unified.is_changed() && !screen_color.is_changed() {
        return;
    }

    let font_handle = asset_server.load(UI_FONT_PATH);
    let force_rebuild = screen_color.is_changed();
    let log_data = &unified.data;

    for (container_entity, children_option, mut render_state) in scroll_container_query.iter_mut() {
        let prev_children = children_option.map(|c| c.iter().count()).unwrap_or(0);
        let new_count = (log_data.total_pushed - render_state.last_total)
            .min(log_data.messages.len() as u64) as usize;

        if force_rebuild {
            if let Some(children) = children_option {
                for child in children.iter() {
                    commands.entity(child).despawn();
                }
            }
            for message in &log_data.messages {
                spawn_unified_message_row(
                    &mut commands,
                    container_entity,
                    message,
                    &screen_color,
                    &font_handle,
                );
            }
        } else if new_count > 0 {
            let start = log_data.messages.len().saturating_sub(new_count);
            for message in &log_data.messages[start..] {
                spawn_unified_message_row(
                    &mut commands,
                    container_entity,
                    message,
                    &screen_color,
                    &font_handle,
                );
            }
            let excess = (prev_children + new_count).saturating_sub(log_data.messages.len());
            if excess > 0 {
                if let Some(children) = children_option {
                    for child in children.iter().take(excess) {
                        commands.entity(child).despawn();
                    }
                }
            }
        }

        render_state.last_total = log_data.total_pushed;
    }
}

/// 통합 로그 1행 스폰 (좌측 3px 시맨틱 컬러 바 + 16px DungGeunMo + `{키워드}` 배지)
fn spawn_unified_message_row(
    commands: &mut Commands,
    container_entity: Entity,
    message: &ConsoleMessage,
    screen_color: &ScreenColorMask,
    font_handle: &Handle<Font>,
) {
    let pal = &screen_color.palette;
    let is_blank = message.sections.iter().all(|s| s.text.trim().is_empty());

    let bar_color = if is_blank {
        Color::NONE
    } else {
        match message.bar_type {
            LogColorType::Normal => pal.primary,
            LogColorType::Monolog => pal.text_monolog,
            LogColorType::Event => pal.text_event,
            LogColorType::Help | LogColorType::Keyword => pal.focus_accent,
        }
    };

    commands.entity(container_entity).with_children(|parent| {
        parent
            .spawn(Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(if is_blank { 8.0 } else { 20.0 }),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Stretch,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|row| {
                // 좌측 3px 시맨틱 컬러 바
                row.spawn((
                    Node {
                        width: Val::Px(3.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(bar_color),
                ));

                // 텍스트 섹션 래퍼 (문단 내 줄바꿈은 3px, 문단 사이는 컨테이너 row_gap 12px로 구분)
                row.spawn(Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: Val::Px(3.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|text_wrap| {
                    for section in &message.sections {
                        let color = section.color.unwrap_or(match section.color_type {
                            LogColorType::Normal => pal.text_normal,
                            LogColorType::Monolog => pal.text_monolog,
                            LogColorType::Event => pal.text_event,
                            LogColorType::Help => pal.text_help,
                            LogColorType::Keyword => pal.text_keyword,
                        });

                        if section.is_keyword {
                            text_wrap
                                .spawn((
                                    Button,
                                    Node {
                                        padding: UiRect::horizontal(Val::Px(3.0)),
                                        margin: UiRect::horizontal(Val::Px(2.0)),
                                        border: UiRect::bottom(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(pal.text_keyword.with_alpha(0.18)),
                                    BorderColor::from(pal.text_keyword),
                                    InputButton::standard(ButtonAction::DialogueKeyword(
                                        section.text.clone(),
                                    )),
                                ))
                                .with_children(|kw| {
                                    kw.spawn((
                                        Text::new(&section.text),
                                        TextFont {
                                            font: font_handle.clone(),
                                            font_size: UI_FONT_SIZE,
                                            ..default()
                                        },
                                        TextColor(pal.text_keyword),
                                    ));
                                });
                        } else if message.sections.len() > 1 {
                            // 키워드 배지가 섞인 줄은 단어 단위로 분할해 자연스럽게 줄바꿈되도록 한다
                            for word in section.text.split_inclusive(' ') {
                                text_wrap.spawn((
                                    Text::new(word),
                                    TextFont {
                                        font: font_handle.clone(),
                                        font_size: UI_FONT_SIZE,
                                        ..default()
                                    },
                                    TextColor(color),
                                ));
                            }
                        } else {
                            text_wrap.spawn((
                                Text::new(&section.text),
                                TextFont {
                                    font: font_handle.clone(),
                                    font_size: UI_FONT_SIZE,
                                    ..default()
                                },
                                TextColor(color),
                            ));
                        }
                    }
                });
            });
    });
}

/// 물리 픽셀 크기를 `inverse_scale_factor`로 논리 픽셀(`Val::Px`)로 변환해 최대 스크롤 거리를 계산한다.
fn compute_max_scroll_logical(content_node: &ComputedNode, viewport_node: &ComputedNode) -> f32 {
    let content_h = content_node.size().y * content_node.inverse_scale_factor();
    let viewport_h = viewport_node.size().y * viewport_node.inverse_scale_factor();
    (content_h - viewport_h).max(0.0)
}

/// 통합 로그 스크롤 시스템 (PageUp/PageDown + 마우스 휠)
pub fn console_scroll_system(
    state: Res<State<GameState>>,
    mut container_query: Query<(&mut Node, &ComputedNode), With<ConsoleScrollContainer>>,
    viewport_query: Query<&ComputedNode, (With<ConsoleViewport>, Without<ConsoleScrollContainer>)>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut wheel_reader: MessageReader<MouseWheel>,
    mut mobile: ResMut<crate::ui::mobile::MobileInput>,
) {
    let mut scroll_delta = std::mem::take(&mut mobile.log_scroll);

    // BookReader에서는 PageUp/PageDown을 책 페이지 넘기기에 양보
    if *state.get() != GameState::BookReader {
        if keyboard.pressed(KeyCode::PageUp) {
            scroll_delta += 18.0;
        }
        if keyboard.pressed(KeyCode::PageDown) {
            scroll_delta -= 18.0;
        }
    }

    for ev in wheel_reader.read() {
        let step = match ev.unit {
            MouseScrollUnit::Line => ev.y * 28.0,
            MouseScrollUnit::Pixel => ev.y,
        };
        scroll_delta += step;
    }

    if scroll_delta == 0.0 {
        return;
    }

    let Some(viewport_computed) = viewport_query.iter().next() else {
        return;
    };

    for (mut node, container_computed) in container_query.iter_mut() {
        let max_scroll = compute_max_scroll_logical(container_computed, viewport_computed);
        let current_top = match node.top {
            Val::Px(v) => v,
            _ => 0.0,
        };
        let new_top = (current_top + scroll_delta).clamp(-max_scroll, 0.0);
        node.top = Val::Px(new_top);
    }
}

/// 통합 로그 자동 스크롤 시스템
pub fn console_auto_scroll_system(
    mut unified: ResMut<UnifiedLog>,
    viewport_query: Query<&ComputedNode, (With<ConsoleViewport>, Without<ConsoleScrollContainer>)>,
    mut container_query: Query<(&mut Node, &ComputedNode), With<ConsoleScrollContainer>>,
) {
    if let Some(delay) = unified.data.auto_scroll_delay {
        if delay > 0 {
            unified.data.auto_scroll_delay = Some(delay - 1);
            return;
        }

        let Some(viewport_computed) = viewport_query.iter().next() else {
            unified.data.auto_scroll_delay = None;
            return;
        };

        for (mut node, container_computed) in container_query.iter_mut() {
            let max_scroll = compute_max_scroll_logical(container_computed, viewport_computed);
            node.top = Val::Px(-max_scroll);
        }
        unified.data.auto_scroll_delay = None;
    }
}
