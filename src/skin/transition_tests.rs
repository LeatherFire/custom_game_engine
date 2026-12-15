//! Real articulation tests in model space, unaffected by TAA, water or camera.
use super::*;
use crate::mesh;

fn matrices(rig: &Rig, play: &Playback, offset: f64) -> Vec<Mat4> {
    let mut pose = Vec::new();
    rig.evaluate(play.pose(0, offset), &mut pose).unwrap();
    pose
}

fn crane() -> Vec<mesh::Mesh> {
    mesh::load(
        &std::fs::read("assets/animation/crane.glb").unwrap(),
        |_| None,
    )
    .unwrap()
}

#[test]
fn crane_fades_are_time_based_and_do_not_restart_the_outgoing_clip() {
    let parts = crane();
    let rig = parts[0].skin.as_ref().unwrap().rig.as_ref();
    let run = |hz: u32| {
        let stride = hz / 30;
        let mut p = Playback::new(Some("Flight".into()), 0., 1., true);
        let mut samples = Vec::new();
        for tick in 0..=3 * hz {
            if tick.is_multiple_of(stride) {
                match tick / stride {
                    18 | 39 => p.request("Glide".into(), 0.35),
                    23 | 58 => p.request("Flight".into(), 0.35),
                    _ => {}
                }
            }
            p.prepare([rig].into_iter()).unwrap();
            if tick.is_multiple_of(stride) {
                let pose = matrices(rig, &p, 0.);
                // The reversal resumes the still playing source. After a
                // completed fade, a fresh request instead starts at t=0.
                if let Some((name, t)) = match tick / stride {
                    34 => Some(("Flight", 34. / 30.)),
                    50 => Some(("Glide", 11. / 30.)),
                    69 => Some(("Flight", 11. / 30.)),
                    _ => None,
                } {
                    let mut expected = vec![];
                    rig.sample(Some(name), t, &mut expected).unwrap();
                    assert!(
                        pose.iter()
                            .zip(&expected)
                            .all(|(a, b)| a.abs_diff_eq(*b, 1e-5))
                    );
                }
                samples.extend(pose);
            }
            p.advance(1. / hz as f32);
        }
        samples
    };
    let reference = run(30);
    for hz in [60, 120] {
        let error = run(hz)
            .iter()
            .zip(&reference)
            .flat_map(|(a, b)| (*a - *b).to_cols_array())
            .map(f32::abs)
            .fold(0., f32::max);
        eprintln!("N02 · 30 vs {hz} Hz · max matrix difference {error:.8}");
        assert!(error < 1e-5);
    }
}

#[test]
fn crane_interruption_matches_the_live_pose_and_carries_wing_velocity() {
    let parts = crane();
    let rig = parts[0].skin.as_ref().unwrap().rig.as_ref();
    let (vertex, weights) = parts
        .iter()
        .flat_map(|m| m.vertices.iter().zip(&m.skin.as_ref().unwrap().weights))
        .max_by(|(a, _), (b, _)| a.position[0].total_cmp(&b.position[0]))
        .unwrap();
    let wing = |p: &Playback, offset| {
        let palette = matrices(rig, p, offset);
        weights
            .joints
            .iter()
            .zip(weights.weights)
            .map(|(&j, w)| palette[j as usize].transform_point3(vertex.position.into()) * w)
            .sum::<Vec3>()
    };
    let mut p = Playback::new(Some("Flight".into()), 0.6, 1., true);
    p.prepare([rig].into_iter()).unwrap();
    p.request("Glide".into(), 0.35);
    p.prepare([rig].into_iter()).unwrap();
    p.advance(0.15);
    let before = matrices(rig, &p, 0.);
    let position = wing(&p, 0.);
    let delta = 1. / 1000.;
    let velocity = |p: &Playback| (wing(p, delta) - wing(p, 0.)) / delta as f32;
    let v = velocity(&p);
    p.request("Flight".into(), 0.35);
    p.prepare([rig].into_iter()).unwrap();
    let speed_error = (velocity(&p) - v).length();
    let mut hard = Playback::new(Some("Flight".into()), 0., 1., true);
    hard.prepare([rig].into_iter()).unwrap();
    let jump = position.distance(wing(&hard, 0.));
    eprintln!(
        "N02 · wing jump {:.9} m · hard cut {jump:.6} m · incoming {:.4} m/s · velocity delta {speed_error:.4} m/s",
        position.distance(wing(&p, 0.)),
        v.length()
    );
    assert!(jump > 0.1);
    assert!(v.length() > 0.1 && speed_error < 0.2);
    assert_eq!(before, matrices(rig, &p, 0.));
    // Keep changing direction every tick. Snapshots must be independent
    // of GPU history and must not accumulate a recursive blend tree.
    for i in 0..240 {
        p.advance(1. / 120.);
        let before = matrices(rig, &p, 0.);
        p.request(if i % 2 == 0 { "Glide" } else { "Flight" }.into(), 0.35);
        p.prepare([rig].into_iter()).unwrap();
        assert_eq!(before, matrices(rig, &p, 0.));
    }
    p.advance(1.);
    assert!(p.pose(0, 0.).mix.is_none());
}
