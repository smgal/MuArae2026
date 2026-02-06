use bevy::prelude::*;
use crate::components::Player;

/// 그림자 투사체 컴포넌트 (벽 등)
#[derive(Component)]
pub struct ShadowCaster {
    pub tile_x: i32,
    pub tile_y: i32,
}

/// 생성된 그림자 엔티티 태그
#[derive(Component)]
pub struct Shadow;

/// 그림자 시스템
/// 플레이어 위치에 따라 ShadowCaster들의 그림자를 생성/업데이트합니다.
pub fn shadow_casting_system(
    mut commands: Commands,
    player_query: Query<&Transform, With<Player>>,
    caster_query: Query<(&Transform, &ShadowCaster)>,
    // 기존 그림자를 제거하고 다시 그리기 위해 쿼리
    shadow_query: Query<Entity, With<Shadow>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let player_transform = match player_query.iter().next() {
        Some(t) => t,
        None => return,
    };

    // 기존 그림자 모두 제거 (매 프레임 재생성 - 최적화 필요 시 수정)
    for entity in shadow_query.iter() {
        commands.entity(entity).despawn();
    }

    let player_pos = player_transform.translation.truncate(); // Vec2

    // Shadow Material
    let shadow_material = materials.add(ColorMaterial::from(Color::BLACK));

    for (caster_transform, caster_info) in caster_query.iter() {
        let caster_pos = caster_transform.translation.truncate();
        
        // Cull distant shadows
        if player_pos.distance(caster_pos) > 600.0 {
            continue;
        }

        // Only cast shadow if player is "below" the wall
        if player_pos.y > caster_pos.y {
             continue;
        }

        // Wall Dimensions (32x32)
        let tile_w = 32.0; 
        let tile_h = 32.0;
        let half_w = tile_w / 2.0;
        let half_h = tile_h / 2.0;

        // Wall Vertices (World Space)
        let tl = caster_pos + Vec2::new(-half_w, half_h); // Top Left
        let tr = caster_pos + Vec2::new(half_w, half_h);  // Top Right
        
        let shadow_len = 150.0;
        
        // Direction from player to vertices
        let dir_tl = (tl - player_pos).normalize() * shadow_len;
        let dir_tr = (tr - player_pos).normalize() * shadow_len;
        
        // Shadow Vertices
        // We order them to match Rectangle's default index order:
        // Rectangle (usually): TL, TR, BR, BL
        // Our desired quad: TL, TR, TR_Ext, TL_Ext
        // So:
        let v0 = [tl.x, tl.y, 0.0];      // Top Left
        let v1 = [tr.x, tr.y, 0.0];      // Top Right
        let v2 = [tr.x + dir_tr.x, tr.y + dir_tr.y, 0.0]; // Bottom Right (extended)
        let v3 = [tl.x + dir_tl.x, tl.y + dir_tl.y, 0.0]; // Bottom Left (extended)
        
        // Mesh from Rectangle as base (avoids Indices/RenderAssetUsages privacy issues)
        // Rectangle::new(w, h) creates a centered rect.
        // We just need the topology and indices structure, we overwrite position.
        let mut mesh = Mesh::from(Rectangle::new(1.0, 1.0));
        
        // Define vertices in the order Rectangle expects.
        // Bevy Rectangle vertices order:
        // 0: Top Right (w/2, h/2) ?
        // 1: Top Left (-w/2, h/2) ?
        // 2: Bottom Left (-w/2, -h/2) ?
        // 3: Bottom Right (w/2, -h/2) ?
        // Actually, let's just supply 4 vertices. The indices will connect 0-2-1 and 0-3-2 (example).
        // If the order is wrong, the texture/lighting might be flipped, but for solid color shadow it generally matters less,
        // unless backface culling is on. (MaterialMesh2d usually disables cull).
        // Let's assume counter-clockwise or just simple order.
        // Our v0, v1, v2, v3 are TL, TR, BR, BL.
        // Bevy Rectangle indices usually assume CCW.
        // TR, TL, BL, BR ?
        // Let's try supplying them in standard order.
        let vertices = vec![v0, v1, v2, v3];
        
        // IMPORTANT: We must match the vertex count of Rectangle (4).
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);

        // Spawn Shadow Entity
        commands.spawn((
            Mesh2d(meshes.add(mesh)),
            MeshMaterial2d(shadow_material.clone()),
            Transform::from_xyz(0.0, 0.0, 0.1), // Z: 0.1
            Shadow,
        ));
    }
}
