//! Ground the built-in walker after clip blending, in model space. This layout
//! belongs to scripts/walker.mjs only. The model transform still owns travel.
use glam::{Mat4, Quat, Vec3};

const THIGH: f32 = 0.444;
const SHIN: f32 = 0.446;
const ANKLE: f32 = 0.098;
const KNEE: f32 = ANKLE + SHIN;
const HIP: f32 = KNEE + THIGH;
const LEGS: [(usize, f32); 2] = [(5, -0.093), (11, 0.093)];

fn sole(boot: Mat4, x: f32, floor: &impl Fn(Vec3) -> Option<f32>) -> Mat4 {
    let heel = boot.transform_point3(Vec3::new(x, 0., -0.088));
    let toe = boot.transform_point3(Vec3::new(x, 0., 0.192));
    let clearance = heel.y.min(toe.y).max(0.);
    let swing = (clearance / 0.065).min(1.);
    let swing = swing * swing * (3. - 2. * swing);
    let center = (heel + toe) * 0.5;
    // Midsole during stance, one short preview ahead of a swinging toe.
    let probe = if clearance > 0.002 {
        toe + (toe - heel) * 0.5
    } else {
        center
    };
    let [back, front, extra] = [heel, toe, probe].map(|p| floor(p).filter(|h| h.is_finite()));
    // A flat floor or a gap must not modify a baked pose, even between keys.
    if [back, front, extra]
        .into_iter()
        .flatten()
        .all(|h| h.abs() < 0.0001)
    {
        return boot;
    }
    let mut result = boot;
    let mut lift = f32::NEG_INFINITY;
    if let (Some(h), Some(t), Some(m)) = (back, front, extra) {
        let span = (toe - heel).with_y(0.);
        let gradient = span * ((t - h) / span.length_squared().max(0.001));
        // A stair edge is discontinuous. Never rotate a sole through its riser.
        let residual = (m - h - gradient.dot(probe - heel)).abs();
        if residual < 0.012 && (t - h).abs() > 0.0001 {
            let pitch = (h - t).atan2(span.length()).clamp(-0.56, 0.56) * (1. - swing);
            let pivot = if heel.y <= toe.y { heel } else { toe };
            let tilt = Quat::from_axis_angle(boot.x_axis.truncate().normalize(), pitch);
            result = Mat4::from_rotation_translation(tilt, pivot - tilt * pivot) * boot;
            for p in [heel, toe] {
                let tilted = pivot + tilt * (p - pivot);
                lift = lift.max(h + gradient.dot(tilted - heel) - tilted.y);
            }
        } else if clearance > 0.002 {
            lift = t - toe.y + (m - t).clamp(0., 0.18) * swing * 0.5;
        }
    }
    if result == boot {
        if let Some(h) = back {
            lift = lift.max(h - heel.y);
        }
        if let Some(t) = front {
            lift = lift.max(t - toe.y);
        }
        if let Some(m) = extra.filter(|_| clearance <= 0.002) {
            lift = lift.max(m - center.y);
        }
    }
    if lift.is_finite() {
        // Retain the authored push-off and swing arc. A drop beyond a tread
        // should not pull a raised foot down before it reaches the next one.
        let dy = lift + clearance;
        result.w_axis.y += if dy < 0. { dy * (1. - swing) } else { dy };
    }
    result
}

// Maximum vertical reach at a fixed horizontal footprint.
fn overreach(hip: Vec3, ankle: Vec3) -> f32 {
    let horizontal = (hip - ankle).with_y(0.).length_squared();
    let reach = ((THIGH + SHIN).powi(2) - horizontal).max(0.).sqrt();
    (hip.y - ankle.y - reach).max(0.)
}

fn segment(bind: Vec3, start: Vec3, end: Vec3) -> Mat4 {
    let rotation = Quat::from_rotation_arc(Vec3::NEG_Y, (end - start).normalize());
    Mat4::from_rotation_translation(rotation, start - rotation * bind)
}

