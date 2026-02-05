//! 화면 전체 색조 (원본 UConfig.pas g_colorMask, TScreenColor)
//! 타일·캐릭터를 단색 틴트로 그리며, 8비트 녹색 모니터/오렌지 등 테마 지원.

use bevy::prelude::*;

/// 원본 TScreenColor: scGreen, scWhite, scVermilion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScreenColor {
    /// 8비트 녹색 모니터 느낌 (원본 g_colorMask := $0000FF00)
    Green,
    /// 무색조 (원본 g_colorMask := $00FFFFFF)
    White,
    /// 오렌지/주황 (원본 g_colorMask := $00F08040)
    #[default]
    Vermilion,
}

impl ScreenColor {
    /// 원본 UConfig.ChangeScreenColor의 g_colorMask 값을 Bevy Color(sRGB)로 변환
    pub fn to_color(self) -> Color {
        match self {
            ScreenColor::Green => Color::srgb(0.0, 1.0, 0.0),       // $0000FF00
            ScreenColor::White => Color::srgb(1.0, 1.0, 1.0),      // $00FFFFFF
            ScreenColor::Vermilion => Color::srgb(240.0 / 255.0, 128.0 / 255.0, 64.0 / 255.0), // $00F08040
        }
    }
}

/// 현재 화면 색조 마스크 (타일·캐릭터 스프라이트에 곱해짐)
#[derive(Resource)]
pub struct ScreenColorMask {
    pub color: Color,
}

impl Default for ScreenColorMask {
    fn default() -> Self {
        Self {
            color: ScreenColor::default().to_color(),
        }
    }
}

impl ScreenColorMask {
    pub fn set_theme(&mut self, theme: ScreenColor) {
        self.color = theme.to_color();
    }
}
