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
                base_color:    to_color(0x00, 0x00, 0xFF, 0x00).with_alpha(1.0), // Mask Alpha ignored/full?
                text_bg_color: to_color(0xFF, 0x00, 0x20, 0x10),
                
                text_normal:   to_color(0xFF, 0x00, 0xFF, 0x00),
                text_monolog:  to_color(0xFF, 0x80, 0xFF, 0xBF),
                text_event:    to_color(0xFF, 0x00, 0xC0, 0xFF),
                text_help:     to_color(0xFF, 0xF0, 0x80, 0x40),
                
                focus_disable: to_color(0x80, 0x00, 0x00, 0x00),
                focus_look:    to_color(0x80, 0xFF, 0xFF, 0x00),
                focus_search:  to_color(0x80, 0x00, 0xFF, 0xFF),
                focus_talk:    to_color(0x80, 0xC0, 0xCF, 0x30),
                focus_enemy:   to_color(0x80, 0xFF, 0x00, 0x00),
            },
            ScreenColor::White => ThemePalette {
                base_color:    to_color(0x00, 0xFF, 0xFF, 0xFF).with_alpha(1.0),
                text_bg_color: to_color(0xFF, 0x18, 0x18, 0x18),
                
                text_normal:   to_color(0xFF, 0xFF, 0xFF, 0xFF),
                text_monolog:  to_color(0xFF, 0xB0, 0xFF, 0xD0),
                text_event:    to_color(0xFF, 0x80, 0xC8, 0xFF),
                text_help:     to_color(0xFF, 0xF0, 0xC0, 0x80),
                
                focus_disable: to_color(0x80, 0x00, 0x00, 0x00),
                focus_look:    to_color(0x80, 0xFF, 0xFF, 0x00),
                focus_search:  to_color(0xFF, 0x00, 0xFF, 0xFF),
                focus_talk:    to_color(0x80, 0xC0, 0xCF, 0x30),
                focus_enemy:   to_color(0x80, 0xFF, 0x00, 0x00),
            },
            ScreenColor::Vermilion => ThemePalette {
                base_color:    to_color(0x00, 0xF0, 0x80, 0x40).with_alpha(1.0),
                text_bg_color: to_color(0xFF, 0x20, 0x00, 0x10),
                
                text_normal:   to_color(0xFF, 0xF0, 0x80, 0x40),
                text_monolog:  to_color(0xFF, 0xD0, 0xFF, 0xBF),
                text_event:    to_color(0xFF, 0x80, 0xC0, 0xFF),
                text_help:     to_color(0xFF, 0x80, 0xF0, 0x40),
                
                focus_disable: to_color(0x80, 0x00, 0x00, 0x00),
                focus_look:    to_color(0xC0, 0xC0, 0xC0, 0x00),
                focus_search:  to_color(0x80, 0xA0, 0xC0, 0xB0),
                focus_talk:    to_color(0x80, 0xC0, 0xCF, 0x30),
                focus_enemy:   to_color(0x80, 0xFF, 0x00, 0x00),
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