pub(crate) fn plant(palette: &mut [Mat4], floor: impl Fn(Vec3) -> Option<f32>) {
    if palette.len() != 17 {
        return;
    }
    let mut drop = 0_f32;
    let mut changed = false;
    for (leg, x) in LEGS {
        let boot = &mut palette[leg + 2];
        let target = sole(*boot, x, &floor);
        if target.abs_diff_eq(*boot, 0.0001) {
            continue;
        }
        changed = true;
        *boot = target;
        let hip = palette[leg].transform_point3(Vec3::new(x, HIP, 0.));
        let ankle = target.transform_point3(Vec3::new(x, ANKLE, 0.));
        drop = drop.max(overreach(hip, ankle));
    }
    if !changed {
        return;
    }
    // Share the reach correction across both legs. Cap it to avoid snapping
    // the torso to a lower step while the capsule is still on the upper one.
    for (i, mat) in palette.iter_mut().enumerate() {
        if i != 7 && i != 13 {
            mat.w_axis.y -= drop.min(0.065);
        }
    }
    for (leg, x) in LEGS {
        let hip = palette[leg].transform_point3(Vec3::new(x, HIP, 0.));
        let knee_bind = Vec3::new(x, KNEE, 0.);
        let boot = &mut palette[leg + 2];
        let mut ankle = boot.transform_point3(Vec3::new(x, ANKLE, 0.));
        let raise = overreach(hip, ankle);
        boot.w_axis.y += raise;
        ankle.y += raise;
        let line = ankle - hip;
        let length = line.length();
        let axis = line / length;
        // Use the same forward, slightly outward knee pole as the clip.
        // Projecting the old knee instead can flip a straight leg backwards.
        let bend = Vec3::new(x.signum() * 0.115, 0., 1.);
        let pole = (bend - axis * bend.dot(axis)).normalize_or(Vec3::Z);
        let along = (THIGH.powi(2) - SHIN.powi(2) + length * length) / (2. * length);
        let knee = hip + axis * along + pole * (THIGH.powi(2) - along.powi(2)).max(0.).sqrt();
        palette[leg] = segment(Vec3::new(x, HIP, 0.), hip, knee);
        palette[leg + 1] = segment(knee_bind, knee, ankle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn walker_keeps_swing_on_flat_ground_and_bends_each_knee_independently() {
        let bytes = std::fs::read("assets/animation/walker.glb").unwrap();
        let meshes = crate::mesh::load(&bytes, |_| None).unwrap();
        let rig = &meshes[0].skin.as_ref().unwrap().rig;
        assert_eq!(rig.joint_count(), 17);
        let mut pose = Vec::new();
        for k in 0..100 {
            rig.sample(Some("Walk"), k as f32 * 0.01, &mut pose)
                .unwrap();
            let initial = pose.clone();
            plant(&mut pose, |_| Some(0.));
            plant(&mut pose, |_| None);
            assert_eq!(pose, initial);

            let calls = Cell::new(0);
            plant(&mut pose, |p| {
                calls.set(calls.get() + 1);
                Some(if p.x > 0. { 0.12 } else { 0. })
            });
            assert_eq!(calls.get(), 6);
            for (leg, x) in LEGS {
                let boot = pose[leg + 2];
                let lift = if x > 0. { 0.12 } else { 0. };
                assert!((boot.w_axis.y - initial[leg + 2].w_axis.y - lift).abs() < 1e-4);
                let knee = Vec3::new(x, KNEE, 0.);
                let ankle = Vec3::new(x, ANKLE, 0.);
                let at = |joint: usize, p| pose[joint].transform_point3(p);
                assert!(at(leg, knee).distance(at(leg + 1, knee)) < 1e-5);
                assert!(at(leg + 1, ankle).distance(at(leg + 2, ankle)) < 1e-5);
                assert!(
                    at(leg, knee).z
                        > 0.5 * (at(leg, Vec3::new(x, HIP, 0.)).z + at(leg + 2, ankle).z)
                );
            }
        }
    }

    #[test]
    fn sole_follows_a_ramp_but_does_not_tilt_through_a_stair_edge() {
        let mut pose = [Mat4::IDENTITY; 17];
        let grade = 0.34;
        plant(&mut pose, |p| Some(p.z * grade));
        for z in [-0.088, 0.192] {
            let p = pose[7].transform_point3(Vec3::new(-0.093, 0., z));
            assert!((p.y - p.z * grade).abs() < 1e-5);
        }
        let mut pose = [Mat4::IDENTITY; 17];
        plant(&mut pose, |p| Some(if p.z >= 0.1 { 0.14 } else { 0. }));
        assert_eq!(pose[7], Mat4::from_translation(Vec3::Y * 0.14));
        let mut pose = [Mat4::IDENTITY; 17];
        plant(&mut pose, |_| Some(-0.25));
        assert!(pose.iter().all(|m| m.is_finite()));
        assert!((pose[1].w_axis.y + 0.065).abs() < 1e-5);
        assert!((pose[7].w_axis.y + 0.065).abs() < 1e-5);
    }
}
