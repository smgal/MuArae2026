//! 플레이어 시점 중심 부드러운 그림자(Soft Penumbra) 가림처리 시스템
//! 중앙 본그림자(Umbra, alpha=1.0) + 좌우 부드러운 반그림자 날개(Penumbra, alpha 1.0 -> 0.0)를
//! 정점 색상(ATTRIBUTE_COLOR)과 AlphaMode2d::Blend로 투영한다.

use crate::components::Player;
use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
use crate::resources::{MapData, ScreenColorMask};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::Mesh2d;
use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;
use bevy::sprite_render::AlphaMode2d;

#[derive(Component)]
pub struct ShadowCaster {
    pub shadow_entity: Option<Entity>,
}

#[derive(Component)]
pub struct Shadow;

/// 부드러운 반그림자(Penumbra) 퍼짐 각도 (라디안, 약 4.5도)
const PENUMBRA_ANGLE_RAD: f32 = 0.078;

#[allow(clippy::too_many_arguments)]
pub fn shadow_casting_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    player_query: Query<Ref<Transform>, With<Player>>,
    mut caster_query: Query<(Ref<Transform>, Ref<Visibility>, &mut ShadowCaster), Without<Shadow>>,
    mut shadow_query: Query<(&Mesh2d, &mut Visibility), (With<Shadow>, Without<ShadowCaster>)>,
    map_data: Res<MapData>,
    screen_color: Option<Res<ScreenColorMask>>,
    mystery: Option<Res<crate::resources::MysteryState>>,
    mut shadow_material: Local<Option<Handle<ColorMaterial>>>,
) {
    let player_transform = match player_query.iter().next() {
        Some(p) => p,
        None => return,
    };

    // 테마 void_bg 색상 변경 시 공유 그림자 머티리얼 색상 갱신
    let void_bg = screen_color
        .as_ref()
        .map(|sc| sc.palette.void_bg)
        .unwrap_or(Color::BLACK);
    if let Some(sc) = screen_color.as_ref() {
        if sc.is_changed() {
            if let Some(mat_handle) = shadow_material.as_ref() {
                if let Some(mat) = materials.get_mut(mat_handle) {
                    mat.color = void_bg;
                }
            }
        }
    }

    let global_input_changed = player_transform.is_changed()
        || map_data.is_changed()
        || mystery.as_ref().is_some_and(|m| m.is_changed());
    let ambient = mystery.as_ref().map(|m| m.ambient_pressure).unwrap_or(40.0);
    // 대기압 상승에 따라 반그림자 경계가 미세하게 깊어져 평형의 정적 분위기를 고조 (4.5° -> 7.2°)
    let penumbra_rad = PENUMBRA_ANGLE_RAD + ((ambient - 40.0).clamp(0.0, 60.0) / 60.0) * 0.048;
    let caster_input_changed = !global_input_changed
        && caster_query
            .iter()
            .any(|(transform, visibility, _)| transform.is_changed() || visibility.is_changed());
    if !global_input_changed && !caster_input_changed {
        return;
    }

    let px = player_transform.translation.x;
    let py = player_transform.translation.y;

    for (caster_trans, caster_visibility, mut caster) in caster_query.iter_mut() {
        if *caster_visibility == Visibility::Hidden {
            if let Some(shadow_entity) = caster.shadow_entity {
                if let Ok((_, mut shadow_visibility)) = shadow_query.get_mut(shadow_entity) {
                    if *shadow_visibility != Visibility::Hidden {
                        *shadow_visibility = Visibility::Hidden;
                    }
                } else {
                    caster.shadow_entity = None;
                }
            }
            continue;
        }

        let caster_x = caster_trans.translation.x;
        let caster_y = caster_trans.translation.y;

        let (bx_min, bx_max, by_min, by_max) = (
            caster_x - TILE_WIDTH / 2.0,
            caster_x + TILE_WIDTH / 2.0,
            caster_y - TILE_HEIGHT / 2.0,
            caster_y + TILE_HEIGHT / 2.0,
        );

        if let Some((positions, colors)) = calculate_soft_shadow_mesh_data_with_angle(
            px,
            py,
            bx_min,
            bx_max,
            by_min,
            by_max,
            penumbra_rad,
        ) {
            if let Some(shadow_entity) = caster.shadow_entity {
                if let Ok((mesh_2d, mut shadow_visibility)) = shadow_query.get_mut(shadow_entity) {
                    if let Some(mesh) = meshes.get_mut(&mesh_2d.0) {
                        update_soft_shadow_mesh(mesh, &positions, &colors);
                        if *shadow_visibility != Visibility::Inherited {
                            *shadow_visibility = Visibility::Inherited;
                        }
                        continue;
                    }

                    let replacement_handle =
                        meshes.add(create_soft_shadow_mesh(&positions, &colors));
                    commands
                        .entity(shadow_entity)
                        .insert(Mesh2d(replacement_handle));
                    if *shadow_visibility != Visibility::Inherited {
                        *shadow_visibility = Visibility::Inherited;
                    }
                    continue;
                }

                caster.shadow_entity = None;
            }

            let mesh_handle = meshes.add(create_soft_shadow_mesh(&positions, &colors));
            let mat_handle = shadow_material
                .get_or_insert_with(|| {
                    materials.add(ColorMaterial {
                        color: void_bg,
                        alpha_mode: AlphaMode2d::Blend,
                        ..default()
                    })
                })
                .clone();

            let shadow_id = commands
                .spawn((
                    Mesh2d(mesh_handle),
                    MeshMaterial2d(mat_handle),
                    Transform::from_translation(Vec3::new(0.0, 0.0, 0.1)),
                    GlobalTransform::default(),
                    Visibility::Inherited,
                    InheritedVisibility::default(),
                    ViewVisibility::default(),
                    Shadow,
                    crate::components::MapEntity,
                ))
                .id();

            caster.shadow_entity = Some(shadow_id);
        } else if let Some(shadow_entity) = caster.shadow_entity {
            if let Ok((_, mut shadow_visibility)) = shadow_query.get_mut(shadow_entity) {
                if *shadow_visibility != Visibility::Hidden {
                    *shadow_visibility = Visibility::Hidden;
                }
            } else {
                caster.shadow_entity = None;
            }
        }
    }
}

