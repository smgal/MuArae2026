#![allow(dead_code)]
use crate::core::config;
use bevy::prelude::*;

impl ScreenColor {
    /// config.rs에 설정된 문자열 값을 읽어 시스템 기본 테마를 반환합니다.
    pub fn from_config() -> Self {
        Self::from_str(config::DEFAULT_THEME)
    }
}

/// 표준 단색 CRT 테마 4종: Cyan(딥 사이언-그린), Green, Vermilion, White
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScreenColor {
    /// 딥 사이언-그린 (시안 4-1 표준 색감, 오르츠 일기의 '어두운 청색 계통의 단색 세계')
    #[default]
    Cyan,
    /// 8비트 클래식 녹색 모니터 (원본 g_colorMask := $0000FF00)
    Green,
    /// 앰버/주황 모니터 (원본 g_colorMask := $00F08040)
    Vermilion,
    /// 모노크롬 백색 모니터 (원본 g_colorMask := $00FFFFFF)
    White,
}

impl ScreenColor {
    /// 문자열로부터 테마 타입을 결정합니다 (config.rs 연동용)
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "cyan" => ScreenColor::Cyan,
            "green" => ScreenColor::Green,
            "vermilion" => ScreenColor::Vermilion,
            "white" => ScreenColor::White,
            _ => ScreenColor::Cyan,
        }
    }

    /// F2 모니터 색조 순환 (Cyan -> Green -> Vermilion -> White)
    pub fn next(self) -> Self {
        match self {
            ScreenColor::Cyan => ScreenColor::Green,
            ScreenColor::Green => ScreenColor::Vermilion,
            ScreenColor::Vermilion => ScreenColor::White,
            ScreenColor::White => ScreenColor::Cyan,
        }
    }

    /// UI 표기용 이름
    pub fn label(self) -> &'static str {
        match self {
            ScreenColor::Cyan => "Cyan (딥 사이언-그린)",
            ScreenColor::Green => "Green (클래식 그린)",
            ScreenColor::Vermilion => "Vermilion (앰버 주황)",
            ScreenColor::White => "White (모노크롬 백색)",
        }
    }

    /// 화면 전반적인 틴트(ScreenColorMask.color) 반환
    pub fn to_color(self) -> Color {
        self.get_palette().base_color
    }

    pub fn get_palette(self) -> ThemePalette {
        let rgb = |r: u8, g: u8, b: u8| Color::srgb_u8(r, g, b);
        let rgba = |r: u8, g: u8, b: u8, a: u8| Color::srgba_u8(r, g, b, a);

        match self {
            ScreenColor::Cyan => ThemePalette {
                base_color: rgb(0x3A, 0xF2, 0xBA),
                void_bg: rgb(0x03, 0x0A, 0x0D),
                panel_bg: rgb(0x07, 0x16, 0x1C),
                panel_bg_alt: rgb(0x0D, 0x27, 0x30),
                text_bg_color: rgb(0x07, 0x16, 0x1C),

                primary: rgb(0x3A, 0xF2, 0xBA),
                primary_mid: rgb(0x2A, 0xBC, 0x9C),
                primary_dim: rgb(0x1C, 0x82, 0x74),
                border: rgb(0x1E, 0x84, 0x78),
                border_bright: rgb(0x46, 0xF8, 0xC6),

                text_normal: rgb(0x3A, 0xF2, 0xBA),
                text_monolog: rgb(0x94, 0xE8, 0xFF),
                text_event: rgb(0x6C, 0xFF, 0xD2),
                text_help: rgb(0xFF, 0xE2, 0x6E),
                text_keyword: rgb(0xFF, 0xE2, 0x6E),

                focus_accent: rgb(0xFF, 0xE0, 0x62),
                focus_disable: rgba(0x00, 0x00, 0x00, 0x80),
                focus_look: rgba(0xFF, 0xE0, 0x62, 0xE0),
                focus_search: rgba(0x94, 0xE8, 0xFF, 0xE0),
                focus_talk: rgba(0x6C, 0xFF, 0xD2, 0xE0),
                focus_enemy: rgba(0xFF, 0x40, 0x40, 0xE0),
            },
            ScreenColor::Green => ThemePalette {
                base_color: rgb(0x00, 0xFF, 0x52),
                void_bg: rgb(0x02, 0x0A, 0x04),
                panel_bg: rgb(0x04, 0x15, 0x0A),
                panel_bg_alt: rgb(0x08, 0x24, 0x11),
                text_bg_color: rgb(0x04, 0x15, 0x0A),

                primary: rgb(0x00, 0xFF, 0x52),
                primary_mid: rgb(0x00, 0xC0, 0x3E),
                primary_dim: rgb(0x00, 0x7A, 0x2A),
                border: rgb(0x00, 0x8E, 0x32),
                border_bright: rgb(0x00, 0xFF, 0x5C),

                text_normal: rgb(0x00, 0xFF, 0x52),
                text_monolog: rgb(0x91, 0xFF, 0xC8),
                text_event: rgb(0x5A, 0xE8, 0xFF),
                text_help: rgb(0xFF, 0xE8, 0x5C),
                text_keyword: rgb(0xFF, 0xE8, 0x5C),

                focus_accent: rgb(0xF0, 0xFF, 0x52),
                focus_disable: rgba(0x00, 0x00, 0x00, 0x80),
                focus_look: rgba(0xF0, 0xFF, 0x52, 0xE0),
                focus_search: rgba(0x5A, 0xE8, 0xFF, 0xE0),
                focus_talk: rgba(0xC0, 0xFF, 0x52, 0xE0),
                focus_enemy: rgba(0xFF, 0x40, 0x40, 0xE0),
            },
            ScreenColor::Vermilion => ThemePalette {
                base_color: rgb(0xF5, 0x86, 0x44),
                void_bg: rgb(0x09, 0x03, 0x02),
                panel_bg: rgb(0x16, 0x08, 0x05),
                panel_bg_alt: rgb(0x26, 0x0F, 0x09),
                text_bg_color: rgb(0x16, 0x08, 0x05),

                primary: rgb(0xF5, 0x86, 0x44),
                primary_mid: rgb(0xC4, 0x68, 0x34),
                primary_dim: rgb(0x8A, 0x4A, 0x26),
                border: rgb(0x9C, 0x4E, 0x26),
                border_bright: rgb(0xFF, 0xA0, 0x58),

                text_normal: rgb(0xF5, 0x86, 0x44),
                text_monolog: rgb(0xFF, 0xDA, 0xAE),
                text_event: rgb(0x8E, 0xDC, 0xFF),
                text_help: rgb(0xFF, 0xE8, 0x6C),
                text_keyword: rgb(0xFF, 0xE8, 0x6C),

                focus_accent: rgb(0xFF, 0xE2, 0x5E),
                focus_disable: rgba(0x00, 0x00, 0x00, 0x80),
                focus_look: rgba(0xFF, 0xE2, 0x5E, 0xE0),
                focus_search: rgba(0x8E, 0xDC, 0xFF, 0xE0),
                focus_talk: rgba(0xD8, 0xFF, 0x80, 0xE0),
                focus_enemy: rgba(0xFF, 0x40, 0x40, 0xE0),
            },
            ScreenColor::White => ThemePalette {
                base_color: rgb(0xF0, 0xF4, 0xF2),
                void_bg: rgb(0x09, 0x0A, 0x0B),
                panel_bg: rgb(0x12, 0x14, 0x15),
                panel_bg_alt: rgb(0x1E, 0x21, 0x23),
                text_bg_color: rgb(0x12, 0x14, 0x15),

                primary: rgb(0xF0, 0xF4, 0xF2),
                primary_mid: rgb(0xAF, 0xB8, 0xB6),
                primary_dim: rgb(0x76, 0x7E, 0x7E),
                border: rgb(0x74, 0x7C, 0x7C),
                border_bright: rgb(0xF0, 0xF4, 0xF2),

                text_normal: rgb(0xF0, 0xF4, 0xF2),
                text_monolog: rgb(0xB9, 0xF8, 0xDC),
                text_event: rgb(0x96, 0xD4, 0xFF),
                text_help: rgb(0xFF, 0xEA, 0x78),
                text_keyword: rgb(0xFF, 0xEA, 0x78),

                focus_accent: rgb(0xFF, 0xF0, 0x69),
                focus_disable: rgba(0x00, 0x00, 0x00, 0x80),
                focus_look: rgba(0xFF, 0xF0, 0x69, 0xE0),
                focus_search: rgba(0x96, 0xD4, 0xFF, 0xE0),
                focus_talk: rgba(0xB9, 0xF8, 0xDC, 0xE0),
                focus_enemy: rgba(0xFF, 0x40, 0x40, 0xE0),
            },
        }
    }
}

/// 테마별 시맨틱 색상 팔레트 정의 (docs/ui-spec-main-screen.md 규격)
#[derive(Debug, Clone, Copy, Default)]
pub struct ThemePalette {
    pub base_color: Color,
    pub void_bg: Color,
    pub panel_bg: Color,
    pub panel_bg_alt: Color,
    pub text_bg_color: Color,

    pub primary: Color,
    pub primary_mid: Color,
    pub primary_dim: Color,
    pub border: Color,
    pub border_bright: Color,

    // Text Colors
    pub text_normal: Color,
    pub text_monolog: Color,
    pub text_event: Color,
    pub text_help: Color,
    pub text_keyword: Color,

    // Focus Colors (Interaction)
    pub focus_accent: Color,
    pub focus_disable: Color,
    pub focus_look: Color,
    pub focus_search: Color,
    pub focus_talk: Color,
    pub focus_enemy: Color,
}
