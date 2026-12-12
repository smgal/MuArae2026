//! System Configuration Constants
//! These values are build-time configurations for the game engine and core systems.
//! They should not depend on other modules.

/// The title of the game window
pub const WINDOW_TITLE: &str = "AVEJ // MuArae";

/// Initial window width (Concept 4-3 standard 16:9 layout; responsive down to 800x600)
pub const WINDOW_WIDTH: u32 = 1280;

/// Initial window height
pub const WINDOW_HEIGHT: u32 = 720;

/// Minimum window dimensions
pub const WINDOW_MIN_WIDTH: f32 = 800.0;
pub const WINDOW_MIN_HEIGHT: f32 = 600.0;

/// Tile Width (pixels) - Original BLOCK_W_SIZE
pub const TILE_WIDTH: f32 = 28.0;

/// Tile Height (pixels) - Original BLOCK_H_SIZE
pub const TILE_HEIGHT: f32 = 32.0;

/// Target Frame Rate (FPS)
/// This dictates the update frequency of the FixedUpdate schedule.
pub const TARGET_FPS: f32 = 60.0;

/// Fixed Time Step for Physics/Logic updates (1.0 / 60.0)
/// Guaranteed to be consistent regardless of rendering framerate.
pub const FIXED_TIMESTEP: f32 = 1.0 / TARGET_FPS;

/// Player Movement Speed (pixels per second)
/// Adjusted for 60 FPS fixed update: 120.0 / 60.0 = 2.0 pixels per tick.
pub const PLAYER_MOVE_SPEED: f32 = 120.0;

/// 초기 기본 테마 설정 (시스템 전역)
/// "cyan", "green", "vermilion", "white" 중 하나를 설정하세요.
pub const DEFAULT_THEME: &str = "cyan";

/// 공식 UI 폰트 경로 및 고정 크기 (docs/00-core-pillars.md 불변 규칙)
pub const UI_FONT_PATH: &str = "fonts/DungGeunMo.ttf";
pub const UI_FONT_SIZE: f32 = 16.0;