fn create_soft_shadow_mesh(positions: &[[f32; 3]], colors: &[[f32; 4]]) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    update_soft_shadow_mesh(&mut mesh, positions, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; positions.len()]);
    mesh
}

fn update_soft_shadow_mesh(mesh: &mut Mesh, positions: &[[f32; 3]], colors: &[[f32; 4]]) {
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions.to_vec());
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors.to_vec());
}

fn rotate_vec2(v: Vec2, angle: f32) -> Vec2 {
    let (s, c) = angle.sin_cos();
    Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c)
}

/// 본그림자(6정점) + 양측 반그림자 날개(각 3정점 = 총 12정점) 계산 (기본 각도)
#[cfg(test)]
fn calculate_soft_shadow_mesh_data(
    px: f32,
    py: f32,
    bx_min: f32,
    bx_max: f32,
    by_min: f32,
    by_max: f32,
) -> Option<([[f32; 3]; 12], [[f32; 4]; 12])> {
    calculate_soft_shadow_mesh_data_with_angle(
        px,
        py,
        bx_min,
        bx_max,
        by_min,
        by_max,
        PENUMBRA_ANGLE_RAD,
    )
}

/// 본그림자(6정점) + 양측 반그림자 날개(각 3정점 = 총 12정점) 계산
fn calculate_soft_shadow_mesh_data_with_angle(
    px: f32,
    py: f32,
    bx_min: f32,
    bx_max: f32,
    by_min: f32,
    by_max: f32,
    penumbra_rad: f32,
) -> Option<([[f32; 3]; 12], [[f32; 4]; 12])> {
    let (v0, v3) = calculate_silhouette_corners(px, py, bx_min, bx_max, by_min, by_max)?;

    let chara = Vec2::new(px, py);
    let d0 = v0 - chara;
    let d3 = v3 - chara;
    let v1 = chara + d0 * 1500.0;
    let v2 = chara + d3 * 1500.0;

    // d0에서 d3 방향의 부호(외적)를 판별해 양쪽 바깥 방향으로만 반그림자 날개를 펼친다
    let cross = d0.x * d3.y - d0.y * d3.x;
    let sign = if cross >= 0.0 { 1.0 } else { -1.0 };

    let v1_soft = v0 + rotate_vec2(d0, -sign * penumbra_rad) * 1500.0;
    let v2_soft = v3 + rotate_vec2(d3, sign * penumbra_rad) * 1500.0;

    let opaque = [1.0, 1.0, 1.0, 1.0];
    let clear = [1.0, 1.0, 1.0, 0.0];

    let positions = [
        // 1. 중앙 본그림자 (Umbra, 불투명)
        [v0.x, v0.y, 0.0],
        [v1.x, v1.y, 0.0],
        [v2.x, v2.y, 0.0],
        [v0.x, v0.y, 0.0],
        [v2.x, v2.y, 0.0],
        [v3.x, v3.y, 0.0],
        // 2. 좌측 반그림자 날개 (v0 -> v1 -> v1_soft)
        [v0.x, v0.y, 0.0],
        [v1.x, v1.y, 0.0],
        [v1_soft.x, v1_soft.y, 0.0],
        // 3. 우측 반그림자 날개 (v3 -> v2 -> v2_soft)
        [v3.x, v3.y, 0.0],
        [v2.x, v2.y, 0.0],
        [v2_soft.x, v2_soft.y, 0.0],
    ];

    let colors = [
        opaque, opaque, opaque, opaque, opaque, opaque, opaque, opaque, clear, opaque, opaque,
        clear,
    ];

    Some((positions, colors))
}

