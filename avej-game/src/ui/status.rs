use crate::components::{Player, PlayerParameter};
use bevy::prelude::*;

/// 상태창 UI 텍스트 마커 (HP)
#[derive(Component)]
pub struct StatusTextHp;

/// 상태창 UI 텍스트 마커 (MP)
#[derive(Component)]
pub struct StatusTextMp;

/// 상태창 UI 텍스트 마커 (이름/레벨 등)
#[derive(Component)]
pub struct StatusTextName;

/// 상태창 UI 업데이트 시스템
pub fn status_update_system(
    player_query: Query<(&Player, &PlayerParameter), Changed<PlayerParameter>>,
    mut hp_query: Query<
        &mut Text,
        (
            With<StatusTextHp>,
            Without<StatusTextMp>,
            Without<StatusTextName>,
        ),
    >,
    mut mp_query: Query<
        &mut Text,
        (
            With<StatusTextMp>,
            Without<StatusTextHp>,
            Without<StatusTextName>,
        ),
    >,
    mut name_query: Query<
        &mut Text,
        (
            With<StatusTextName>,
            Without<StatusTextHp>,
            Without<StatusTextMp>,
        ),
    >,
) {
    if let Some((player, params)) = player_query.iter().next() {
        // Update Name (Only if changed? Name rarely changes but checking anyway)
        for mut text in name_query.iter_mut() {
            text.0 = format!("{}", player.name);
        }

        // Update HP
        for mut text in hp_query.iter_mut() {
            text.0 = format!("HP: {:>3}", params.hp);
        }

        // Update MP
        for mut text in mp_query.iter_mut() {
            text.0 = format!("MP: {:>3}", params.mp);
        }
    }
}
