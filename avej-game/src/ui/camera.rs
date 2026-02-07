use bevy::prelude::*;
// use bevy::window::WindowResized; // Removing unused import
// use bevy::ecs::event::EventReader; // Removing broken import
// use bevy::render::camera::Viewport; // Avoid private struct error

pub fn update_camera_viewport(
    // Check if window changed. Use logic: if any window changed, update all cameras.
    window_changed_query: Query<Entity, Changed<Window>>,
    windows: Query<&Window>,
    // Only update MainCamera (Map View). UI Camera should remain full screen.
    mut camera_query: Query<&mut Camera, (With<Camera2d>, With<crate::components::MainCamera>)>,
) {
    let window_changed = !window_changed_query.is_empty();
    // Also update if camera has no viewport (first run)
    let needs_update = window_changed || camera_query.iter().any(|c| c.viewport.is_none());
    
    if needs_update {
        if let Ok(window) = windows.single() {
            let physical_width = window.resolution.physical_width();
            let physical_height = window.resolution.physical_height();
            
            // ... (rest is same)

            let viewport_width = physical_width / 2;
            let viewport_height = (physical_height as f32 * 0.8) as u32; // 80% Height
            
            // Confirmed: Bevy Viewport physical_position uses Top-Left origin (like winit).
            // So for Top-Left quadrant, y should be 0.
            let x = 0;
            let y = 0;

            for mut camera in &mut camera_query {
                // Use default() to construct Viewport and modify it, avoiding explicit import if possible
                let mut viewport = camera.viewport.clone().unwrap_or_default();
                viewport.physical_position = UVec2::new(x, y);
                viewport.physical_size = UVec2::new(viewport_width, viewport_height);
                camera.viewport = Some(viewport);
            }
        }
    }
}
