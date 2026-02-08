use bevy::prelude::*;
use crate::core::config;

impl ScreenColor {
    /// config.rs에 설정된 문자열 값을 읽어 시스템 기본 테마를 반환합니다.
    pub fn from_config() -> Self {
        Self::from_str(config::DEFAULT_THEME)
    }
}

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
    /// 문자열로부터 테마 타입을 결정합니다 (config.rs 연동용)
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "green" => ScreenColor::Green,
            "vermilion" => ScreenColor::Vermilion,
            "white" => ScreenColor::White,
            _ => ScreenColor::White, // 해당하지 않는 경우 White로 처리
        }
    }

    /// 원본 UConfig.ChangeScreenColor의 g_colorMask 값을 Bevy Color(sRGB)로 변환
    pub fn to_color(self) -> Color {
        self.get_palette().base_color
    }

    pub fn get_palette(self) -> ThemePalette {
        let to_color = |a: u32, r: u32, g: u32, b: u32| -> Color {
            Color::srgba(
                r as f32 / 255.0,
                g as f32 / 255.0,
                b as f32 / 255.0,
                a as f32 / 255.0,
            )
        };

        match self {
            ScreenColor::Green => ThemePalette {
                base_color:    to_color(0, 0, 255, 0).with_alpha(1.0), // Mask Alpha ignored/full?
                text_bg_color: to_color(255, 0, 32, 16),
                
                text_normal:   to_color(255, 0, 255, 0),
                text_monolog:  to_color(255, 128, 255, 191),
                text_event:    to_color(255, 0, 192, 255),
                text_help:     to_color(255, 240, 128, 64),
                
                focus_disable: to_color(128, 0, 0, 0),
                focus_look:    to_color(128, 255, 255, 0),
                focus_search:  to_color(128, 0, 255, 255),
                focus_talk:    to_color(128, 192, 207, 48),
                focus_enemy:   to_color(128, 255, 0, 0),
            },
            ScreenColor::White => ThemePalette {
                base_color:    to_color(0, 255, 255, 255).with_alpha(1.0),
                text_bg_color: to_color(255, 24, 24, 24),
                
                text_normal:   to_color(255, 255, 255, 255),
                text_monolog:  to_color(255, 176, 255, 208),
                text_event:    to_color(255, 128, 200, 255),
                text_help:     to_color(255, 240, 192, 128),
                
                focus_disable: to_color(128, 0, 0, 0),
                focus_look:    to_color(128, 255, 255, 0),
                focus_search:  to_color(128, 0, 255, 255),
                focus_talk:    to_color(128, 192, 207, 48),
                focus_enemy:   to_color(128, 255, 0, 0),
            },
            ScreenColor::Vermilion => ThemePalette {
                base_color:    to_color(0, 240, 128, 64).with_alpha(1.0),
                text_bg_color: to_color(255, 32, 0, 16),
                
                text_normal:   to_color(255, 240, 128, 64),
                text_monolog:  to_color(255, 208, 255, 191),
                text_event:    to_color(255, 128, 192, 255),
                text_help:     to_color(255, 128, 240, 64),
                
                focus_disable: to_color(128, 0, 0, 0),
                focus_look:    to_color(128, 192, 192, 0),
                focus_search:  to_color(128, 160, 192, 176),
                focus_talk:    to_color(128, 192, 207, 48),
                focus_enemy:   to_color(128, 255, 0, 0),
            },
        }
    }
}

/// 테마별 색상 팔레트 정의
#[derive(Debug, Clone, Copy, Default)]
pub struct ThemePalette {
    pub base_color: Color,      // 화면 전반적인 틴트 (ScreenColorMask.color)
    pub text_bg_color: Color,   // 텍스트 배경색 (콘솔창 배경 등)
    
    // Text Colors
    pub text_normal: Color,
    pub text_monolog: Color,
    pub text_event: Color,
    pub text_help: Color,
    
    // Focus Colors (Interaction)
    pub focus_disable: Color,
    pub focus_look: Color,
    pub focus_search: Color,
    pub focus_talk: Color,
    pub focus_enemy: Color,
}
