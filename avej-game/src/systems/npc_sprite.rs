//! NPC 스프라이트 렌더링 시스템
//! tiles1bit.bmp 아틀라스 사용. 원본: ((m_face mod BLOCK_W_PITCH)+addPattern)*BLOCK_W_GAP, TILE_CHARACTER_YPOS+(m_face div BLOCK_W_PITCH)*BLOCK_H_GAP
//! NPC는 방향 전환 없이, char_type별 ANIME_TABLE 시퀀스로 addPattern만 시간에 따라 변경.

use crate::components::{
    add_pattern_from_anime_table, face_index_from_char_type, Npc, NpcLineOfSight,
    NpcSpriteAnimation,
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
    mut query: Query<(&Npc, &mut Sprite, &NpcSpriteAnimation, &NpcLineOfSight)>,
    tile_sheet: Option<Res<TileSheet>>,
    images: Res<Assets<Image>>,
    time: Res<Time>,
    screen_color: Res<ScreenColorMask>,
    mystery: Option<Res<crate::resources::MysteryState>>,
) {
    let Some(ts) = tile_sheet else { return };
    let Some(image) = images.get(&ts.image) else {
        return;
    };
    let image_size = image.size_f32();
    let tw = ts.tile_width;
    let th = ts.tile_height;

    // 테드 창 「숨」 시각 복선:
    // 구역 대기압이 오를수록 일반 기압체 NPC의 호흡/애니메이션 주기가 서서히 느려지지만,
    // 보안관 도란(char_type == 9, 무차압 감시 데몬)은 속도가 전혀 느려지지 않는다!
    let ambient = mystery.as_ref().map(|m| m.ambient_pressure).unwrap_or(40.0);
    let slow_factor = 1.0 + ((ambient - 40.0).max(0.0) / 60.0) * 1.4;
    let normal_interval = ANIM_TICK_INTERVAL * slow_factor;
    let doran_interval = 0.22;

    let normal_tick = (time.elapsed_secs() / normal_interval) as u32;
    let doran_tick = (time.elapsed_secs() / doran_interval) as u32;

    for (npc, mut sprite, anim, line_of_sight) in query.iter_mut() {
        let time_tick = if npc.char_type == 9 {
            doran_tick
        } else {
            normal_tick
        };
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
            // 원작 TNonPlayer.Display는 중심/양측 3개 ray 중 도달한 수에 따라
            // NPC를 1/3, 2/3, 3/3 밝기로 렌더링한다.
            sprite.color = npc_sight_color(screen_color.color, line_of_sight.rays_reached);
        }
    }
}

fn npc_sight_color(base: Color, rays_reached: u8) -> Color {
    if rays_reached >= 3 {
        return base;
    }

    // 원작 TPlayer.Display의 8비트 정수 계산을 그대로 따른다.
    // lighten = nReached * 255 div 3; lighten += lighten shr 7;
    // channel = (mask_channel * lighten) shr 8;
    let mut lightness = u16::from(rays_reached) * 255 / 3;
    lightness += lightness >> 7;
    let rgba = base.to_srgba();
    let scale_channel = |channel: f32| {
        let channel = (channel.clamp(0.0, 1.0) * 255.0).round() as u16;
        ((channel * lightness) >> 8) as f32 / 255.0
    };

    Color::srgba(
        scale_channel(rgba.red),
        scale_channel(rgba.green),
        scale_channel(rgba.blue),
        rgba.alpha,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npc_sight_color_uses_original_three_step_brightness() {
        let base = Color::srgba(0.9, 0.6, 0.3, 0.8);

        let one_ray = npc_sight_color(base, 1).to_srgba();
        let two_rays = npc_sight_color(base, 2).to_srgba();
        let three_rays = npc_sight_color(base, 3).to_srgba();

        // 0.9 -> 230, (230 * 85) >> 8 -> 76
        assert!((one_ray.red - 76.0 / 255.0).abs() < f32::EPSILON);
        // 0.6 -> 153, (153 * 171) >> 8 -> 102
        assert!((two_rays.green - 102.0 / 255.0).abs() < f32::EPSILON);
        assert!((three_rays.blue - 0.3).abs() < 0.001);
        assert!((three_rays.alpha - 0.8).abs() < 0.001);
    }

    #[test]
    fn npc_sight_color_is_black_when_no_ray_reaches() {
        let color = npc_sight_color(Color::srgba(0.9, 0.6, 0.3, 0.8), 0).to_srgba();

        assert_eq!([color.red, color.green, color.blue], [0.0; 3]);
        assert!((color.alpha - 0.8).abs() < 0.001);
    }
}
