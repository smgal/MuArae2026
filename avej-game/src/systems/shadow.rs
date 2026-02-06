use bevy::prelude::*;
use bevy::mesh::Mesh2d;
// use bevy::sprite::MeshMaterial2d; // PRELUDE HAS IT!
// use bevy::sprite::MeshMaterial2d; // PRELUDE HAS IT!
// use bevy::sprite::MeshMaterial2d; // PRELUDE HAS IT!
use bevy::asset::RenderAssetUsages; // Defined in bevy_asset
use bevy::render::render_resource::PrimitiveTopology;
use crate::components::{Player, TilePosition};

// Constants from UConfig.pas & Bevy World Scaling
const BLOCK_W_SIZE: f32 = 28.0;
const BLOCK_H_SIZE: f32 = 32.0;

#[derive(Component)]
pub struct ShadowCaster {
    pub tile_x: i32,
    pub tile_y: i32,
    pub shadow_entity: Option<Entity>,
}

#[derive(Component)]
pub struct Shadow;

// Custom component to store the mesh handle for easy querying and updates.
#[derive(Component)]
pub struct ShadowMesh(pub Handle<Mesh>);

/*
#[derive(Bundle)]
struct DebugShadowBundle {
    mesh: Mesh2d,
    shadow_mesh: ShadowMesh,
    transform: Transform,
    // material: MeshMaterial2d<ColorMaterial>, // Commented out to isolate Mesh2d
}
*/

pub fn shadow_casting_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    player_query: Query<&Transform, With<Player>>,
    mut caster_query: Query<(Entity, &Transform, &mut ShadowCaster)>,
    // shadow_query: Query<&ShadowMesh>,
) {
    let player_transform = match player_query.iter().next() {
        Some(p) => p,
        None => return,
    };
    
    // Original Dynamic Mesh Logic
    let px = player_transform.translation.x;
    let py = player_transform.translation.y;

    for (caster_entity, caster_trans, mut caster) in caster_query.iter_mut() {
        // Use the caster's Transform directly - it already has Y-flip applied!
        let caster_x = caster_trans.translation.x;
        let caster_y = caster_trans.translation.y;
        
        let (bx_min, bx_max, by_min, by_max) = (
            caster_x - BLOCK_W_SIZE / 2.0,
            caster_x + BLOCK_W_SIZE / 2.0,
            caster_y - BLOCK_H_SIZE / 2.0,
            caster_y + BLOCK_H_SIZE / 2.0,
        );
        
        if let Some(vertices) = calculate_shadow_vertices(
            px, py, 
            bx_min, bx_max, 
            by_min, by_max
        ) {
             // Create Mesh (Bevy requires Float32x3 even for 2D, but Z=0 keeps it planar)
             let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
             let positions: Vec<[f32; 3]> = vertices;
             let uvs = vec![[0.0, 0.0]; positions.len()]; // Dummy UVs
             
             mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
             mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
             
             let mesh_handle = meshes.add(mesh);
             let mat_handle = materials.add(ColorMaterial::from(Color::BLACK)); // Fully opaque black

             if let Some(shadow_entity) = caster.shadow_entity {
                  // Update existing
                  commands.entity(shadow_entity).insert((
                      Mesh2d(mesh_handle),
                      MeshMaterial2d(mat_handle),
                  ));
             } else {
                  // Shadow is independent entity (not child) since vertices are in world coordinates
                  let shadow_id = commands.spawn((
                      Mesh2d(mesh_handle),
                      MeshMaterial2d(mat_handle), 
                      Transform::from_translation(Vec3::new(0.0, 0.0, 0.1)), // Z for render order only
                      GlobalTransform::default(),
                      Visibility::default(),
                      InheritedVisibility::default(),
                      ViewVisibility::default(),
                      Shadow,
                      crate::components::MapEntity,
                  )).id();
                  
                  // Do NOT add as child - shadow uses absolute world coordinates
                  caster.shadow_entity = Some(shadow_id);
             }
        } else {
             // Hide shadow if invalid
             if let Some(shadow_entity) = caster.shadow_entity {
                  commands.entity(shadow_entity).despawn();
                  caster.shadow_entity = None;
             }
        }
    }
}

// Ported MakeShadow Logic
fn calculate_shadow_vertices(
    px: f32, py: f32, 
    bx_min: f32, bx_max: f32, 
    by_min: f32, by_max: f32 
) -> Option<Vec<[f32; 3]>> {
    let mut status = 1; // Center X
    
    if px > bx_max { status = 0; } // Right
    else if px < bx_min { status = 2; } // Left
    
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
    
    if status == 4 { return None; }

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
    Some(vec![
        [v0.x, v0.y, 0.0], 
        [v1.x, v1.y, 0.0], 
        [v2.x, v2.y, 0.0], 
        [v0.x, v0.y, 0.0], 
        [v2.x, v2.y, 0.0], 
        [v3.x, v3.y, 0.0]
    ])
}
