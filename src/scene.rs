//! One packet per frame. IDs belong to the game, entity generations to Rust.
use glam::{Mat4, Quat, Vec3};
use hecs::{Entity, World};
use std::collections::HashMap;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Shape {
    Box,
    Sphere,
    Ground,
    Model(String),
    Lantern,
}

pub struct Object {
    /// Stable batch tie-breaker, independent of ECS storage and camera distance.
    pub id: u32,
    pub lod: usize,
    pub shape: Shape,
    pub transform: Mat4,
    pub previous: Mat4,
    pub color: Vec3,
    pub metallic: f32,
    pub roughness: f32,
}

#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: Vec3,
    pub focus: Vec3,
    pub fov: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            eye: Vec3::new(1., 2.35, 6.85),
            focus: Vec3::new(0., 0.96, 0.),
            fov: 32.,
        }
    }
}

impl Camera {
    pub fn orbit(&mut self, [x, y, z, key]: [f32; 4]) {
        if x == 0. && y == 0. && z == 0. && key == 0. {
            return;
        }
        let d = self.eye - self.focus;
        let r = (d.length() * (z * 0.001).exp()).clamp(0.15, 120.);
        let phi = d.x.atan2(d.z) - x * 0.006 - key;
        let theta = (d.normalize().y.asin() + y * 0.006).clamp(-1.54, 1.54);
        self.eye = self.focus
            + r * Vec3::new(
                phi.sin() * theta.cos(),
                theta.sin(),
                phi.cos() * theta.cos(),
            );
    }
}

pub struct Scene {
    pub world: World,
    ids: HashMap<u32, Entity>,
    pub camera: Camera,
    pub sun: Vec3,
    pub power: f32,
    pub reset: bool,
    /// Geometry or shadow-map centre changed. The renderer tracks sun
    /// changes separately so they never invalidate the ground/sky AO layer.
    pub dirty: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            world: World::new(),
            ids: HashMap::new(),
            camera: Camera::default(),
            sun: Vec3::new(-2.8, 3.3, 3.6).normalize(),
            power: 1.,
            reset: true,
            dirty: true,
        }
    }
}

fn linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

impl Scene {
    pub fn sample() -> Self {
        let mut scene = Self::default();
        scene.world.spawn((Object {
            id: 1,
            lod: 0,
            shape: Shape::Ground,
            transform: Mat4::from_scale(Vec3::splat(200.)),
            previous: Mat4::from_scale(Vec3::splat(200.)),
            color: Vec3::new(0.27, 0.23, 0.19),
            metallic: 0.,
            roughness: 0.76,
        },));
        let m = Mat4::from_scale(Vec3::splat(2.5));
        scene.world.spawn((Object {
            id: 2,
            lod: 0,
            shape: Shape::Lantern,
            transform: m,
            previous: m,
            color: Vec3::ONE,
            metallic: 1.,
            roughness: 1.,
        },));
        scene.camera = Camera {
            eye: Vec3::new(1.6, 1.52, 4.9),
            focus: Vec3::new(0., 1.24, 0.),
            fov: 34.,
        };
        scene
    }
    pub fn apply(&mut self, mut packet: &[f32]) -> Result<(), String> {
        while !packet.is_empty() {
            let (c, rest) = packet.split_at_checked(16).ok_or("truncated TS command")?;
            if !c.iter().all(|v| v.is_finite()) {
                return Err("non-finite TS command".into());
            }
            packet = rest;
            let op = c[0] as u32;
            let id = c[1] as u32;
            let pos = Vec3::from_slice(&c[2..]);
            let size = Vec3::from_slice(&c[5..]);
            let matrix =
                Mat4::from_scale_rotation_translation(size, Quat::from_rotation_y(c[8]), pos);
            match op {
                0 => *self = Self::default(),
                1 | 2 | 3 | 5 => {
                    let shape = match op {
                        1 => Shape::Box,
                        2 => Shape::Sphere,
                        3 => Shape::Ground,
                        _ => {
                            let (path, rest) = packet
                                .split_at_checked(c[15] as usize)
                                .ok_or("bad model path")?;
                            packet = rest;
                            let name = String::from_utf8(path.iter().map(|x| *x as u8).collect())
                                .map_err(|e| e.to_string())?;
                            if name.is_empty() {
                                Shape::Lantern
                            } else {
                                Shape::Model(name)
                            }
                        }
                    };
                    let entity = self.world.spawn((Object {
                        id,
                        shape,
                        lod: 0,
                        transform: matrix,
                        previous: matrix,
                        color: Vec3::from_slice(&c[9..]).map(linear),
                        metallic: c[12],
                        roughness: c[13],
                    },));
                    if let Some(old) = self.ids.insert(id, entity) {
                        let _ = self.world.despawn(old);
                    }
                    self.dirty = true;
                }
                4 => {
                    self.sun = pos.try_normalize().unwrap_or(self.sun);
                    self.power = c[14];
                }
                6 => {
                    self.dirty |= size != self.camera.focus;
                    self.camera = Camera {
                        eye: pos,
                        focus: size,
                        fov: c[14].clamp(5., 120.),
                    };
                }
                7 => {
                    if let Some(entity) = self.ids.get(&id) {
                        let mut object = self.world.get::<&mut Object>(*entity).unwrap();
                        self.dirty |= object.transform != matrix;
                        object.transform = matrix;
                    }
                }
                8 => {
                    if let Some(old) = self.ids.remove(&id) {
                        let _ = self.world.despawn(old);
                        self.dirty = true;
                    }
                }
                _ => return Err(format!("Unknown TS opcode {op}")),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn batch_update_and_delete() {
        let mut s = Scene::default();
        let mut p = [0.; 48];
        p[16] = 1.;
        p[17] = 1.;
        p[32] = 7.;
        p[33] = 1.;
        p[34] = 5.;
        s.apply(&p).unwrap();
        assert_eq!(s.world.len(), 1);
        assert_eq!(
            s.world
                .get::<&Object>(s.ids[&1])
                .unwrap()
                .transform
                .w_axis
                .x,
            5.
        );
        p[0] = 8.;
        p[1] = 1.;
        s.apply(&p[..16]).unwrap();
        assert!(s.world.is_empty());
        assert!(s.apply(&p[..3]).is_err());
    }
    #[test]
    fn model_path_is_measured_in_utf8_bytes() {
        let name = "assets/ışık.glb";
        let mut packet = vec![0.; 16];
        packet[0] = 5.;
        packet[1] = 42.;
        packet[5..8].fill(1.);
        packet[15] = name.len() as f32;
        packet.extend(name.bytes().map(f32::from));
        let mut camera = [0.; 16];
        camera[0] = 6.;
        camera[4] = 4.;
        camera[6] = 2.;
        camera[14] = 38.;
        packet.extend(camera);
        let mut scene = Scene::default();
        scene.apply(&packet).unwrap();
        let object = scene.world.get::<&Object>(scene.ids[&42]).unwrap();
        assert_eq!(object.shape, Shape::Model(name.into()));
        assert_eq!(scene.camera.fov, 38.);
        assert_eq!(scene.camera.focus.y, 2.);
    }
}
