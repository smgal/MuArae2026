use bevy::prelude::*;
use crate::resources::tile_sheet::TileSheet;

#[derive(Component)]
pub struct TileAnimation {
    pub pattern: Vec<u32>,
    pub timer: Timer,
    pub current_idx: usize,
}

pub fn tile_animation_system(
    time: Res<Time>,
    mut query: Query<(&mut TileAnimation, &mut Sprite)>,
    tile_sheet: Option<Res<TileSheet>>,
    images: Res<Assets<Image>>,
) {
    if tile_sheet.is_none() {
        return;
    }
    let ts = tile_sheet.unwrap();
    let img_size = images.get(&ts.image).map(|img| img.size_f32());
    if img_size.is_none() {
        return;
    }
    let img_size = img_size.unwrap();

    for (mut anim, mut sprite) in query.iter_mut() {
        anim.timer.tick(time.delta());
        if anim.timer.just_finished() {
            anim.current_idx = (anim.current_idx + 1) % anim.pattern.len();
            let next_tile_id = anim.pattern[anim.current_idx];

            // Sprite Update
            // 텍스처 아틀라스를 사용하므로 rect를 업데이트해야 함
            if let Some(rect) = ts.get_tile_rect(next_tile_id, img_size) {
                sprite.rect = Some(rect);
            }
        }
    }
}
