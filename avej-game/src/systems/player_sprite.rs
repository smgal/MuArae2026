//! 플레이어 스프라이트 렌더링 시스템
//!
//! ## 원본 근거 (UPlayer.pas TPlayer.Display)
//! - 구식 주석(426): `(m_face_dir*2+m_face_inc)` 로 방향별 스프라이트를 쓰던 코드는 **주석 처리**되어 있음.
//! - 실제 사용(434,441): `((m_face mod BLOCK_W_PITCH)+addPattern)*BLOCK_W_GAP`,
//!   `TILE_CHARACTER_YPOS+(m_face div BLOCK_W_PITCH)*BLOCK_H_GAP` 만 사용.
//! - **m_face_dir는 스프라이트 소스 좌표 계산에 전혀 사용되지 않음.** 방향은 이동/시선 등에만 사용.
//! - 따라서 주인공은 방향 정보(Direction)를 가지되, 스프라이트 인덱스는 m_face(캐릭터 타입)+addPattern(애니메이션)만 사용.

use crate::components::Player;
use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
use crate::resources::screen_color::ScreenColorMask;
use crate::resources::tile_sheet::TileSheet;
use bevy::prelude::*;

/// 원본 BLOCK_W_PITCH = 18
const BLOCK_W_PITCH: u32 = 18;

/// 애니메이션 틱 간격(초). 원본 refTime 단위에 맞춤
const ANIM_TICK_INTERVAL: f32 = 0.25;

/// 플레이어 스프라이트 애니메이션 상태
/// 원본: m_face = s_GetFaceIndex(0)=0, addPattern = s_ApplyFaceAnime(refTime, m_ani_pattern, m_ani_pattern_inc)
#[derive(Component)]
pub struct PlayerSpriteAnimation {
    /// 원본 m_ani_pattern_inc에 해당 (위상)
    pub phase: u32,
}

/// 플레이어 스프라이트 업데이트 시스템
/// 원본: DrawImageEx(..., ((m_face mod BLOCK_W_PITCH)+addPattern)*BLOCK_W_GAP, TILE_CHARACTER_YPOS+(m_face div BLOCK_W_PITCH)*BLOCK_H_GAP, ...)
pub fn update_player_sprite_system(
    mut query: Query<(&mut Sprite, &PlayerSpriteAnimation), With<Player>>,
    tile_sheet: Option<Res<TileSheet>>,
    images: Res<Assets<Image>>,
    time: Res<Time>,
    screen_color: Res<ScreenColorMask>,
) {
    let Some(ts) = tile_sheet else { return };
    let Some(image) = images.get(&ts.image) else {
        return;
    };
    let image_size = image.size_f32();
    let tw = ts.tile_width;
    let th = ts.tile_height;

    // 원본 (refTime+count). 주인공 char_type=0, m_face=0
    let time_tick = (time.elapsed_secs() / ANIM_TICK_INTERVAL) as u32;

    for (mut sprite, anim) in query.iter_mut() {
        let time_plus_phase = time_tick.wrapping_add(anim.phase);
        let add_pattern =
            crate::components::add_pattern_from_anime_table(0, time_plus_phase) as u32;

        // 주인공 m_face = s_GetFaceIndex(0) = 0. 원본처럼 m_face_dir(방향)은 사용하지 않음.
        let face = 0u32;
        let sprite_x = ((face % BLOCK_W_PITCH) + add_pattern) * tw;
        let sprite_y = (5 + face / BLOCK_W_PITCH) * th;

        let rect = Rect {
            min: Vec2::new(sprite_x as f32, sprite_y as f32),
            max: Vec2::new((sprite_x + tw) as f32, (sprite_y + th) as f32),
        };
        if rect.max.x <= image_size.x && rect.max.y <= image_size.y {
            sprite.image = ts.image.clone();
            sprite.rect = Some(rect);
            sprite.custom_size = Some(Vec2::new(TILE_WIDTH, TILE_HEIGHT));
            sprite.color = screen_color.color;
        }
    }
}
