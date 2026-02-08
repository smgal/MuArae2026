//! 화면 전체 색조 (원본 UConfig.pas g_colorMask, TScreenColor)
//! 타일·캐릭터를 단색 틴트로 그리며, 8비트 녹색 모니터/오렌지 등 테마 지원.

use bevy::prelude::*;

// config.rs에서 정의된 ScreenColor와 DEFAULT_THEME을 가져옴
pub use crate::core::config::ScreenColor;
use crate::core::config::DEFAULT_THEME;

/// 현재 화면 색조 마스크 (타일·캐릭터 스프라이트에 곱해짐)
#[derive(Resource)]
pub struct ScreenColorMask {
    pub color: Color,
    pub theme: ScreenColor,
}

impl Default for ScreenColorMask {
    fn default() -> Self {
        let theme = DEFAULT_THEME;
        Self {
            color: theme.to_color(),
            theme,
        }
    }
}

impl ScreenColorMask {
    pub fn set_theme(&mut self, theme: ScreenColor) {
        self.theme = theme;
        self.color = theme.to_color();
    }
}
