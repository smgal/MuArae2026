//! System Configuration Constants
//! These values are build-time configurations for the game engine and core systems.
//! They should not depend on other modules.

/// The title of the game window
pub const WINDOW_TITLE: &str = "AVEJ Game";

/// Initial window width
pub const WINDOW_WIDTH: u32 = 800;

/// Initial window height
pub const WINDOW_HEIGHT: u32 = 600;

/// Target Frame Rate (FPS)
/// This dictates the update frequency of the FixedUpdate schedule.
pub const TARGET_FPS: f32 = 60.0;

/// Fixed Time Step for Physics/Logic updates (1.0 / 60.0)
/// Guaranteed to be consistent regardless of rendering framerate.
pub const FIXED_TIMESTEP: f32 = 1.0 / TARGET_FPS;

/// Player Movement Speed (pixels per second)
/// Adjusted for 60 FPS fixed update: 120.0 / 60.0 = 2.0 pixels per tick.
pub const PLAYER_MOVE_SPEED: f32 = 120.0;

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

/// 초기 기본 테마 설정 (시스템 전역)
pub const DEFAULT_THEME: ScreenColor = ScreenColor::Green;
