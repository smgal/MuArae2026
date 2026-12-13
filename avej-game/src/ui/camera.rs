use crate::ui::layout::MapViewMarker;
use bevy::camera::Viewport;
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

pub fn update_camera_viewport(
    // 창 크기 변경 감지
    windows: Query<&Window>,
    // 맵 출력 영역 노드 감지.
    // Bevy 0.18 UI는 레이아웃을 `UiGlobalTransform`에 기록한다 (일반 `GlobalTransform`은 갱신되지 않음).
    map_view_query: Query<(&ComputedNode, &UiGlobalTransform), With<MapViewMarker>>,
    // 메인 카메라 (맵 렌더링용)
    mut camera_query: Query<&mut Camera, (With<Camera2d>, With<crate::components::MainCamera>)>,
) {
    let window = match windows.single() {
        Ok(w) => w,
        Err(_) => return,
    };

    let Ok((node, transform)) = map_view_query.single() else {
        return;
    };

    let physical_width = window.resolution.physical_width() as f32;
    let physical_height = window.resolution.physical_height() as f32;

    // `ComputedNode::size()`와 `UiGlobalTransform` 모두 이미 물리 픽셀 단위다.
    // (예전 코드는 여기에 scale_factor를 또 곱해 이중 스케일링 → 뷰포트가 렌더 타겟을 초과하며 wgpu panic)
    // UiGlobalTransform translation은 노드의 "중심"을, 렌더 타겟의 좌상단을 원점으로 +y 아래 방향으로 나타낸다.
    // 뷰포트 좌표계(좌상단 원점, +y 아래)와 동일하므로 오프셋 없이 중심→좌상단만 변환하면 된다.
    let size = node.size();
    let center = transform.translation;

    let left = center.x - size.x / 2.0;
    let top = center.y - size.y / 2.0;

    // 렌더 타겟을 벗어나지 않도록 클램프 (wgpu는 viewport가 타겟 경계를 넘으면 panic).
    let phys_w = physical_width.max(1.0) as u32;
    let phys_h = physical_height.max(1.0) as u32;

    let x = (left.round().max(0.0) as u32).min(phys_w.saturating_sub(1));
    let y = (top.round().max(0.0) as u32).min(phys_h.saturating_sub(1));
    // 픽셀-정확(pixel-exact) 직교 투영을 위해 뷰포트 폭·높이를 짝수 픽셀로 맞춘다.
    // 홀수 크기(예: 647)면 직교 투영 경계가 ±0.5px 어긋나 모든 스프라이트 경계가 반픽셀 밀린다.
    let raw_w = (size.x.round().max(2.0) as u32).min(phys_w - x);
    let raw_h = (size.y.round().max(2.0) as u32).min(phys_h - y);
    let width = (raw_w & !1).max(2).min(phys_w - x);
    let height = (raw_h & !1).max(2).min(phys_h - y);

    for mut camera in &mut camera_query {
        let current = camera.viewport.as_ref();
        if current.is_none_or(|v| {
            v.physical_position != UVec2::new(x, y) || v.physical_size != UVec2::new(width, height)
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
