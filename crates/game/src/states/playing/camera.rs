use super::phases::GamePhase;
use bevy::{
    input::mouse::MouseWheel,
    picking::{hover::HoverMap, pointer::PointerId},
    prelude::*,
};

/// Consumes wheel input over the HUD without zooming the world behind it.
pub fn zoom_on_scroll(
    mut scroll: MessageReader<MouseWheel>,
    hover_map: Res<HoverMap>,
    nodes: Query<(), With<Node>>,
    next_phase: Res<NextState<GamePhase>>,
    mut cameras: Query<(&mut Transform, &mut PlayingCamera)>,
) {
    let over_ui = hover_map
        .get(&PointerId::Mouse)
        .is_some_and(|hits| hits.keys().any(|&entity| nodes.contains(entity)));
    for event in scroll.read() {
        if over_ui || matches!(*next_phase, NextState::Pending(_)) {
            continue;
        }
        for (mut transform, mut camera) in &mut cameras {
            camera.zoom(event.y);
            *transform = camera.transform();
        }
    }
}

#[derive(Component)]
pub struct PlayingCamera {
    /// Distance from focus point
    radius: f32,
    /// Horizontal rotation angle (in radians)
    azimuth: f32,
    /// Vertical rotation angle (in radians)
    elevation: f32,
}

impl PlayingCamera {
    const FOCUS: Vec3 = Vec3::ZERO;

    pub fn new() -> Self {
        Self {
            radius: 10.0,
            azimuth: 0.0,
            elevation: std::f32::consts::FRAC_PI_6, // 30°,
        }
    }

    pub fn transform(&self) -> Transform {
        let x = self.radius * self.elevation.cos() * self.azimuth.sin();
        let y = self.radius * self.elevation.sin();
        let z = self.radius * self.elevation.cos() * self.azimuth.cos();

        Transform::from_translation(Vec3::new(x, y, z)).looking_at(Self::FOCUS, Vec3::Y)
    }

    pub fn zoom(&mut self, delta: f32) {
        const ZOOM_SPEED: f32 = 0.2;
        const MIN_DISTANCE: f32 = 5.0;
        const MAX_DISTANCE: f32 = 40.0;

        self.radius -= delta * ZOOM_SPEED;
        self.radius = self.radius.clamp(MIN_DISTANCE, MAX_DISTANCE);
    }

    pub fn drag(&mut self, delta_x: f32, delta_y: f32) {
        self.azimuth -= delta_x * 0.01;
        self.elevation += delta_y * 0.01;
        self.elevation = self
            .elevation
            .clamp(0.1, std::f32::consts::FRAC_PI_2 - 0.05);
    }
}
