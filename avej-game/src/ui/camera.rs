use crate::ui::layout::MapViewMarker;
use bevy::camera::Viewport;
use bevy::prelude::*;

pub fn update_camera_viewport(
    // 창 크기 변경 감지
    windows: Query<&Window>,
    // 맵 출력 영역 노드 감지
    map_view_query: Query<(&ComputedNode, &GlobalTransform), With<MapViewMarker>>,
    // 메인 카메라 (맵 렌더링용)
    mut camera_query: Query<&mut Camera, (With<Camera2d>, With<crate::components::MainCamera>)>,
) {
    let window = match windows.single() {
        Ok(w) => w,
        Err(_) => return,
    };

    if let Ok((node, transform)) = map_view_query.single() {
        let scale = window.scale_factor() as f32;
        let physical_width = window.resolution.physical_width() as f32;
        let physical_height = window.resolution.physical_height() as f32;

        let logical_size = node.size();
        let logical_center = transform.translation().xy();

        let physical_center_x = (logical_center.x * scale) + (physical_width / 2.0);
        let physical_center_y = (-logical_center.y * scale) + (physical_height / 2.0);

        let physical_size_x = logical_size.x * scale;
        let physical_size_y = logical_size.y * scale;

        let x_base = (physical_center_x - physical_size_x / 2.0).round() as i32;
        let y = (physical_center_y - physical_size_y / 2.0).round() as u32;

        // User feedback: The starting X is (screen_x - view_x) / 2 instead of 0.
        // We subtract this offset to align it correctly to the left.
        let screen_x = physical_width as i32;
        let view_x = physical_size_x as i32;
        let x_offset = (screen_x - view_x) / 2;
        let x = (x_base - x_offset).max(0) as u32;

        let width = physical_size_x.round() as u32;
        let height = physical_size_y.round() as u32;

        for mut camera in &mut camera_query {
            let current = camera.viewport.as_ref();
            if current.map_or(true, |v| {
                v.physical_position != UVec2::new(x, y)
                    || v.physical_size != UVec2::new(width, height)
            }) {
                println!(
                    "#### Camera viewport updated: ({}, {}) - ({}, {})",
                    x, y, width, height
                );
                camera.viewport = Some(Viewport {
                    physical_position: UVec2::new(x, y),
                    physical_size: UVec2::new(width, height),
                    depth: 0.0..1.0,
                });
            }
        }
    }
}
