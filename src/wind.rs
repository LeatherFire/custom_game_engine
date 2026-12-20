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

    #[cfg(test)]
    pub fn bend(self, model: Mat4, seconds: f64) -> Vec4 {
        self.bend_at(model, seconds, model.w_axis.truncate().as_dvec3())
    }

    pub fn bend_at(self, model: Mat4, seconds: f64, position: glam::DVec3) -> Vec4 {
        // Follow the cloud drift (+X, -Z) with slower near-ground gusts.
        let direction = Vec2::new(3., -1.).normalize();
        let root = position.as_vec3().xz();
        let (strength, rate, detail) = self.response();
        let dot = |axis: Vec2| {
            if root.abs().max_element() <= 100. {
                f64::from(root.dot(axis))
            } else {
                position.x * f64::from(axis.x) + position.z * f64::from(axis.y)
            }
        };
        let drift = seconds - dot(direction) / 3.4;
        let seed = dot(Vec2::new(1.73, 2.31));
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
        self.sweep(min.abs().max(max.abs()).xz().length(), max.y)
    }

    fn sweep(self, radius: f32, top: f32) -> Vec3 {
        let (strength, _, detail) = self.response();
        let tilt = strength + 1.5 * detail;
        let lateral = tilt * (top.max(0.) + 0.5 * tilt * radius);
        let vertical = tilt * (radius + 0.5 * tilt * top.max(0.));
        Vec3::new(lateral, vertical, lateral)
    }
}

// Tighter per-frame bound for the eye and for volatile shadow draws.
// Both bend and flex in plant_tilt lie in [0,1]. Bound each horizontal
// component separately, then apply the quadratic terms of tilt_vector.
// Never use this to decide whether a shadow map can stay cached.
pub fn pose_padding(min: Vec3, max: Vec3, wind: Vec4) -> Vec3 {
    let tilt = wind.xy().abs() + wind.w.abs();
    let top = max.y.max(0.);
    let d = tilt.dot(min.abs().max(max.abs()).xz());
    let lateral = tilt * (top + 0.5 * d);
    Vec3::new(lateral.x, d + 0.5 * top * tilt.length_squared(), lateral.y) + Vec3::splat(0.0001)
}

/// Four vertical bands per tree part, covering trunk and tapered crowns.
/// The convex hull of all bands covers triangles crossing band boundaries.
pub struct TreeBounds {
    center: Vec4,
    half_height: Vec4,
    radius: Vec4,
}

impl TreeBounds {
    pub fn new(vertices: &[crate::mesh::Vertex], bottom: f32, top: f32) -> Self {
        let step = ((top - bottom) * 0.25).max(1e-6);
        let mut radius = Vec4::ZERO;
        for v in vertices {
            let p = Vec3::from(v.position);
            let i = (((p.y - bottom) / step) as usize).min(3);
            radius[i] = radius[i].max(p.xz().length());
        }
        let center = Vec4::splat(bottom) + Vec4::new(0.5, 1.5, 2.5, 3.5) * step;
        let mut half_height = Vec4::splat(step * 0.5);
        for i in 0..4 {
            let pad = Plant::Tree.sweep(radius[i], center[i] + half_height[i]);
            radius[i] += pad.x + 1e-4;
            half_height[i] += pad.y + 1e-4;
        }
        Self {
            center,
            half_height,
            radius,
        }
    }

