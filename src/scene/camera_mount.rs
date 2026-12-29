//! A mount reads the displayed chassis transform, never an extrapolated
//! telemetry sample. The same transform places the wheel, gauges and glass.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct CameraMount {
    // hecs generations prevent a newly loaded vehicle taking over an old seat.
    pub(crate) root: Entity,
    pub(crate) eye: DVec3,
    focus: DVec3,
    pub(crate) up: Vec3,
    pub(crate) horizon: bool,
}

/// World coordinates are also the fallback if a document containing the
/// vehicle is unloaded while another document temporarily owns the camera.
#[derive(Clone, Copy)]
pub(super) struct View {
    eye: DVec3,
    focus: DVec3,
    fov: f32,
    settings: game::CameraSettings,
    mount: Option<CameraMount>,
}

impl View {
    pub(super) fn world(
        eye: DVec3,
        focus: DVec3,
        fov: f32,
        settings: game::CameraSettings,
    ) -> Self {
        Self {
            eye,
            focus,
            fov,
            settings,
            mount: None,
        }
    }

    pub(super) fn attached(
        mut self,
        scene: &Scene,
        id: game::VehicleId,
        horizon: bool,
    ) -> Result<Self, String> {
        let key = id.get();
        scene.vehicle(key).ok_or("Camera requires a live vehicle")?;
        let root = *scene.ids.get(&key).ok_or("Missing camera chassis")?;
        self.mount = Some(CameraMount {
            root,
            eye: self.eye,
            focus: self.focus,
            up: Vec3::Y,
            horizon,
        });
        // Resolve here as well as after integration. The same packet may
        // immediately remove the car or cover this view with another camera.
        self.resolve(&scene.world);
        Ok(self)
    }

    fn resolve(&mut self, world: &World) {
        let Some(m) = &mut self.mount else { return };
        let Ok(chassis) = world.get::<&Object>(m.root) else {
            self.mount = None;
            return;
        };
        let mut q = chassis.rigid_rotation();
        if m.horizon {
            // Use exactly the same interpolated pose as the meshes. When a car
            // points vertically its forward projection has no defined heading.
            let forward = q * DVec3::NEG_Z;
            let horizontal = DVec3::new(forward.x, 0., forward.z);
            let side = q * DVec3::X;
            let heading = if horizontal.length_squared() > 1e-10 {
                horizontal.normalize()
            } else {
                DVec3::Y.cross(side).normalize_or(DVec3::NEG_Z)
            };
            q = glam::DQuat::from_mat3(&glam::DMat3::from_cols(
                heading.cross(DVec3::Y),
                DVec3::Y,
                -heading,
            ));
        }
        let local = (m.focus - m.eye).normalize().as_vec3();
        m.up = (q * crate::renderer::up(local).as_dvec3()).as_vec3();
        self.eye = chassis.position + q * m.eye;
        self.focus = chassis.position + q * m.focus;
    }
}

impl Object {
    pub(crate) fn rigid_rotation(&self) -> glam::DQuat {
        self.transform
            .to_scale_rotation_translation()
            .1
            .as_dquat()
            .normalize()
    }
}

impl Scene {
    pub(super) fn current_view(&self) -> View {
        View {
            eye: self.origin + self.camera.eye.as_dvec3(),
            focus: self.origin + self.camera.focus.as_dvec3(),
            fov: self.camera.fov,
            settings: self.camera_settings,
            mount: self.camera.mount,
        }
    }

    fn apply_view(&mut self, mut view: View) {
        view.resolve(&self.world);
        self.camera_settings = view.settings;
        self.center_on(view.eye);
        self.set_camera(Camera {
            eye: (view.eye - self.origin).as_vec3(),
            focus: (view.focus - self.origin).as_vec3(),
            fov: view.fov,
            mount: view.mount,
        });
    }

