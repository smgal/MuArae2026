#![allow(dead_code)]
//! 원본 게임 이미지 출력 테스트
//! BMP: 원본 소스(USmD3D9Ex) 로직 포팅 → 버퍼 디코딩 → Bevy Image 삽입 후 표시

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::core::{WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::utils::bmp_loader;

/// BMP 파일 경로 (실행 디렉터리 = cargo run 시 패키지 루트 기준). 원본 게임과 동일한 파일명.
const ORIGINAL_TILE_BMP: &str = "assets/sprites/tiles/tiles1bit.bmp";

/// 화면 왼쪽 상단에 고정 표시할 때 오프셋 (픽셀)
const SCREEN_OFFSET_LEFT: f32 = 24.0;
const SCREEN_OFFSET_TOP: f32 = 24.0;

/// 원본 이미지 로드·표시 상태
#[derive(Resource, Default)]
pub struct OriginalImageTestState {
    /// BMP 로드 시도 완료 여부 (실패해도 true로 두어 재시도 안 함)
    pub tried_bmp: bool,
    /// 스프라이트 스폰 완료 여부
    pub spawned: bool,
}

/// Startup: 상태 리소스만 등록. 실제 로드는 Update에서 (Assets<Image> 접근 필요)
pub fn setup_original_image_test(mut commands: Commands) {
    commands.insert_resource(OriginalImageTestState::default());
}

/// Update: BMP 파일 읽기 → 원본 로직으로 디코딩 → Bevy Image로 넣은 뒤 한 번만 스프라이트 스폰
/// 스프라이트는 카메라의 자식으로 두어 화면 왼쪽 상단에 항상 보이게 함
pub fn spawn_original_image_when_loaded(
    mut commands: Commands,
    state: Option<ResMut<OriginalImageTestState>>,
    mut images: ResMut<Assets<Image>>,
    camera: Query<Entity, With<Camera2d>>,
) {
    let Some(mut state) = state else { return };
    if state.spawned {
        return;
    }
    if state.tried_bmp {
        return;
    }
    state.tried_bmp = true;

    // 1) BMP 파일 읽기
    let bytes = match std::fs::read(ORIGINAL_TILE_BMP) {
        Ok(b) => b,
        Err(_) => return,
    };

    // 2) 원본 소스 로직 포팅: BMP → RGBA 버퍼
    let decoded = match bmp_loader::decode_bmp_to_rgba(&bytes, None) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("BMP 디코딩 실패 ({}): {}", ORIGINAL_TILE_BMP, e);
            return;
        }
    };

    // 3) Bevy Image 생성 (버퍼 그대로 사용)
    let extent = Extent3d {
        width: decoded.width,
        height: decoded.height,
        depth_or_array_layers: 1,
    };
    let image = Image::new(
        extent,
        TextureDimension::D2,
        decoded.rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let handle = images.add(image);

    // 4) 화면 왼쪽 상단에 고정 표시: 카메라의 자식으로 스폰 (2D에서 카메라 로컬 좌표 = 화면 좌표)
    let w = decoded.width as f32;
    let h = decoded.height as f32;
    let display_w = w.min(280.0);
    let display_h = h.min(320.0);
    // 화면 중앙이 (0,0), +X 오른쪽, +Y 위쪽 → 왼쪽 상단 = (-half_w + offset, half_h - offset)
    let half_w = (WINDOW_WIDTH as f32) / 2.0;
    let half_h = (WINDOW_HEIGHT as f32) / 2.0;
    let pos_x = -half_w + SCREEN_OFFSET_LEFT + display_w / 2.0;
    let pos_y = half_h - SCREEN_OFFSET_TOP - display_h / 2.0;

    let sprite = Sprite {
        image: handle,
        custom_size: Some(Vec2::new(display_w, display_h)),
        ..default()
    };

    let camera_entity = camera.iter().next();
    let sprite_entity = commands
        .spawn((
            sprite,
            Transform::from_translation(Vec3::new(pos_x, pos_y, 10.0)),
        ))
        .id();

    if let Some(cam) = camera_entity {
        commands.entity(cam).add_child(sprite_entity);
    }

    state.spawned = true;
}
