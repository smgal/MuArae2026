use crate::components::Player;
use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
use crate::resources::MapData;
use bevy::asset::RenderAssetUsages; // Defined in bevy_asset
use bevy::mesh::Mesh2d;
use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;

#[derive(Component)]
pub struct ShadowCaster {
    pub shadow_entity: Option<Entity>,
}

#[derive(Component)]
pub struct Shadow;

pub fn shadow_casting_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    // Ref<T>로 플레이어 이동 여부를 변경 감지
    player_query: Query<Ref<Transform>, With<Player>>,
    mut caster_query: Query<(Ref<Transform>, Ref<Visibility>, &mut ShadowCaster), Without<Shadow>>,
    mut shadow_query: Query<(&Mesh2d, &mut Visibility), (With<Shadow>, Without<ShadowCaster>)>,
    map_data: Res<MapData>,
    // 매 프레임 새로 만들던 동일한 검정 머티리얼을 한 번만 생성해 공유
    mut shadow_material: Local<Option<Handle<ColorMaterial>>>,
) {
    let player_transform = match player_query.iter().next() {
        Some(p) => p,
        None => return,
    };

    // 그림자 형상은 (1) 플레이어 위치 (2) caster 집합/위치 (3) caster 가시성에 의존한다.
    // caster 추가/제거는 항상 맵 타일 변경(refresh_tile_sprite_at) 경로에서 발생하므로
    // MapData 변경과 동행한다. process_map_visibility_system이 caster를 숨겼을 때도
    // 즉시 반영한다.
    let global_input_changed = player_transform.is_changed() || map_data.is_changed();
    let caster_input_changed = !global_input_changed
        && caster_query
            .iter()
            .any(|(transform, visibility, _)| transform.is_changed() || visibility.is_changed());
    if !global_input_changed && !caster_input_changed {
        return;
    }

    // Original Dynamic Mesh Logic
    let px = player_transform.translation.x;
    let py = player_transform.translation.y;

    for (caster_trans, caster_visibility, mut caster) in caster_query.iter_mut() {
        // 시야 마스크 밖 caster는 계산하지 않고, 기존 엔티티는 재사용을 위해 숨겨 둔다.
        if *caster_visibility == Visibility::Hidden {
            if let Some(shadow_entity) = caster.shadow_entity {
                if let Ok((_, mut shadow_visibility)) = shadow_query.get_mut(shadow_entity) {
                    if *shadow_visibility != Visibility::Hidden {
                        *shadow_visibility = Visibility::Hidden;
                    }
                } else {
                    // 외부에서 그림자 엔티티가 제거된 경우 다음 표시 시 복구한다.
                    caster.shadow_entity = None;
                }
            }
            continue;
        }

        // Use the caster's Transform directly - it already has Y-flip applied!
        let caster_x = caster_trans.translation.x;
        let caster_y = caster_trans.translation.y;

        let (bx_min, bx_max, by_min, by_max) = (
            caster_x - TILE_WIDTH / 2.0,
            caster_x + TILE_WIDTH / 2.0,
            caster_y - TILE_HEIGHT / 2.0,
            caster_y + TILE_HEIGHT / 2.0,
        );

        if let Some(vertices) = calculate_shadow_vertices(px, py, bx_min, bx_max, by_min, by_max) {
            if let Some(shadow_entity) = caster.shadow_entity {
                if let Ok((mesh_2d, mut shadow_visibility)) = shadow_query.get_mut(shadow_entity) {
                    if let Some(mesh) = meshes.get_mut(&mesh_2d.0) {
                        update_shadow_mesh(mesh, &vertices);
                        if *shadow_visibility != Visibility::Inherited {
                            *shadow_visibility = Visibility::Inherited;
                        }
                        continue;
                    }

                    // Strong handle이므로 일반적으로 일어나지 않지만, asset이 외부에서
                    // 제거된 경우에는 엔티티를 유지한 채 메시만 복구한다.
                    let replacement_handle = meshes.add(create_shadow_mesh(&vertices));
                    commands
                        .entity(shadow_entity)
                        .insert(Mesh2d(replacement_handle));
                    if *shadow_visibility != Visibility::Inherited {
                        *shadow_visibility = Visibility::Inherited;
                    }
                    continue;
                }

                // 저장된 ID가 더 이상 유효한 그림자를 가리키지 않으면 아래에서 재생성한다.
                caster.shadow_entity = None;
            }

            // Shadow is independent entity (not child) since vertices are in world coordinates.
            // Mesh asset/entity creation happens only on the first visible frame for this caster.
            let mesh_handle = meshes.add(create_shadow_mesh(&vertices));
            let mat_handle = shadow_material
                .get_or_insert_with(|| materials.add(ColorMaterial::from(Color::BLACK)))
                .clone();
            let shadow_id = commands
                .spawn((
                    Mesh2d(mesh_handle),
                    MeshMaterial2d(mat_handle),
                    Transform::from_translation(Vec3::new(0.0, 0.0, 0.1)), // Z for render order only
                    GlobalTransform::default(),
                    Visibility::Inherited,
                    InheritedVisibility::default(),
                    ViewVisibility::default(),
                    Shadow,
                    crate::components::MapEntity,
                ))
                .id();

            // Do NOT add as child - shadow uses absolute world coordinates
            caster.shadow_entity = Some(shadow_id);
        } else {
            // 플레이어가 caster 내부에 있어 실루엣이 없을 때도 재사용을 위해 숨겨 둔다.
            if let Some(shadow_entity) = caster.shadow_entity {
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
}

fn create_shadow_mesh(vertices: &[[f32; 3]]) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        // 플레이어가 움직일 때 Assets<Mesh>에서 정점을 계속 갱신해야 하므로
        // MAIN_WORLD 보존이 필요하다. 기본값은 MAIN_WORLD | RENDER_WORLD이다.
        RenderAssetUsages::default(),
    );
    update_shadow_mesh(&mut mesh, vertices);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; vertices.len()]);
    mesh
}