    pub fn span(&self, axis: Vec4) -> (f32, f32) {
        let mid = self.center * axis.y + Vec4::splat(axis.w);
        let extent = self.half_height * axis.y.abs() + self.radius * axis.xz().length();
        ((mid - extent).min_element(), (mid + extent).max_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pose_encloses_tilt_vector_at_flutter_extrema() {
        let min = Vec3::new(-0.7, -0.5, -0.45);
        let max = Vec3::new(0.1, 2., 0.9);
        for plant in [Plant::Tree, Plant::Blade, Plant::Frond] {
            for step in 0..32 {
                let m = Mat4::from_rotation_y(step as f32 * 0.61);
                let wind = plant.bend(m, step as f64 * 0.37);
                let pad = pose_padding(min, max, wind);
                for sign in [
                    Vec2::ONE,
                    Vec2::NEG_ONE,
                    Vec2::new(-1., 1.),
                    Vec2::new(1., -1.),
                ] {
                    let tilt = wind.xy() + wind.w * sign;
                    for p in [
                        max,
                        Vec3::new(min.x, max.y, min.z),
                        max.with_x(min.x),
                        max.with_z(min.z),
                    ] {
                        let d = tilt.dot(p.xz());
                        let dx = tilt * (p.y - 0.5 * d);
                        let dy = d + 0.5 * p.y * tilt.length_squared();
                        assert!(Vec3::new(dx.x, dy, dx.y).abs().cmple(pad).all());
                    }
                }
            }
        }
    }

    #[test]
    fn only_plant_names_select_a_response() {
        assert_eq!(Plant::named("assets/nature/pine.glb"), Some(Plant::Tree));
        assert_eq!(Plant::named("assets/Grass_02.gltf"), Some(Plant::Blade));
        assert_eq!(Plant::named("assets/fern.glb"), Some(Plant::Frond));
        assert_eq!(Plant::named("assets/forest/fence.glb"), None);
    }

    // Q03-B · Bugünkü ad bağımlılığını ölç. İçerik tabanlı seçim gelince
    // iki yolun aynı tepkiyi üretmesini burada ve görüntü deneyinde doğrula.
    #[test]
    fn q03_fern_name_changes_wind_and_lod() {
        use crate::{lod, mesh};
        let path = "assets/nature/fern.glb";
        let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
        let parts = mesh::load(&bytes, |_| None).unwrap();
        assert_eq!(parts.len(), 1);
        let part = &parts[0];
        let m = &part.material;
        assert!(part.skin.is_none() && m.double_sided && m.alpha_cutoff >= 0.);
        assert!(m.coat[0] == 0. && m.transmission == 0. && m.metallic < 0.02);
        let height = part
            .vertices
            .iter()
            .map(|v| v.position[1])
            .fold(0., f32::max);
        assert!(height > 1e-5);

        // Tek bir çözülmüş geometri. Yalnız sınıflandırıcıya verilen yol değişir.
        let original = Plant::named(path);
        let renamed = Plant::named("assets/nature/specimen.glb");
        assert_eq!(original, Some(Plant::Frond));
        assert_eq!(renamed, None);
        let peak = |plant: Option<Plant>| {
            (0..180)
                .map(|i| {
                    plant.map_or(0., |kind| {
                        kind.bend(Mat4::IDENTITY, f64::from(i) / 60.).xy().length()
                    })
                })
                .fold(0., f32::max)
        };
        assert!(peak(original) > 0. && peak(renamed) == 0.);

        let mut indices = part.indices.clone();
        let levels = lod::build(
            &part.vertices,
            &mut indices,
            (original.unwrap(), height),
            &lod::seams(&parts)[0],
        );
        let base = part.indices.len() / 3;
        let counts = levels.map(|range| range.len() / 3);
        assert!(counts.last().unwrap() < &base);
        assert!(lod::rigid::extent(&parts).is_none());
        println!(
            "Q03 fern · height={height:.6} · peak={:.6}/{:.6} · triangles={base} → {counts:?}",
            peak(original),
            peak(renamed),
        );
    }

    #[test]
    fn tapered_bounds_cover_wind_and_triangles_between_bands() {
        use bytemuck::Zeroable;
        let points = [
            Vec3::new(-2., 0., 0.),
            Vec3::new(0., 2., 1.),
            Vec3::new(0.1, 8., -0.2),
        ];
        let vertices = points.map(|p| crate::mesh::Vertex {
            position: p.to_array(),
            ..crate::mesh::Vertex::zeroed()
        });
        let bounds = TreeBounds::new(&vertices, 0., 8.);
        let axis = Vec4::new(1., 0.5, 0., -2.);
        let (lo, hi) = bounds.span(axis);
        // A box would reach 4. The sloped plane misses the narrower tip.
        assert!(hi < 3.);
        for p in points {
            let pad = Plant::Tree.sweep(p.xz().length(), p.y);
            for sign in [-1., 1.] {
                let value = axis.dot((p + sign * pad).extend(1.));
                assert!((lo..=hi).contains(&value));
            }
        }
        assert!(lo < 0. && hi > 0.);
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
