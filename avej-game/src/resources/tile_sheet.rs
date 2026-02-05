//! 타일 시트 리소스
//! tiles1bit.bmp를 한 번만 로드하고, 타일 ID → 텍스처 rect 매핑 제공

use bevy::prelude::*;
use bevy::math::Rect;

/// 타일 시트 리소스
/// 원본 게임의 tiles1bit.bmp를 로드하고, 타일 ID로부터 UV rect를 계산
#[derive(Resource)]
pub struct TileSheet {
    /// 타일 시트 이미지 핸들
    pub image: Handle<Image>,
    /// 타일 픽셀 크기 (원본: BLOCK_W_SIZE, BLOCK_H_SIZE)
    pub tile_width: u32,
    pub tile_height: u32,
    /// 시트 한 행의 타일 개수 (원본: BLOCK_W_PITCH = 512 / 28 = 18)
    pub tiles_per_row: u32,
}

impl TileSheet {
    /// 타일 ID로부터 시트 내 위치(row, col) 계산
    /// 원본: FLOOR_BASE = 0*18, WALL_BASE = 1*18, OBJ_DOOR_BASE = 2*18 등
    fn tile_id_to_position(&self, tile_id: u32) -> (u32, u32) {
        let row = tile_id / self.tiles_per_row;
        let col = tile_id % self.tiles_per_row;
        (row, col)
    }

    /// 타일 ID로부터 UV rect 계산 (정규화된 좌표 0.0~1.0)
    /// Bevy Sprite.rect는 이미지 크기 기준 픽셀 좌표를 사용
    pub fn get_tile_rect(&self, tile_id: u32, image_size: Vec2) -> Option<Rect> {
        let (row, col) = self.tile_id_to_position(tile_id);
        let x = col as f32 * self.tile_width as f32;
        let y = row as f32 * self.tile_height as f32;
        
        // 이미지 크기를 넘지 않도록 체크
        if x + self.tile_width as f32 > image_size.x || y + self.tile_height as f32 > image_size.y {
            return None;
        }
        
        Some(Rect {
            min: Vec2::new(x, y),
            max: Vec2::new(x + self.tile_width as f32, y + self.tile_height as f32),
        })
    }
}
