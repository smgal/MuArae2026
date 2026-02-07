use bevy::prelude::*;

/// 플레이어 마커 컴포넌트
#[derive(Component)]
pub struct Player {
    pub name: String,
    pub movement_accumulator: Vec2, // For pixel-perfect movement
}

/// 위치 컴포넌트 (Bevy의 Transform을 사용하지만, 타일 좌표도 추적)
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TilePosition {
    pub x: u32,
    pub y: u32,
}

/// 방향 열거형
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub enum Direction {
    Down,   // 아래 (0)
    Right,  // 오른쪽 (1)
    Up,     // 위 (2)
    Left,   // 왼쪽 (3)
}

impl Direction {
    /// 방향을 벡터로 변환
    #[allow(dead_code)]
    pub fn to_vec2(&self) -> Vec2 {
        match self {
            Direction::Down => Vec2::new(0.0, -1.0),
            Direction::Right => Vec2::new(1.0, 0.0),
            Direction::Up => Vec2::new(0.0, 1.0),
            Direction::Left => Vec2::new(-1.0, 0.0),
        }
    }
    
    /// 방향을 타일 델타 (dx, dy)로 변환
    /// 타일/맵 좌표계 기준: Y가 증가하면 아래로 (배열 인덱스)
    pub fn to_delta(&self) -> (i32, i32) {
        match self {
            Direction::Down => (0, 1),   // 아래로 = 타일 Y 증가
            Direction::Right => (1, 0),
            Direction::Up => (0, -1),    // 위로 = 타일 Y 감소
            Direction::Left => (-1, 0),
        }
    }
    
    /// 키보드 입력에서 방향 가져오기
    #[allow(dead_code)]
    pub fn from_keycode(key: KeyCode) -> Option<Self> {
        match key {
            KeyCode::ArrowDown | KeyCode::KeyS => Some(Direction::Down),
            KeyCode::ArrowRight | KeyCode::KeyD => Some(Direction::Right),
            KeyCode::ArrowUp | KeyCode::KeyW => Some(Direction::Up),
            KeyCode::ArrowLeft | KeyCode::KeyA => Some(Direction::Left),
            _ => None,
        }
    }
}

/// 입력 방향 (키보드 입력 기준, 충돌 무관)
#[derive(Debug, Clone, Copy, PartialEq, Component)]
pub struct InputDirection(pub Vec2);

impl Default for InputDirection {
    fn default() -> Self {
        InputDirection(Vec2::new(0.0, -1.0)) // Down
    }
}

/// 플레이어 능력치 (향후 사용)
#[derive(Component, Debug, Clone)]
#[allow(dead_code)]
pub struct PlayerAbility {
    pub strength: i32,      // STR
    pub intelligence: i32,  // INT
    pub dexterity: i32,     // DEX
    pub charisma: i32,      // CHA
    pub luck: i32,          // LUC
}

/// 플레이어 파라미터 (향후 사용)
#[derive(Component, Debug, Clone)]
#[allow(dead_code)]
pub struct PlayerParameter {
    pub hp: i32,    // 현재 체력
    pub mp: i32,    // 현재 마나
    pub gold: i32,  // 골드
}