    pub(super) fn finish_camera(&mut self, pending: Option<View>) {
        if let Some(view) = pending {
            self.apply_view(view);
        } else if self.camera.mount.is_some() {
            self.apply_view(self.current_view());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::{CameraSettings, Vehicle, VehicleId};

    const EYE: [f64; 3] = [-0.375, 0.5, 0.125];
    const TARGET: [f64; 3] = [-0.375, 0.375, -0.875];

    fn check_seat(s: &Scene, id: VehicleId) {
        let root = s.object(id.get()).unwrap();
        let q = root.rigid_rotation();
        let local = |p: Vec3| q.inverse() * (s.origin + p.as_dvec3() - root.position);
        assert!(local(s.camera.eye).abs_diff_eq(EYE.into(), 0.000004));
        assert!(local(s.camera.focus).abs_diff_eq(TARGET.into(), 0.000004));
        let up = s.camera.mount.unwrap().up;
        assert!((q.inverse() * up.as_dvec3()).abs_diff_eq(DVec3::Y, 1e-6));
        assert!(s.camera_settings.manual);
    }

    #[test]
    fn chase_follows_displayed_heading_without_rack_or_speed_prediction() {
        let mut s = Scene::default();
        let mut c = Commands::default();
        let id = c
            .vehicle(Vehicle {
                position: [100_000.125, 70., 0.],
                rotation: [0.41, -0.83, 0.74],
                ..Default::default()
            })
            .unwrap();
        c.vehicle_camera_horizon(id, [0., 2., 7.], [0., 2., -1.], 44., Default::default());
        s.apply_commands(&mut c).unwrap();
        for dt in [0., 1. / 120., 0.09, 0.005, 0.06, 1. / 240., 0.016] {
            s.update_view([0.; 4], dt);
            let body = s.object(id.get()).unwrap();
            let axis = body.rigid_rotation() * DVec3::NEG_Z;
            let forward = DVec3::new(axis.x, 0., axis.z).normalize();
            let actual = s.camera.eye.as_dvec3() + s.origin;
            let aim = s.camera.focus.as_dvec3() + s.origin;
            assert!(actual.abs_diff_eq(body.position + DVec3::Y * 2. - forward * 7., 1.0e-5));
            assert!(aim.abs_diff_eq(body.position + DVec3::Y * 2. + forward, 1.0e-5));
            assert!(s.camera.mount.unwrap().up.abs_diff_eq(Vec3::Y, 0.000002));
        }
    }

    #[test]
    fn vehicle_camera_tracks_the_interpolated_pose_under_roll_and_rebasing() {
        let mut scene = Scene::default();
        let mut c = Commands::default();
        let id = c
            .vehicle(Vehicle {
                position: [100_000.1, 85., 5.],
                rotation: [0.4, -0.3, 0.7],
                ..Default::default()
            })
            .unwrap();
        let optics = CameraSettings {
            f_stop: Some(2.),
            ..Default::default()
        };
        c.vehicle_camera(id, EYE, TARGET, 65., optics);
        scene.apply_commands(&mut c).unwrap();
        check_seat(&scene, id);
        let old = scene.origin;
        let mut lag = 0_f64;
        for _ in 0..30 {
            for dt in [1. / 240., 0., 1. / 77., 1. / 30., 0.089, 0.007] {
                scene.update_view([1.; 4], dt);
                check_seat(&scene, id);
                let latest = DVec3::from_array(scene.vehicle(id.get()).unwrap().position);
                lag = lag.max(latest.distance(scene.object(id.get()).unwrap().position));
            }
        }
        assert!(lag > 0.1, "test must exercise interpolation");
        assert_ne!(scene.origin, old);
        c.reset_vehicle(id, Some(([100_240., 0.8, 1.], 2.)));
        scene.apply_commands(&mut c).unwrap();
        check_seat(&scene, id);
        assert_eq!(scene.camera_settings.f_stop, Some(2.));
        c.camera([0., 1., 3.], [0.; 3], 34.);
        scene.apply_commands(&mut c).unwrap();
        let detached = scene.camera;
        scene.update_view([0.; 4], 0.1);
        assert!(scene.camera == detached && scene.camera.mount.is_none());
        assert_eq!(scene.camera_settings, CameraSettings::default());
    }

    #[cfg(all(target_os = "macos", feature = "editor"))]
    #[test]
    fn vehicle_camera_resumes_after_inspection_without_a_new_camera_command() {
        let mut scene = Scene::default();
        let mut c = Commands::default();
        let id = c.vehicle(Vehicle::default()).unwrap();
        c.vehicle_camera(id, EYE, TARGET, 65., Default::default());
        scene.apply_commands(&mut c).unwrap();
        scene.update_view([0.; 4], 0.02);
        check_seat(&scene, id);
        // A frozen editor frame permits orbiting even a manual game camera.
        scene.apply(&[]).unwrap();
        scene.inspect_manual_camera();
        scene.update_view([20., 10., 24., 0.], 0.);
        let orbit = scene.camera;
        assert!(orbit.mount.is_none());
        scene.apply(&[]).unwrap();
        scene.inspect_manual_camera();
        scene.update_view([0.; 4], 0.);
        assert!(scene.camera == orbit);

        // Games can mount the camera just once during setup.
        scene.apply(&[]).unwrap();
        scene.update_view([0.; 4], 0.027);
        check_seat(&scene, id);

        // A new world-space command during inspection still takes priority.
        scene.inspect_manual_camera();
        scene.update_view([20., 10., 24., 0.], 0.);
        c.manual_camera([0., 2., 3.], [0.; 3], 45.);
        scene.apply_commands(&mut c).unwrap();
        scene.update_view([0.; 4], 0.027);
        assert!(scene.camera.mount.is_none());
        assert_eq!(scene.camera.eye, Vec3::new(0., 2., 3.));
    }

    #[test]
    fn vehicle_camera_uses_live_ids_and_restores_an_obscured_seat() {
        let mut scene = Scene::default();
        let mut c = Commands::default();
        c.register_scene(
            "garage",
            r#"{"schema":1,"nodes":[{"id":"car","vehicle":{}}]}"#,
        )
        .unwrap();
        c.register_scene("map", r#"{"schema":1,"nodes":[{"id":"eye","camera":{}}]}"#)
            .unwrap();
        let garage = c.load("garage").unwrap();
        let id = garage.vehicle("car").unwrap();
        scene.apply_commands(&mut c).unwrap();
        let mut wire = [
            6.,
            id.get() as f32,
            -0.375,
            0.5,
            0.125,
            -0.375,
            0.375,
            -0.875,
            2.,
            4.,
            2.,
            -1.,
            1.,
            1.,
            65.,
            0.,
        ];
        scene.apply(&wire).unwrap();
        check_seat(&scene, id);
        assert_eq!(scene.camera_settings.exposure_ev, -1.);
        let cover = c.load("map").unwrap();
        scene.apply_commands(&mut c).unwrap();
        assert!(scene.camera.mount.is_none());
        scene.update_view([0.; 4], 0.1);
        cover.unload(&mut c);
        scene.apply_commands(&mut c).unwrap();
        check_seat(&scene, id);
        let before = scene.camera.eye;
        garage.unload(&mut c);
        scene.apply_commands(&mut c).unwrap();
        assert!(scene.camera.mount.is_none());
        assert!(scene.camera.eye.abs_diff_eq(before, 1e-6));
        assert!(scene.apply(&wire).is_err());
        let other = c.vehicle(Vehicle::default()).unwrap();
        scene.apply_commands(&mut c).unwrap();
        wire[1] = other.get() as f32;
        // Camera commands from before vehicle mounting used this
        // same header. A nonzero placeholder may match a live entity.
        for kind in [0., 1.] {
            wire[8] = kind;
            scene.apply(&wire).unwrap();
            assert!(scene.camera.mount.is_none());
            assert_eq!(scene.camera_settings.manual, kind == 1.);
            assert_eq!(scene.origin + scene.camera.eye.as_dvec3(), DVec3::from(EYE));
        }
        wire[8] = 2.;
        wire[1] = 0.;
        assert!(scene.apply(&wire).is_err());
        wire[8] = 3.;
        assert!(scene.apply(&wire).is_err());
        let cube = c.spawn(game::Object::cube());
        c.vehicle_camera(VehicleId(cube.get()), EYE, TARGET, 65., Default::default());
        assert!(scene.apply_commands(&mut c).is_err());
        assert!(scene.camera.mount.is_none());
    }
}
