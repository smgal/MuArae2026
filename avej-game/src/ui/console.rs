use bevy::prelude::*;

/// 게임 내 로그 메시지를 저장하는 리소스
#[derive(Resource, Default)]
pub struct ConsoleLog {
    pub messages: Vec<String>,
}

impl ConsoleLog {
    pub fn new() -> Self {
        Self { messages: Vec::new() }
    }

    pub fn add_message(&mut self, msg: String) {
        self.messages.push(msg.clone());
        println!("[CONSOLE] {}", msg);
        // 최대 메시지 개수 제한 (예: 100개)
        if self.messages.len() > 100 {
            self.messages.remove(0);
        }
    }
}

/// 콘솔 UI 텍스트 마커 컴포넌트
#[derive(Component)]
pub struct ConsoleText;

/// 콘솔 UI 스크롤 컨테이너 마커
#[derive(Component)]
pub struct ConsoleScrollContainer;

// spawn_console_panel removed - inlined in layout.rs to avoid import issues

/// 콘솔 UI 업데이트 시스템
pub fn console_update_system(
    log: Res<ConsoleLog>,
    mut query: Query<&mut Text, With<ConsoleText>>,
) {
    if log.is_changed() {
        for mut text in query.iter_mut() {
            // 메시지를 역순(최신이 위? 아래?)으로 표시하거나
            // 여기서는 단순히 줄바꿈으로 연결
            // 최신 메시지가 아래에 오도록:
            let content = log.messages.join("\n");
            text.0 = content;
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
