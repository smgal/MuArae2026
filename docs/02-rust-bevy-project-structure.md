# Rust + Bevy 프로젝트 구조 설계

## 프로젝트 구조

```
avej-game/
├── Cargo.toml                 # 프로젝트 설정 및 의존성
├── Cargo.lock                 # 의존성 잠금 파일
├── assets/                    # 게임 에셋
│   ├── sprites/              # 스프라이트 이미지
│   │   ├── tiles/            # 타일 이미지
│   │   ├── characters/       # 캐릭터 스프라이트
│   │   ├── objects/          # 오브젝트 스프라이트
│   │   └── ui/               # UI 스프라이트
│   ├── maps/                 # 맵 데이터 (JSON)
│   │   ├── map01.json
│   │   ├── map02.json
│   │   └── ...
│   ├── fonts/                # 폰트 파일
│   │   └── korean/           # 한글 폰트
│   └── audio/                # 오디오 파일
│       ├── music/
│       └── sfx/
├── src/                       # 소스 코드
│   ├── main.rs               # 진입점
│   ├── core/                 # 핵심 시스템
│   │   ├── mod.rs
│   │   ├── game_state.rs    # 게임 상태 관리
│   │   └── constants.rs      # 상수 정의
│   ├── systems/              # 게임 시스템
│   │   ├── mod.rs
│   │   ├── map_loader.rs     # 맵 로더
│   │   ├── map_renderer.rs   # 맵 렌더링
│   │   ├── player_movement.rs # 플레이어 이동
│   │   ├── collision.rs     # 충돌 감지
│   │   ├── event_manager.rs  # 이벤트 관리
│   │   ├── dialogue.rs       # 대화 시스템
│   │   ├── inventory.rs      # 인벤토리
│   │   ├── map_transition.rs # 맵 전환
│   │   ├── save_system.rs    # 저장 시스템
│   │   └── focus_*.rs        # 포커스 시스템들
│   ├── components/           # ECS 컴포넌트
│   │   ├── mod.rs
│   │   ├── player.rs         # 플레이어 컴포넌트
│   │   ├── npc.rs            # NPC 컴포넌트
│   │   ├── items.rs          # 아이템 컴포넌트
│   │   ├── events.rs          # 이벤트 컴포넌트
│   │   └── focus.rs           # 포커스 컴포넌트
│   ├── resources/            # ECS 리소스
│   │   ├── mod.rs
│   │   ├── map_data.rs       # 맵 데이터
│   │   ├── game_state.rs     # 게임 상태
│   │   ├── dialogue_state.rs # 대화 상태
│   │   ├── inventory.rs      # 인벤토리 리소스
│   │   └── save_data.rs      # 저장 데이터
│   ├── ui/                   # UI 시스템
│   │   ├── mod.rs
│   │   ├── dialogue.rs       # 대화 UI
│   │   ├── inventory.rs      # 인벤토리 UI
│   │   └── status.rs         # 상태 UI
│   └── utils/                # 유틸리티
│       ├── mod.rs
│       ├── math.rs           # 수학 함수
│       └── string.rs         # 문자열 유틸리티
└── scripts/                  # 유틸리티 스크립트
    └── convert_map.rs        # 맵 데이터 변환 스크립트
```

## Cargo.toml 설정

```toml
[package]
name = "avej-game"
version = "0.1.0"
edition = "2021"

[dependencies]
bevy = "0.18"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
```

## 주요 모듈 구조

### main.rs

```rust
use bevy::prelude::*;
use avej_game::core::GamePlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "AVEJ".into(),
                resolution: (800.0, 600.0).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(GamePlugin)
        .run();
}
```

### core/mod.rs

```rust
pub mod game_state;
pub mod constants;

use bevy::prelude::*;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            .add_state::<GameState>()
            .add_plugins((
                // 다른 플러그인들 추가
            ));
    }
}
```

## ECS 구조

### 컴포넌트 예시

```rust
// src/components/player.rs
use bevy::prelude::*;

#[derive(Component)]
pub struct Player {
    pub name: String,
}

#[derive(Component)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Component)]
pub struct FaceDirection {
    pub dir: Direction,
}

#[derive(Clone, Copy)]
pub enum Direction {
    Down,
    Right,
    Up,
    Left,
}
```

### 리소스 예시

```rust
// src/resources/map_data.rs
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Resource, Deserialize, Serialize)]
pub struct MapData {
    pub map_id: u32,
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Vec<u32>>,
    pub events: Vec<MapEvent>,
    pub npcs: Vec<NPCSpawn>,
}
```

### 시스템 예시

```rust
// src/systems/player_movement.rs
use bevy::prelude::*;

pub fn player_input_system(
    keyboard_input: Res<Input<KeyCode>>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    for mut transform in query.iter_mut() {
        let mut direction = Vec3::ZERO;
        
        if keyboard_input.pressed(KeyCode::Up) {
            direction.y += 1.0;
        }
        if keyboard_input.pressed(KeyCode::Down) {
            direction.y -= 1.0;
        }
        if keyboard_input.pressed(KeyCode::Left) {
            direction.x -= 1.0;
        }
        if keyboard_input.pressed(KeyCode::Right) {
            direction.x += 1.0;
        }
        
        if direction.length() > 0.0 {
            transform.translation += direction.normalize() * 100.0;
        }
    }
}
```

## 개발 시작 가이드

### 1. 프로젝트 생성

```bash
cargo new avej-game --bin
cd avej-game
```

### 2. Cargo.toml 설정

위의 `Cargo.toml` 설정 추가

### 3. 디렉토리 구조 생성

```bash
mkdir -p assets/{sprites/{tiles,characters,objects,ui},maps,fonts/korean,audio/{music,sfx}}
mkdir -p src/{core,systems,components,resources,ui,utils}
mkdir -p scripts
```

### 4. 기본 파일 생성

각 모듈의 `mod.rs` 파일 생성

### 5. 빌드 및 실행

```bash
cargo build
cargo run
```

## 다음 단계

이제 Phase 1의 체크리스트를 따라 개발을 시작합니다.
