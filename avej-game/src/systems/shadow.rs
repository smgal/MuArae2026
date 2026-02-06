use bevy::prelude::*;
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

#[derive(Bundle)]
struct DebugShadowBundle {
    mesh: Mesh2d,
    shadow_mesh: ShadowMesh,
    transform: Transform,
    // material: MeshMaterial2d<ColorMaterial>, // Commented out to isolate Mesh2d
}

pub fn shadow_casting_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    player_query: Query<&Transform, With<Player>>,
    mut caster_query: Query<(Entity, &Transform, &mut ShadowCaster)>,
) {
    let player_transform = match player_query.iter().next() {
        Some(p) => p,
        None => return,
    };
    
    let px = player_transform.translation.x;
    let py = player_transform.translation.y;

    for (caster_entity, caster_trans, mut caster) in caster_query.iter_mut() {
        // Optimization: Distance check
        if caster_trans.translation.distance_squared(player_transform.translation) > 800.0 * 800.0 {
             continue;
        }

        // If shadow already exists, skipping update for Sprite fallback (static shadow)
        if caster.shadow_entity.is_some() {
            continue;
        }

        let bx_min = caster_trans.translation.x - BLOCK_W_SIZE / 2.0;
        let bx_max = caster_trans.translation.x + BLOCK_W_SIZE / 2.0;
        let by_min = caster_trans.translation.y - BLOCK_H_SIZE / 2.0;
        let by_max = caster_trans.translation.y + BLOCK_H_SIZE / 2.0;

        // Still running calculation logic to verify it works (even if unused for sprite)
        if let Some(_verts) = calculate_shadow_vertices(px, py, bx_min, bx_max, by_min, by_max) {
             // Spawn new shadow
             let shadow_id = commands.spawn((
                 Sprite {
                     color: Color::BLACK.with_alpha(0.5),
                     custom_size: Some(Vec2::new(BLOCK_W_SIZE, BLOCK_H_SIZE)),
                     ..default()
                 },
                 Transform::from_translation(Vec3::new(0.0, 0.0, -0.1)),
                 Shadow,
                 crate::components::MapEntity,
             )).id();

             commands.entity(caster_entity).add_child(shadow_id);
             caster.shadow_entity = Some(shadow_id);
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
    
    if py < by_min { 
        // Below
    } else if py > by_max {
        // Above
        status += 6; 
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
    
    let center = Vec2::new((bx_min + bx_max)/2.0, (by_min + by_max)/2.0);
    
    let l0 = [v0.x - center.x, v0.y - center.y, 0.0];
    let l1 = [v1.x - center.x, v1.y - center.y, 0.0];
    let l2 = [v2.x - center.x, v2.y - center.y, 0.0];
    let l3 = [v3.x - center.x, v3.y - center.y, 0.0];
    
    Some(vec![
        l0, l1, l2, 
        l0, l2, l3  
    ])
}
