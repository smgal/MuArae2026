//! 타일 시트 로더 시스템
//! Startup에서 tiles1bit.bmp를 로드하고 TileSheet 리소스에 저장

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
use crate::resources::tile_sheet::TileSheet;
use crate::utils::bmp_loader;

/// BMP 파일 경로 (실행 디렉터리 = cargo run 시 패키지 루트 기준)
const TILE_SHEET_BMP: &str = "assets/sprites/tiles/tiles1bit.bmp";

/// 원본 게임 설정:
/// - 게임에서 렌더링되는 타일 크기: 28x32 (BLOCK_W_SIZE, BLOCK_H_SIZE)
/// - BMP 파일의 실제 타일 크기: 14x16 (원본 ConvertScanLine이 2배 스케일링하므로 절반)
/// - 한 행의 타일 개수: 18 (BLOCK_W_PITCH = 512/28 = 18, BMP 기준으로는 256/14 = 18)
const BMP_TILE_WIDTH: u32 = (TILE_WIDTH as u32) / 2; // 14
const BMP_TILE_HEIGHT: u32 = (TILE_HEIGHT as u32) / 2; // 16

/// Startup: 타일 시트 BMP 로드 및 TileSheet 리소스 생성
pub fn load_tile_sheet(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // BMP 파일 읽기
    eprintln!("[TileSheet] BMP 파일 읽기 시도: {}", TILE_SHEET_BMP);
    let bytes = match std::fs::read(TILE_SHEET_BMP) {
        Ok(b) => {
            eprintln!("[TileSheet] 파일 로드 성공: {} 바이트", b.len());
            b
        }
        Err(e) => {
            eprintln!("[TileSheet] 파일 읽기 실패: {} — {}", TILE_SHEET_BMP, e);
            return;
        }
    };

    // BMP 디코딩
    let decoded = match bmp_loader::decode_bmp_to_rgba(&bytes, None) {
        Ok(d) => {
            eprintln!("[TileSheet] 디코딩 성공: {}x{} 픽셀", d.width, d.height);
            d
        }
        Err(e) => {
            eprintln!("[TileSheet] BMP 디코딩 실패 ({}): {}", TILE_SHEET_BMP, e);
            return;
        }
    };

    // Bevy Image 생성 (nearest 필터링으로 픽셀 퍼펙트 렌더링)
    let extent = Extent3d {
        width: decoded.width,
        height: decoded.height,
        depth_or_array_layers: 1,
    };
    let mut image = Image::new(
        extent,
        TextureDimension::D2,
        decoded.rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    // 타일 시트는 nearest 필터링 사용 (blur 없이 선명하게)
    image.sampler = bevy::image::ImageSampler::nearest();
    let handle = images.add(image);
    eprintln!("[TileSheet] Bevy Image 에셋 추가 완료");

    // 원본 게임: ConvertScanLine이 BMP를 2배 스케일링 (width*2, height*2)
    // 따라서 BMP 파일의 실제 타일 크기는 게임 렌더링 크기의 절반 (14x16)
    // BMP 시트의 실제 너비를 이미지 크기에서 계산
    let bmp_tile_width = BMP_TILE_WIDTH;
    let bmp_tile_height = BMP_TILE_HEIGHT;
    let bmp_tiles_per_row = decoded.width / bmp_tile_width;

    eprintln!(
        "[TileSheet] BMP 실제 크기: {}x{}, BMP 타일 크기: {}x{}, 행당 타일: {}",
        decoded.width, decoded.height, bmp_tile_width, bmp_tile_height, bmp_tiles_per_row
    );

    // TileSheet 리소스 생성 (BMP의 실제 타일 크기 사용)
    // 렌더링 시에는 custom_size로 28x32로 스케일링됨
    commands.insert_resource(TileSheet {
        image: handle,
        tile_width: bmp_tile_width,
        tile_height: bmp_tile_height,
        tiles_per_row: bmp_tiles_per_row,
    });
    eprintln!(
        "[TileSheet] TileSheet 리소스 생성 완료 (BMP 타일 크기: {}x{}, 행당 타일: {})",
        bmp_tile_width, bmp_tile_height, bmp_tiles_per_row
    );
}
