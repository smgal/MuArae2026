//! 타일 시트 로더 시스템
//! Startup에서 tiles1bit.bmp를 디코딩한 뒤, 각 14×16 타일 주위에 1px 외곽 복제(extrude) 패딩을
//! 입혀 GPU 아틀라스 텍스처를 생성한다. 이를 통해 부동소수점 경계 샘플링이나 OS DPI 배율에서도
//! 인접 타일의 픽셀이 0.5px 걸치며 새어 나오는(bleeding) 현상을 원천 차단한다.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
use crate::resources::tile_sheet::TileSheet;
use crate::utils::bmp_loader;

/// BMP 파일 경로 (실행 디렉터리 = cargo run 시 패키지 루트 기준)
const TILE_SHEET_BMP: &str = "assets/sprites/tiles/tiles1bit.bmp";

/// BMP 파일의 실제 타일 크기: 14×16 (게임 렌더링은 2× 정수 배율 28×32)
const BMP_TILE_WIDTH: u32 = (TILE_WIDTH as u32) / 2; // 14
const BMP_TILE_HEIGHT: u32 = (TILE_HEIGHT as u32) / 2; // 16

/// 각 타일 주위 외곽 복제(extrude) 패딩 (1px)
const ATLAS_PADDING: u32 = 1;

/// 원본 타일 시트 RGBA 버퍼를 1px extrude 패딩 아틀라스로 변환한다.
pub fn build_padded_atlas_rgba(
    src_rgba: &[u8],
    src_width: u32,
    src_height: u32,
    tile_w: u32,
    tile_h: u32,
    padding: u32,
) -> (Vec<u8>, u32, u32, u32, u32) {
    let cols = src_width / tile_w;
    let rows = src_height / tile_h;
    let stride_x = tile_w + padding * 2;
    let stride_y = tile_h + padding * 2;
    let dst_w = cols * stride_x;
    let dst_h = rows * stride_y;
    let mut dst = vec![0u8; (dst_w * dst_h * 4) as usize];

    let copy_px = |dst_buf: &mut [u8], sx: u32, sy: u32, dx: u32, dy: u32| {
        let si = ((sy * src_width + sx) * 4) as usize;
        let di = ((dy * dst_w + dx) * 4) as usize;
        dst_buf[di..di + 4].copy_from_slice(&src_rgba[si..si + 4]);
    };

    for row in 0..rows {
        for col in 0..cols {
            let src_x0 = col * tile_w;
            let src_y0 = row * tile_h;
            let dst_x0 = col * stride_x;
            let dst_y0 = row * stride_y;

            // 셀 전체(패딩 포함)를 순회하며 타일 내부 좌표로 clamp 복사 -> 4변 및 4모서리 자동 extrude!
            for py in 0..stride_y {
                let local_y = py.saturating_sub(padding).min(tile_h - 1);
                for px in 0..stride_x {
                    let local_x = px.saturating_sub(padding).min(tile_w - 1);
                    copy_px(
                        &mut dst,
                        src_x0 + local_x,
                        src_y0 + local_y,
                        dst_x0 + px,
                        dst_y0 + py,
                    );
                }
            }
        }
    }

    (dst, dst_w, dst_h, cols, rows)
}

/// Startup: 타일 시트 BMP 로드 및 패딩된 TileSheet 리소스 생성
pub fn load_tile_sheet(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    eprintln!("[TileSheet] BMP 파일 읽기 시도: {}", TILE_SHEET_BMP);
    // WASM 웹 빌드 지원을 위해 파일을 바이너리로 실행 파일에 내장합니다.
    let bytes = include_bytes!("../../assets/sprites/tiles/tiles1bit.bmp").to_vec();

    let decoded = match bmp_loader::decode_bmp_to_rgba(&bytes, None) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("[TileSheet] BMP 디코딩 실패 ({}): {}", TILE_SHEET_BMP, e);
            return;
        }
    };

    let (padded_rgba, atlas_w, atlas_h, cols, rows) = build_padded_atlas_rgba(
        &decoded.rgba,
        decoded.width,
        decoded.height,
        BMP_TILE_WIDTH,
        BMP_TILE_HEIGHT,
        ATLAS_PADDING,
    );

    let extent = Extent3d {
        width: atlas_w,
        height: atlas_h,
        depth_or_array_layers: 1,
    };
    let mut image = Image::new(
        extent,
        TextureDimension::D2,
        padded_rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    // 타일 시트는 nearest 필터링 + ClampToEdge로 픽셀 퍼펙트 렌더링
    image.sampler = bevy::image::ImageSampler::nearest();
    let handle = images.add(image);

    eprintln!(
        "[TileSheet] 패딩 아틀라스 생성 완료: 원본 {}x{} -> 패딩 {}x{} ({}x{} 셀, 타일 {}x{}, 패딩 {}px)",
        decoded.width,
        decoded.height,
        atlas_w,
        atlas_h,
        cols,
        rows,
        BMP_TILE_WIDTH,
        BMP_TILE_HEIGHT,
        ATLAS_PADDING
    );

    commands.insert_resource(TileSheet {
        image: handle,
        tile_width: BMP_TILE_WIDTH,
        tile_height: BMP_TILE_HEIGHT,
        padding: ATLAS_PADDING,
        tiles_per_row: cols,
        total_rows: rows,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padded_atlas_isolates_adjacent_tiles_without_bleeding() {
        // 2x1 타일(각 14x16): 왼쪽 타일(0)은 모두 검정, 오른쪽 타일(1)은 모두 흰색
        let src_w = 28u32;
        let src_h = 16u32;
        let mut src = vec![0u8; (src_w * src_h * 4) as usize];
        for y in 0..src_h {
            for x in 14..src_w {
                let i = ((y * src_w + x) * 4) as usize;
                src[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }

        let (dst, dw, dh, cols, rows) = build_padded_atlas_rgba(&src, src_w, src_h, 14, 16, 1);
        assert_eq!((dw, dh, cols, rows), (32, 18, 2, 1));

        // 타일 0의 오른쪽 패딩 열(x = 15)은 여전히 타일 0의 색(검정)이어야 함!
        for y in 0..dh {
            let i = ((y * dw + 15) * 4) as usize;
            assert_eq!(dst[i], 0, "tile 0 right padding leaked tile 1 at y={y}");
            // 타일 1의 왼쪽 패딩 열(x = 16)은 타일 1의 색(흰색)이어야 함!
            let j = ((y * dw + 16) * 4) as usize;
            assert_eq!(dst[j], 255, "tile 1 left padding leaked tile 0 at y={y}");
        }
    }
}
