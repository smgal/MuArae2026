//! 월드 공간 1비트 텔레메트리 펄스 이펙트 (청동 기압계 / 진동 청진봉 / 프리즘 거울 시각화)
//! 단색 CRT 미학(Pillar 1)을 유지하며 도구 사용 시 맵 뷰포트([L2]) 위에 즉각적인 공간 피드백을 그린다.

use crate::core::config::{TILE_HEIGHT, TILE_WIDTH};
use crate::resources::{MapData, ScreenColorMask};
use bevy::prelude::*;

/// 텔레메트리 펄스 종류
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PulseKind {
    /// 청동 기압계: 확장하는 사각 기압 링 (focus_accent)
    Barometer,
    /// 진동 청진봉: 벽·그림자 너머로 번지는 음향 공명 파동 (focus_search)
    Acoustic,
    /// 프리즘 거울: 대각선 광학 십자 섬광 (primary / bright)
    Prism,
}

/// 펄스 스폰 요청 큐 (Exclusive 시스템 / MapScript에서 안전하게 푸시)
#[derive(Resource, Default)]
pub struct TelemetryPulseQueue {
    pub pending: Vec<(u32, u32, PulseKind)>,
}

impl TelemetryPulseQueue {
    pub fn push(&mut self, tile_x: u32, tile_y: u32, kind: PulseKind) {
        self.pending.push((tile_x, tile_y, kind));
    }
}

/// 활성 펄스 루트 컴포넌트
#[derive(Component)]
pub struct TelemetryPulse {
    pub kind: PulseKind,
    pub elapsed: f32,
    pub duration: f32,
}

/// 펄스 루트 아래 4변/십자 스프라이트 파츠
#[derive(Component)]
pub struct TelemetryPulseBar {
    pub role: u8, // 0=top, 1=bottom, 2=left, 3=right (or 0=horiz, 1=vert for Prism)
}

/// 큐에 쌓인 텔레메트리 펄스를 월드로 스폰하고 애니메이션·소멸 처리하는 시스템
pub fn telemetry_pulse_system(
    mut commands: Commands,
    mut queue: ResMut<TelemetryPulseQueue>,
    map_data: Res<MapData>,
    screen_color: Res<ScreenColorMask>,
    time: Res<Time>,
    mut pulse_query: Query<(Entity, &mut TelemetryPulse, &Children)>,
    mut bar_query: Query<(&TelemetryPulseBar, &mut Transform, &mut Sprite)>,
) {
    let pal = &screen_color.palette;

    // 1. 대기 중인 펄스 스폰
    for (tx, ty, kind) in queue.pending.drain(..) {
        let world_x = tx as f32 * TILE_WIDTH + TILE_WIDTH / 2.0;
        let world_y =
            (map_data.height.saturating_sub(ty + 1)) as f32 * TILE_HEIGHT + TILE_HEIGHT / 2.0;

        let (color, duration) = match kind {
            PulseKind::Barometer => (pal.focus_accent, 0.65),
            PulseKind::Acoustic => (pal.focus_search, 0.80),
            PulseKind::Prism => (pal.border_bright, 0.55),
        };

        let root = commands
            .spawn((
                Transform::from_translation(Vec3::new(world_x, world_y, 1.22)),
                Visibility::Inherited,
                TelemetryPulse {
                    kind,
                    elapsed: 0.0,
                    duration,
                },
                crate::components::MapEntity,
            ))
            .id();

        let bar_count = if kind == PulseKind::Prism { 2 } else { 4 };
        commands.entity(root).with_children(|parent| {
            for role in 0..bar_count {
                parent.spawn((
                    Sprite {
                        color,
                        custom_size: Some(Vec2::new(4.0, 2.0)),
                        ..default()
                    },
                    Transform::default(),
                    TelemetryPulseBar { role },
                ));
            }
        });
    }

    // 2. 진행 중인 펄스 갱신 및 수명 종료 시 제거
    let dt = time.delta_secs();
    for (entity, mut pulse, children) in pulse_query.iter_mut() {
        pulse.elapsed += dt;
        let t = (pulse.elapsed / pulse.duration).clamp(0.0, 1.0);
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }

        let alpha = (1.0 - t) * 0.92;
        match pulse.kind {
            PulseKind::Barometer | PulseKind::Acoustic => {
                let max_radius = if pulse.kind == PulseKind::Acoustic {
                    TILE_WIDTH * 2.4
                } else {
                    TILE_WIDTH * 1.8
                };
                let r = TILE_WIDTH * 0.45 + max_radius * t;
                let span = r * 2.0;
                let thick = if pulse.kind == PulseKind::Acoustic {
                    2.0
                } else {
                    2.5
                };
                for child in children.iter() {
                    if let Ok((bar, mut trans, mut sprite)) = bar_query.get_mut(child) {
                        sprite.color = sprite.color.with_alpha(alpha);
                        match bar.role {
                            0 => {
                                trans.translation = Vec3::new(0.0, r, 0.0);
                                sprite.custom_size = Some(Vec2::new(span, thick));
                            }
                            1 => {
                                trans.translation = Vec3::new(0.0, -r, 0.0);
                                sprite.custom_size = Some(Vec2::new(span, thick));
                            }
                            2 => {
                                trans.translation = Vec3::new(-r, 0.0, 0.0);
                                sprite.custom_size = Some(Vec2::new(thick, span));
                            }
                            _ => {
                                trans.translation = Vec3::new(r, 0.0, 0.0);
                                sprite.custom_size = Some(Vec2::new(thick, span));
                            }
                        }
                    }
                }
            }
            PulseKind::Prism => {
                // 대각선 X자 단색 프리즘 섬광
                let len = TILE_WIDTH * (0.7 + 1.5 * t);
                let thick = (3.5 * (1.0 - t)).max(1.5);
                for child in children.iter() {
                    if let Ok((bar, mut trans, mut sprite)) = bar_query.get_mut(child) {
                        sprite.color = sprite.color.with_alpha(alpha);
                        sprite.custom_size = Some(Vec2::new(len, thick));
                        let angle = if bar.role == 0 {
                            std::f32::consts::FRAC_PI_4
                        } else {
                            -std::f32::consts::FRAC_PI_4
                        };
                        trans.rotation = Quat::from_rotation_z(angle);
                    }
                }
            }
        }
    }
}