fn update_shadow_mesh(mesh: &mut Mesh, vertices: &[[f32; 3]]) {
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices.to_vec());
}

// Ported MakeShadow Logic
fn calculate_shadow_vertices(
    px: f32,
    py: f32,
    bx_min: f32,
    bx_max: f32,
    by_min: f32,
    by_max: f32,
) -> Option<[[f32; 3]; 6]> {
    let mut status = 1; // Center X

    if px > bx_max {
        status = 0;
    }
    // Right
    else if px < bx_min {
        status = 2;
    } // Left

    // Bevy: Y축이 위로 증가 (원본 Direct3D와 반대)
    if py > by_max {
        // Above (Bevy: Y가 클수록 위)
        status += 6;
    } else if py < by_min {
        // Below (Bevy: Y가 작을수록 아래)
    } else {
        // Center Y
        status += 3;
    }

    if status == 4 {
        return None;
    }

    let (v0, v3) = match status {
        0 => (Vec2::new(bx_min, by_min), Vec2::new(bx_max, by_max)),
        1 => (Vec2::new(bx_min, by_min), Vec2::new(bx_max, by_min)),
        2 => (Vec2::new(bx_min, by_max), Vec2::new(bx_max, by_min)),
        3 => (Vec2::new(bx_max, by_max), Vec2::new(bx_max, by_min)),
        5 => (Vec2::new(bx_min, by_max), Vec2::new(bx_min, by_min)),
        6 => (Vec2::new(bx_min, by_max), Vec2::new(bx_max, by_min)),
        7 => (Vec2::new(bx_min, by_max), Vec2::new(bx_max, by_max)),
        8 => (Vec2::new(bx_min, by_min), Vec2::new(bx_max, by_max)),
        _ => return None,
    };

    let chara = Vec2::new(px, py);
    let v1 = chara + (v0 - chara) * 1500.0;
    let v2 = chara + (v3 - chara) * 1500.0;

    // Original uses absolute world coordinates (not center-relative)
    // Bevy requires Float32x3 format, but Z=0 keeps mesh planar (2D)
    Some([
        [v0.x, v0.y, 0.0],
        [v1.x, v1.y, 0.0],
        [v2.x, v2.y, 0.0],
        [v0.x, v0.y, 0.0],
        [v2.x, v2.y, 0.0],
        [v3.x, v3.y, 0.0],
    ])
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
        let vertices = calculate_shadow_vertices(14.0, 16.0, 0.0, 28.0, 0.0, 32.0);

        assert!(vertices.is_none());
    }

    #[test]
    fn creates_two_triangles_from_nearest_edge() {
        let vertices = calculate_shadow_vertices(14.0, -10.0, 0.0, 28.0, 0.0, 32.0)
            .expect("a player below the caster should create a shadow");

        assert_eq!(vertices.len(), 6);
        assert_eq!(vertices[0], [0.0, 0.0, 0.0]);
        assert_eq!(vertices[3], vertices[0]);
        assert_eq!(vertices[5], [28.0, 0.0, 0.0]);
    }

    #[test]
    fn projects_far_vertices_away_from_player() {
        let vertices = calculate_shadow_vertices(0.0, 50.0, 10.0, 20.0, 30.0, 40.0)
            .expect("a player above-left of the caster should create a shadow");

        assert_eq!(vertices[0], [10.0, 30.0, 0.0]);
        assert_eq!(vertices[5], [20.0, 40.0, 0.0]);
        assert!(vertices[1][0] > vertices[0][0]);
        assert!(vertices[1][1] < vertices[0][1]);
        assert!(vertices[2][0] > vertices[5][0]);
        assert!(vertices[2][1] < vertices[5][1]);
    }

    #[test]
    fn reuses_the_same_mesh_asset_while_the_player_moves() {
        let (mut app, player, caster) = shadow_test_app(Visibility::Inherited);

        app.update();
        let first_shadow = app
            .world()
            .get::<ShadowCaster>(caster)
            .and_then(|caster| caster.shadow_entity)
            .expect("a visible caster should create one shadow entity");
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 1);

        app.world_mut()
            .get_mut::<Transform>(player)
            .expect("player transform")
            .translation
            .x += 2.0;
        app.update();

        let second_shadow = app
            .world()
            .get::<ShadowCaster>(caster)
            .and_then(|caster| caster.shadow_entity)
            .expect("the shadow entity should be retained");
        assert_eq!(first_shadow, second_shadow);
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 1);
    }

    #[test]
    fn hidden_caster_does_not_allocate_a_shadow_mesh() {
        let (mut app, _, caster) = shadow_test_app(Visibility::Hidden);

        app.update();

        assert!(app
            .world()
            .get::<ShadowCaster>(caster)
            .is_some_and(|caster| caster.shadow_entity.is_none()));
        assert!(app.world().resource::<Assets<Mesh>>().is_empty());
    }
}