/// 실루엣 두 모서리(v0, v3) 계산
fn calculate_silhouette_corners(
    px: f32,
    py: f32,
    bx_min: f32,
    bx_max: f32,
    by_min: f32,
    by_max: f32,
) -> Option<(Vec2, Vec2)> {
    let mut status = 1;
    if px > bx_max {
        status = 0;
    } else if px < bx_min {
        status = 2;
    }

    if py > by_max {
        status += 6;
    } else if py >= by_min {
        status += 3;
    }

    if status == 4 {
        return None;
    }

    match status {
        0 => Some((Vec2::new(bx_min, by_min), Vec2::new(bx_max, by_max))),
        1 => Some((Vec2::new(bx_min, by_min), Vec2::new(bx_max, by_min))),
        2 => Some((Vec2::new(bx_min, by_max), Vec2::new(bx_max, by_min))),
        3 => Some((Vec2::new(bx_max, by_max), Vec2::new(bx_max, by_min))),
        5 => Some((Vec2::new(bx_min, by_max), Vec2::new(bx_min, by_min))),
        6 => Some((Vec2::new(bx_min, by_max), Vec2::new(bx_max, by_min))),
        7 => Some((Vec2::new(bx_min, by_max), Vec2::new(bx_max, by_max))),
        8 => Some((Vec2::new(bx_min, by_min), Vec2::new(bx_max, by_max))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shadow_test_app(caster_visibility: Visibility) -> (App, Entity, Entity) {
        let mut app = App::new();
        app.insert_resource(Assets::<Mesh>::default())
            .insert_resource(Assets::<ColorMaterial>::default())
            .insert_resource(MapData::new(0, 3, 3))
            .add_systems(Update, shadow_casting_system);

        let player = app
            .world_mut()
            .spawn((
                Player {
                    name: "test player".to_string(),
                    movement_accumulator: Vec2::ZERO,
                },
                Transform::from_xyz(14.0, 16.0, 1.0),
            ))
            .id();
        let caster = app
            .world_mut()
            .spawn((
                ShadowCaster {
                    shadow_entity: None,
                },
                Transform::from_xyz(42.0, 16.0, 0.2),
                caster_visibility,
            ))
            .id();

        (app, player, caster)
    }

    #[test]
    fn returns_none_when_player_is_inside_caster_bounds() {
        let data = calculate_soft_shadow_mesh_data(14.0, 16.0, 0.0, 28.0, 0.0, 32.0);
        assert!(data.is_none());
    }

    #[test]
    fn generates_twelve_vertices_with_soft_penumbra() {
        let (positions, colors) =
            calculate_soft_shadow_mesh_data(14.0, 16.0, 28.0, 56.0, 0.0, 32.0)
                .expect("expected shadow geometry");
        assert_eq!(positions.len(), 12);
        assert_eq!(colors[8][3], 0.0);
        assert_eq!(colors[11][3], 0.0);
    }

    #[test]
    fn creates_and_reuses_shadow_mesh_entity() {
        let (mut app, player, caster) = shadow_test_app(Visibility::Inherited);
        app.update();

        let shadow_entity = app
            .world()
            .get::<ShadowCaster>(caster)
            .and_then(|c| c.shadow_entity)
            .expect("shadow entity should spawn");

        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation
            .y += 4.0;
        app.update();

        let same_entity = app
            .world()
            .get::<ShadowCaster>(caster)
            .and_then(|c| c.shadow_entity);
        assert_eq!(same_entity, Some(shadow_entity));
    }
}
