//! 타일 시트 리소스
//! tiles1bit.bmp를 로드할 때 각 14×16 타일 주위에 1px 외곽 복제(extrude) 패딩을 입힌
//! 픽셀-정확(pixel-exact) 아틀라스를 구성하고, 모든 타일·캐릭터의 UV rect 계산을 단일화한다.

use bevy::math::Rect;
use bevy::prelude::*;

/// 타일 시트 리소스 (1px extrude 패딩이 적용된 GPU 텍스처 아틀라스)
#[derive(Resource, Clone)]
pub struct TileSheet {
    /// 패딩 적용된 타일 시트 이미지 핸들 (nearest 샘플링)
    pub image: Handle<Image>,
    /// 원본 타일 1칸 픽셀 크기 (14×16)
    pub tile_width: u32,
    pub tile_height: u32,
    /// 아틀라스 내 각 타일 주위 외곽 복제(extrude) 패딩 픽셀 수 (기본 1px)
    pub padding: u32,
    /// 시트 한 행의 타일 개수 (18)
    pub tiles_per_row: u32,
    /// 시트 전체 행 개수 (16)
    pub total_rows: u32,
}

impl TileSheet {
    /// 아틀라스 내 셀 1칸의 실제 보폭(stride = tile + padding * 2)
    #[inline]
    pub fn cell_stride_x(&self) -> u32 {
        self.tile_width + self.padding * 2
    }

    #[inline]
    pub fn cell_stride_y(&self) -> u32 {
        self.tile_height + self.padding * 2
    }

    /// (row, col) 셀의 정확한 내부 14×16 픽셀 Rect 반환 (인접 타일 누수 불가)
    pub fn get_cell_rect(&self, row: u32, col: u32) -> Option<Rect> {
        if row >= self.total_rows || col >= self.tiles_per_row {
            return None;
        }
        let x = (col * self.cell_stride_x() + self.padding) as f32;
        let y = (row * self.cell_stride_y() + self.padding) as f32;
        Some(Rect {
            min: Vec2::new(x, y),
            max: Vec2::new(x + self.tile_width as f32, y + self.tile_height as f32),
        })
    }

    /// 타일 ID로부터 정확한 내부 14×16 픽셀 Rect 계산
    pub fn get_tile_rect(&self, tile_id: u32, _image_size: Vec2) -> Option<Rect> {
        let row = tile_id / self.tiles_per_row;
        let col = tile_id % self.tiles_per_row;
        self.get_cell_rect(row, col)
    }

    /// 캐릭터(플레이어/NPC)의 (face, add_pattern)로부터 정확한 내부 14×16 픽셀 Rect 계산
    /// 원본 공식: col = (face % 18) + add_pattern, row = 5 + (face / 18)
    pub fn get_character_rect(&self, face: u32, add_pattern: u32) -> Option<Rect> {
        let col = (face % self.tiles_per_row) + add_pattern;
        let row = 5 + (face / self.tiles_per_row);
        self.get_cell_rect(row, col)
    }
}
