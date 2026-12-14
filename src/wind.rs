//! Model-space bending driven by a travelling wind field. Sample the
//! slow oscillators once per plant, not once per leaf vertex or cascade.
use glam::{Mat4, Vec2, Vec3, Vec3Swizzles, Vec4, Vec4Swizzles};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plant {
    Tree,
    Frond,
    Blade,
}

impl Plant {
    // A cutout alone could be a fence. Opt in only single-plant models
    // with a plant name and at least one leaf material. Bark shares the
    // same height, pivot and wind as all the other parts of a tree.
    pub fn named(path: &str) -> Option<Self> {
        let name = Path::new(path).file_stem()?.to_str()?;
        match name
            .split(['_', '-', '.', ' '])
            .next()?
            .to_ascii_lowercase()
            .as_str()
        {
            "tree" | "pine" | "oak" | "birch" | "spruce" => Some(Self::Tree),
            "fern" | "flower" | "bush" | "shrub" => Some(Self::Frond),
            "grass" | "reed" => Some(Self::Blade),
            _ => None,
        }
    }

    // Maximum primary bend, angular frequency, detail amplitude.
    fn response(self) -> (f32, f32, f32) {
        match self {
            Self::Tree => (0.032, 1.63, 0.009),
            Self::Frond => (0.16, 3.45, 0.058),
            Self::Blade => (0.27, 5.3, 0.086),
        }
    }

    pub fn bend(self, model: Mat4, seconds: f64) -> Vec4 {
        // Follow the cloud drift (+X, -Z) with slower near-ground gusts.
        let direction = Vec2::new(3., -1.).normalize();
        let root = model.w_axis.xz();
        let (strength, rate, detail) = self.response();
        let drift = seconds - f64::from(root.dot(direction)) / 3.4;
        let seed = f64::from(root.dot(Vec2::new(1.73, 2.31)));
        let wave = (1.13 * drift + 0.78 * (0.67 * drift + seed * 0.04).sin()).sin();
        let gust = (0.5 + 0.5 * wave).powi(2) as f32;
        let sway = (seconds * f64::from(rate) + seed).sin() as f32;
        let cross = (1.89 * drift + 0.28 * seed).sin() as f32;
        let along = 0.17 + 0.53 * gust + (0.11 + 0.13 * gust) * sway;
        let wind = strength * (direction * along + direction.perp() * (0.19 * cross));
        // Undo the plant's yaw so differently oriented models lean together.
        let local = |axis: Vec4| axis.xz().normalize_or_zero().dot(wind);
        let phase = (seconds * f64::from(rate) * 2.74 + seed).rem_euclid(std::f64::consts::TAU);
        Vec4::new(
            local(model.x_axis),
            local(model.z_axis),
            phase as f32,
            detail * (0.35 + 0.65 * gust),
        )
    }

    // Conservative bounds of both rotations in geometry.wgsl, independent
    // of time. Wind must not make an object pop at a frustum or cascade edge.
    pub fn padding(self, min: Vec3, max: Vec3) -> Vec3 {
        let (strength, _, detail) = self.response();
        let tilt = strength + 1.5 * detail;
        let radius = min.abs().max(max.abs()).xz().length();
        let lateral = tilt * (max.y.max(0.) + 0.5 * tilt * radius);
        let vertical = tilt * (radius + 0.5 * tilt * max.y.max(0.));
        Vec3::new(lateral, vertical, lateral)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plant_names_select_a_response() {
        assert_eq!(Plant::named("assets/nature/pine.glb"), Some(Plant::Tree));
        assert_eq!(Plant::named("assets/Grass_02.gltf"), Some(Plant::Blade));
        assert_eq!(Plant::named("assets/fern.glb"), Some(Plant::Frond));
        assert_eq!(Plant::named("assets/forest/fence.glb"), None);
    }

    #[test]
    fn wind_has_a_world_direction_and_bounded_gusts() {
        let turn = Mat4::from_rotation_y(1.3) * Mat4::from_scale(Vec3::splat(2.));
        for plant in [Plant::Tree, Plant::Frond, Plant::Blade] {
            let (strength, _, detail) = plant.response();
            let mut peak = 0_f32;
            let mut lull = strength;
            for i in 0..600 {
                let t = f64::from(i) / 30.;
                let a = plant.bend(Mat4::IDENTITY, t);
                let b = plant.bend(turn, t);
                let world = turn.transform_vector3(Vec3::new(b.x, 0., b.y)) * 0.5;
                assert!((world.xz() - a.xy()).length() < 1e-6);
                let amount = world.length();
                peak = peak.max(amount);
                lull = lull.min(amount);
                assert!(amount <= strength && b.w <= detail);
            }
            assert!(peak > 0.65 * strength && lull < 0.2 * strength);
        }
    }
}
