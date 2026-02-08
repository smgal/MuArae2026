//! 화면 전체 색조 (원본 UConfig.pas g_colorMask, TScreenColor)
//! 타일·캐릭터를 단색 틴트로 그리며, 8비트 녹색 모니터/오렌지 등 테마 지원.

use bevy::prelude::*;

// config.rs에서 정의된 ScreenColor와 DEFAULT_THEME을 가져옴
pub use crate::core::theme::ScreenColor;
pub use crate::core::theme::ThemePalette;
// use crate::core::theme::ThemePalette as _; // redundant

/// 현재 화면 색조 마스크 (타일·캐릭터 스프라이트에 곱해짐)
#[derive(Resource)]
pub struct ScreenColorMask {
    pub color: Color,
    #[allow(dead_code)]
    pub theme: ScreenColor,
    pub palette: ThemePalette,
}

impl Default for ScreenColorMask {
    fn default() -> Self {
        let theme = ScreenColor::from_config();
        let palette = theme.get_palette();
        Self {
            color: palette.base_color,
            theme,
            palette,
        }
    }
}

impl ScreenColorMask {
    #[allow(dead_code)]
    pub fn set_theme(&mut self, theme: ScreenColor) {
        self.theme = theme;
        self.palette = theme.get_palette();
        self.color = self.palette.base_color;
    }
}
