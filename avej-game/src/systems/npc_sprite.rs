//! NPC 스프라이트 렌더링 시스템
//! tiles1bit.bmp 아틀라스 사용. 원본: ((m_face mod BLOCK_W_PITCH)+addPattern)*BLOCK_W_GAP, TILE_CHARACTER_YPOS+(m_face div BLOCK_W_PITCH)*BLOCK_H_GAP
//! NPC는 방향 전환 없이, char_type별 ANIME_TABLE 시퀀스로 addPattern만 시간에 따라 변경.

use crate::components::{
    add_pattern_from_anime_table, face_index_from_char_type, Npc, NpcSpriteAnimation,
};
use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
use crate::resources::screen_color::ScreenColorMask;
use crate::resources::tile_sheet::TileSheet;
use bevy::prelude::*;

/// 원본 BLOCK_W_PITCH = 18
const BLOCK_W_PITCH: u32 = 18;

/// 애니메이션 한 프레임당 시간(초). 원본은 refTime 단위에 맞춰져 있음.
const ANIM_TICK_INTERVAL: f32 = 0.25;

/// NPC 스프라이트 업데이트 시스템
pub fn update_npc_sprite_system(
    mut query: Query<(&Npc, &mut Sprite, &NpcSpriteAnimation), With<Npc>>,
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

    // 원본 (refTime+count)에 해당: 시간 기반 틱 + NPC별 phase
    let time_tick = (time.elapsed_secs() / ANIM_TICK_INTERVAL) as u32;

    for (npc, mut sprite, anim) in query.iter_mut() {
        let time_plus_phase = time_tick.wrapping_add(anim.phase);
        let add_pattern = add_pattern_from_anime_table(npc.char_type, time_plus_phase) as u32;

        let face = face_index_from_char_type(npc.char_type);
        // 원본: ((m_face mod 18)+addPattern)*BLOCK_W_GAP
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
