#![allow(dead_code)]
//! 오브젝트 시트 로더 시스템
//! Startup에서 object.bmp를 로드하고 ObjectSheet 리소스에 저장
//! 원본: g_hObject = LoadD3DBitmapEx(g_d3Device, './object.bmp', $0000FF)

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::utils::bmp_loader;

/// BMP 파일 경로
const OBJECT_BMP: &str = "assets/sprites/tiles/object.bmp";

/// 원본 게임 설정:
/// - object.bmp는 컬러 키 $0000FF (빨간색, BGR 형식)를 사용하여 투명도 처리
/// - 24비트 BMP로 예상됨
/// - 캐릭터 스프라이트 크기: 28x32 (렌더링 크기), BMP 기준 14x16

/// 오브젝트 시트 리소스
#[derive(Resource)]
pub struct ObjectSheet {
    /// 오브젝트 시트 이미지 핸들
    pub image: Handle<Image>,
}

/// Startup: 오브젝트 시트 BMP 로드 및 ObjectSheet 리소스 생성
pub fn load_object_sheet(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // BMP 파일 읽기
    eprintln!("[ObjectSheet] BMP 파일 읽기 시도: {}", OBJECT_BMP);
    let bytes = match std::fs::read(OBJECT_BMP) {
        Ok(b) => {
            eprintln!("[ObjectSheet] 파일 로드 성공: {} 바이트", b.len());
            b
        }
        Err(e) => {
            eprintln!("[ObjectSheet] 파일 읽기 실패: {} — {}", OBJECT_BMP, e);
            eprintln!("[ObjectSheet] 경고: object.bmp를 찾을 수 없습니다. 플레이어 스프라이트가 표시되지 않을 수 있습니다.");
            return;
        }
    };

    // BMP 디코딩 (컬러 키 $0000FF 사용)
    // 원본: LoadD3DBitmapEx(g_d3Device, './object.bmp', $0000FF)
    // 원본 코드에서 BGR 형식으로 저장: color = b | (g << 8) | (r << 16)
    // $0000FF는 BGR 형식이므로: B=$00, G=$00, R=$FF
    // 따라서 color = $00 | ($00 << 8) | ($FF << 16) = $00FF0000
    let color_key = 0x00_FF_00_00; // BGR 형식: $0000FF → $00FF0000 (빨간색)
    let decoded = match bmp_loader::decode_bmp_to_rgba(&bytes, Some(color_key)) {
        Ok(d) => {
            eprintln!(
                "[ObjectSheet] 디코딩 성공: {}x{} 픽셀 (컬러 키: $0000FF)",
                d.width, d.height
            );

            // 디버깅: 이미지의 첫 몇 픽셀 확인 (이미지 생성 전에)
            let sample_pixels = d.rgba.chunks(4).take(10).collect::<Vec<_>>();
            eprintln!("[ObjectSheet] 첫 10개 픽셀 샘플 (RGBA):");
            for (i, pixel) in sample_pixels.iter().enumerate() {
                eprintln!(
                    "  픽셀 {}: R={}, G={}, B={}, A={}",
                    i, pixel[0], pixel[1], pixel[2], pixel[3]
                );
            }

            d
        }
        Err(e) => {
            eprintln!("[ObjectSheet] BMP 디코딩 실패 ({}): {}", OBJECT_BMP, e);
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
    // 오브젝트 시트도 nearest 필터링 사용
    image.sampler = bevy::image::ImageSampler::nearest();
    let handle = images.add(image);
    eprintln!("[ObjectSheet] Bevy Image 에셋 추가 완료");

    // ObjectSheet 리소스 생성
    commands.insert_resource(ObjectSheet { image: handle });
    eprintln!("[ObjectSheet] ObjectSheet 리소스 생성 완료");
}
