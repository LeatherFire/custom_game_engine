//! Real per-instance clocks and poses, sampled before any render pass.
use super::*;
use serde_json::{Value, json};

fn walker() -> Arc<Rig> {
    let bytes = std::fs::read("assets/animation/walker.glb").unwrap();
    crate::mesh::load(&bytes, |_| None).unwrap()[0]
        .skin
        .as_ref()
        .unwrap()
        .rig
        .clone()
}

fn definition(transitions: Value) -> AnimationMachine {
    serde_json::from_value(json!({
        "initial": "idle", "states": {"idle": "Idle", "walk": "Walk", "wave": "Wave"},
        "transitions": transitions,
    }))
    .unwrap()
}

fn locomotion() -> AnimationMachine {
    definition(json!([
        {"from":"idle", "to":"walk", "when":{"speed":{"gt":0.1}}},
        {"from":"idle", "to":"wave", "when":{"interacting":true}, "priority":8},
        {"from":"walk", "to":"idle", "when":{"speed":{"lte":0.1}}},
        {"from":"walk", "to":"wave", "when":{"interacting":true}, "priority":8},
        {"from":"wave", "to":"walk", "when":{"speed":{"gt":0.1},"interacting":false}, "exitTime":0.8},
        {"from":"wave", "to":"idle", "when":{"speed":{"lte":0.1},"interacting":false}, "exitTime":0.8}
    ]))
}

fn set(p: &mut Playback, speed: Option<f32>, interacting: Option<bool>) {
    p.set_inputs(AnimationInputs { speed, interacting })
        .unwrap();
}

fn prepare(p: &mut Playback, rig: &Rig, expected: &str) {
    p.prepare([rig].into_iter()).unwrap();
    assert_eq!(p.target(), Some(expected));
}

fn matrices(p: &Playback, rig: &Rig) -> Vec<Mat4> {
    let mut pose = vec![];
    rig.evaluate(p.pose(0, 0.), &mut pose).unwrap();
    pose
}

#[test]
fn strict_machine_and_delta_shapes_and_bounds() {
    let invalid = |transition: &str| {
        let doc = format!(
            r#"{{"initial":"a","states":{{"a":"Idle","b":"Walk"}},"transitions":[{transition}]}}"#
        );
        if let Ok(definition) = serde_json::from_str::<AnimationMachine>(&doc) {
            assert!(Playback::machine(definition).is_err(), "{doc}");
        }
    };
    for transition in [
        r#"["a","b",{"interacting":true}]"#,
        r#"{"from":"a","to":"b","exitTime":0.2}"#,
        r#"{"from":"a","to":"b","when":[],"exitTime":1}"#,
        r#"{"from":"a","to":"b","when":{}}"#,
        r#"{"from":"a","to":"b","when":{"speed":null}}"#,
        r#"{"from":"a","to":"b","when":{"speed":{"lt":1,"gt":0}}}"#,
        r#"{"from":"a","to":"b","when":{"speed":{"gt":-1}}}"#,
        r#"{"from":"a","to":"b","when":{"speed":{"eq":0}}}"#,
        r#"{"from":"a","to":"b","when":{"walking":true}}"#,
        r#"{"from":"a","to":"b","when":{"interacting":1}}"#,
        r#"{"from":"a","to":"b","when":{},"exitTime":null}"#,
        r#"{"from":"a","to":"b","when":{},"exitTime":1.01}"#,
        r#"{"from":"a","to":"b","when":{},"exitTime":1,"priority":65536}"#,
        r#"{"from":"a","to":"b","when":{},"exitTime":1,"fade":-1}"#,
        r#"{"from":"a","to":"a","when":{},"exitTime":1}"#,
        r#"{"from":"a","to":"x","when":{},"exitTime":1}"#,
    ] {
        invalid(transition);
    }
    assert!(
        serde_json::from_str::<AnimationMachine>(
            r#"{"initial":"a","states":{"a":"Idle","a":"Walk"},"transitions":[]}"#
        )
        .is_err()
    );
    for input in [
        r#"{"speed":null}"#,
        r#"{"interacting":null}"#,
        r#"{"other":1}"#,
    ] {
        assert!(serde_json::from_str::<AnimationInputs>(input).is_err());
    }

    let mut def = locomotion();
    let mut p = Playback::machine(def.clone()).unwrap();
    assert!(p.set_inputs(AnimationInputs::default()).is_err());
    for value in [f32::NAN, f32::INFINITY, -1.] {
        assert!(
            p.set_inputs(AnimationInputs {
                speed: Some(value),
                interacting: Some(true)
            })
            .is_err()
        );
        let mut bad = def.clone();
        bad.transitions[0].fade = value;
        assert!(Playback::machine(bad).is_err());
    }
    prepare(&mut p, &walker(), "Idle");
    for i in 3..64 {
        def.states.insert(i.to_string(), "Idle".into());
    }
    def.transitions.resize(256, def.transitions[0].clone());
    def.states.insert("3".into(), "ü".repeat(64));
    assert!(Playback::machine(def.clone()).is_ok());
    def.transitions.push(def.transitions[0].clone());
    assert!(Playback::machine(def.clone()).is_err());
    def.transitions.pop();
    def.states.insert("extra".into(), "Idle".into());
    assert!(Playback::machine(def.clone()).is_err());
    def.states.remove("extra");
    def.states.insert("3".into(), "ü".repeat(65));
    assert!(Playback::machine(def).is_err());
}

#[test]
fn priority_declaration_order_and_one_edge_per_tick() {
    let rig = walker();
    let mut p = Playback::machine(definition(json!([
        {"from":"idle","to":"walk","when":{"speed":{"gte":0}}},
        {"from":"idle","to":"wave","when":{"interacting":false},"priority":65535,"fade":0},
        {"from":"idle","to":"walk","when":{"speed":{"lt":1}},"priority":65535},
        {"from":"wave","to":"walk","when":{},"exitTime":0}
    ])))
    .unwrap();
    prepare(&mut p, &rig, "Wave");
    assert!(p.pose(0, 0.).mix.is_none());
    for dt in [0., -1., f32::NAN] {
        p.advance(dt);
        prepare(&mut p, &rig, "Wave");
    }
    p.advance(0.1);
    let paused = p.key();
    p.prepare_frame([rig.as_ref()].into_iter(), true).unwrap();
    assert!(paused == p.key());
    prepare(&mut p, &rig, "Walk");
    assert_eq!(p.audio("Walk"), Some((0., 1., 0.)));
    p.advance(0.175);
    assert_eq!(p.audio("Walk").unwrap().2, 0.5);
}

#[test]
fn exit_time_waits_for_a_crossing_across_wrap_skipped_loops_and_pause() {
    let rig = walker();
    let mut def = definition(json!([
        {"from":"idle","to":"walk","when":{"interacting":true},"exitTime":0.25}
    ]));
    let mut p = Playback::machine(def.clone()).unwrap();
    prepare(&mut p, &rig, "Idle");
    p.advance(1.1); // Passed 25% of Idle while the condition was false.
    prepare(&mut p, &rig, "Idle");
    set(&mut p, None, Some(true));
    p.advance(2.8);
    prepare(&mut p, &rig, "Idle");
    p.advance(1.2);
    prepare(&mut p, &rig, "Walk");

    for (exit, dt) in [(0., 0.), (0.25, 1.), (1., 4.), (0.75, 9.)] {
        def.transitions[0].exit_time = Some(exit);
        let mut p = Playback::machine(def.clone()).unwrap();
        set(&mut p, None, Some(true));
        if dt > 0. {
            prepare(&mut p, &rig, "Idle");
            p.advance(dt);
        }
        p.prepare_frame([rig.as_ref()].into_iter(), true).unwrap();
        assert_eq!(p.target(), Some("Idle"));
        p.advance(0.);
        prepare(&mut p, &rig, "Walk");
    }
}

#[test]
fn bad_clips_do_not_take_manual_control_and_resume_uses_latest_inputs() {
    let rig = walker();
    let mut missing = locomotion();
    missing.states.insert("never".into(), "Missing".into());
    let mut bad = Playback::machine(missing).unwrap();
    assert!(
        bad.prepare([rig.as_ref()].into_iter())
            .unwrap_err()
            .contains("Missing")
    );

    // The interactive renderer marks failed initial configurations invalid.
    // A valid manual request can then recover without orphaning the handle.
    bad.invalid = true;
    bad.request("Idle".into(), 0.);
    prepare(&mut bad, &rig, "Idle");
    set(&mut bad, Some(1.), None);
    bad.resume().unwrap();
    bad.advance(0.25);
    prepare(&mut bad, &rig, "Idle");

    let mut p = Playback::machine(locomotion()).unwrap();
    prepare(&mut p, &rig, "Idle");
    p.advance(0.25);
    set(&mut p, Some(1.), None);
    p.request("Missing".into(), 0.);
    assert!(p.prepare([rig.as_ref()].into_iter()).is_err());
    assert_eq!(p.target(), Some("Idle"));
    assert!(!p.has_request());
    prepare(&mut p, &rig, "Walk");

    p.advance(0.5);
    p.request("Wave".into(), 0.);
    prepare(&mut p, &rig, "Wave");
    p.advance(0.7);
    p.request("Idle".into(), 0.);
    prepare(&mut p, &rig, "Idle");
    p.advance(0.4);
    p.resume().unwrap();
    prepare(&mut p, &rig, "Walk");
    assert_eq!(p.pose(0, 0.).target.time, 0.5);

    p.advance(0.5);
    p.request("Walk".into(), 0.);
    set(&mut p, Some(0.), Some(true));
    prepare(&mut p, &rig, "Walk");
    p.advance(2.);
    prepare(&mut p, &rig, "Walk");
    p.resume().unwrap();
    prepare(&mut p, &rig, "Wave"); // priority over stopping
    set(&mut p, None, Some(false));
    p.advance(0.8);
    prepare(&mut p, &rig, "Idle");
}

#[test]
fn two_walkers_interrupt_without_pose_or_audio_jumps_at_30_60_and_120_hz() {
    let rig = walker();
    let run = |hz: u32| {
        let mut p = Playback::machine(locomotion()).unwrap();
        let mut other = Playback::machine(locomotion()).unwrap();
        let mut samples = vec![];
        let mut sequence = vec![];
        for frame in 0..=hz * 3 {
            let tick = frame * 30 / hz;
            if frame.is_multiple_of(hz / 30) {
                match tick {
                    3 => set(&mut p, Some(1.), None),
                    9 => set(&mut p, None, Some(true)),
                    12 => set(&mut p, None, Some(false)),
                    57 => set(&mut p, Some(0.1), None),
                    _ => {}
                }
            }
            let before = matrices(&p, &rig);
            let audio = ["Idle", "Walk", "Wave"].map(|name| p.audio(name).map_or(0., |c| c.2));
            let old = p.target().unwrap().to_owned();
            p.prepare([rig.as_ref()].into_iter()).unwrap();
            let pose = matrices(&p, &rig);
            if p.target() != Some(old.as_str()) {
                sequence.push((tick, p.target().unwrap().to_owned()));
                assert_eq!(before, pose);
                for (i, name) in ["Idle", "Walk", "Wave"].into_iter().enumerate() {
                    assert_eq!(audio[i], p.audio(name).map_or(0., |c| c.2));
                }
            }
            prepare(&mut other, &rig, "Idle");
            assert!(other.pose(0, 0.).mix.is_none());
            if frame.is_multiple_of(hz / 30) {
                samples.extend(pose);
            }
            p.advance(1. / hz as f32);
            other.advance(1. / hz as f32);
        }
        assert_eq!(
            sequence,
            [
                (3, "Walk".into()),
                (9, "Wave".into()),
                (33, "Walk".into()),
                (57, "Idle".into())
            ]
        );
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
        eprintln!("N03 · 30 vs {hz} Hz · max matrix difference {error:.8}");
        assert!(error < 1e-5);
    }
}

#[test]
fn resume_during_a_manual_fade_keeps_the_live_source_clock() {
    let rig = walker();
    let mut p = Playback::machine(locomotion()).unwrap();
    set(&mut p, Some(1.), None);
    prepare(&mut p, &rig, "Walk");
    p.advance(0.5);
    p.request("Wave".into(), 0.35);
    prepare(&mut p, &rig, "Wave");
    p.advance(0.2);
    let clock = p.audio("Walk").unwrap();
    let before = matrices(&p, &rig);
    p.resume().unwrap();
    prepare(&mut p, &rig, "Walk");
    assert_eq!(p.audio("Walk"), Some(clock));
    assert_eq!(matrices(&p, &rig), before);
}

#[test]
fn n03_walker_stance_after_fade_matches_n02_and_tracks_authored_stride() {
    let rig = walker();
    let mut auto = Playback::machine(locomotion()).unwrap();
    let mut direct = Playback::new(Some("Idle".into()), 0., 1., true);
    set(&mut auto, Some(1.6), None);
    direct.request("Walk".into(), 0.35);

    let mut slip = 0_f32;
    let mut height = 0_f32;
    let mut penetration = 0_f32;
    let mut anchors = [[None; 2]; 2];
    // Foot pivots, stance windows and 1.60 m stride belong to walker.glb.
    // Measure flat-ground support only after a full cycle. Include the
    // entire starting fade separately in the vertical penetration check.
    for tick in 0..=400 {
        prepare(&mut auto, &rig, "Walk");
        prepare(&mut direct, &rig, "Walk");
        let pose = matrices(&auto, &rig);
        assert_eq!(pose, matrices(&direct, &rig));
        for (leg, (joint, x)) in [(7, -0.093), (13, 0.093)].into_iter().enumerate() {
            let phase = ((tick + if leg == 0 { 100 } else { 0 }) % 200) as f32 / 200.;
            for (pivot, z) in [-0.088, 0.192].into_iter().enumerate() {
                let point = pose[joint].transform_point3(Vec3::new(x, 0., z));
                penetration = penetration.max(-point.y);
                if tick < 200
                    || phase > 0.6
                    || (pivot == 0 && phase > 0.356)
                    || (pivot == 1 && phase < 0.088)
                {
                    continue;
                }
                let world = Vec3::new(point.x, 0., point.z + 1.6 * phase);
                let first = anchors[leg][pivot].get_or_insert(world);
                slip = slip.max(first.distance(world));
                height = height.max(point.y.abs());
            }
        }
        auto.advance(1. / 200.);
        direct.advance(1. / 200.);
    }
    eprintln!(
        "N03 · 200 Hz · 1.60 m/s · support slip {slip:.8} m · vertical error {height:.8} m · max penetration including fade {penetration:.8} m"
    );
    assert!(anchors.iter().flatten().all(Option::is_some));
    assert!(slip < 0.0001 && height < 0.0002 && penetration < 0.0005);
}

#[test]
#[ignore = "release CPU comparison, run in isolation with --ignored --nocapture"]
fn n03_cpu() {
    use std::{hint::black_box, time::Instant};
    let rig = walker();
    let definition = locomotion();
    const CYCLES: usize = 400;
    const FRAMES: usize = 180;
    let measure = |auto: bool, change: bool| {
        let mut p = if auto {
            Playback::machine(definition.clone()).unwrap()
        } else {
            Playback::new(Some("Idle".into()), 0., 1., true)
        };
        prepare(&mut p, &rig, "Idle");
        let start = Instant::now();
        for _ in 0..CYCLES {
            for frame in 0..FRAMES {
                // Equivalent commands for one 3 s sequence at 60 Hz.
                if change {
                    match (auto, frame) {
                        (true, 6) => set(&mut p, Some(1.), None),
                        (true, 18) => set(&mut p, None, Some(true)),
                        (true, 24) => set(&mut p, None, Some(false)),
                        (true, 114) => set(&mut p, Some(0.), None),
                        (false, 6 | 66) => p.request("Walk".into(), 0.35),
                        (false, 18) => p.request("Wave".into(), 0.35),
                        (false, 114) => p.request("Idle".into(), 0.35),
                        _ => {}
                    }
                }
                p.prepare([rig.as_ref()].into_iter()).unwrap();
                black_box(p.key());
                p.advance(1. / 60.);
            }
        }
        start.elapsed().as_secs_f64() * 1e9 / (CYCLES * FRAMES) as f64
    };

    // Alternate ordering to reduce drift. No GPU, palette evaluation,
    // JSON decoding, model loading or machine construction in the timer.
    for change in [false, true] {
        let mut times = [[0.; 9]; 2];
        for run in 0..9 {
            for auto in [run % 2 == 0, run % 2 != 0] {
                times[auto as usize][run] = measure(auto, change);
            }
        }
        for t in &mut times {
            t.sort_by(f64::total_cmp);
        }
        eprintln!(
            "N03 · {} · median of 9 × {} frames · N02 {:.2} ns · N03 {:.2} ns · delta {:+.2} ns / model / frame",
            if change {
                "4 changes/180 frames"
            } else {
                "idle"
            },
            CYCLES * FRAMES,
            times[0][4],
            times[1][4],
            times[1][4] - times[0][4]
        );
    }
}

#[test]
fn n03_pier_stops_and_interruptions_match_n02_and_measure_foot_slide() {
    // Commands and motion intervals match game/animator.ts. The independent
    // N02 schedule is the same control as scripts/check-animator.mjs.
    let rig = walker();
    let mut auto = Playback::machine(definition(json!([
        {"from":"idle","to":"walk","when":{"speed":{"gt":0.12}}},
        {"from":"walk","to":"idle","when":{"speed":{"lt":0.05}}},
        {"from":"walk","to":"wave","when":{"interacting":true},"priority":2,"fade":0.2},
        {"from":"wave","to":"walk","when":{"speed":{"gt":0.12}},"exitTime":0.9,"priority":1},
        {"from":"wave","to":"idle","when":{},"exitTime":0.9}
    ])))
    .unwrap();
    let mut direct = Playback::new(Some("Idle".into()), 0., 1., true);
    let mut distance = 0_f32;
    let mut contacts = [None; 4];
    let mut worst = (0_f32, 0, 0);
    let mut step = (0_f32, 0);
    let mut sink = 0_f32;
    let dt = 1. / 60.;
    for frame in 0..178 {
        match frame {
            24 => set(&mut auto, Some(1.6), None),
            33 => set(&mut auto, None, Some(true)),
            42 => set(&mut auto, None, Some(false)),
            131 => auto.request("Wave".into(), 0.2),
            142 => set(&mut auto, Some(0.), None),
            150 => auto.resume().unwrap(),
            _ => {}
        }
        match frame {
            24 | 87 => direct.request("Walk".into(), 0.35),
            33 | 131 => direct.request("Wave".into(), 0.2),
            150 => direct.request("Idle".into(), 0.35),
            _ => {}
        }
        if matches!(frame,24..=32 | 87..=130) {
            distance += dt * 1.6;
        }
        direct.prepare([rig.as_ref()].into_iter()).unwrap();
        prepare(&mut auto, &rig, direct.target().unwrap());
        let pose = matrices(&auto, &rig);
        assert_eq!(pose, matrices(&direct, &rig), "frame {frame}");
        // Track heel and toe independently while each stays within 1 mm of
        // the flat deck. With constant yaw, horizontal distances are unchanged
        // by doing the measurement in the walker's forward coordinate system.
        for (i, (joint, x, z)) in [
            (7, -0.093, -0.088),
            (7, -0.093, 0.192),
            (13, 0.093, -0.088),
            (13, 0.093, 0.192),
        ]
        .into_iter()
        .enumerate()
        {
            let point = pose[joint].transform_point3(Vec3::new(x, 0., z));
            sink = sink.max(-point.y);
            if point.y.abs() > 0.001 {
                contacts[i] = None;
                continue;
            }
            let world = Vec3::new(point.x, 0., point.z + distance);
            let (start, anchor, last) = contacts[i].get_or_insert((frame, world, world));
            if anchor.distance(world) > worst.0 {
                worst = (anchor.distance(world), *start, frame);
            }
            if last.distance(world) > step.0 {
                step = (last.distance(world), frame);
            }
            *last = world;
        }
        auto.advance(dt);
        direct.advance(dt);
    }
    eprintln!(
        "N03 · pier 60 Hz · max slide within 1 mm of deck {:.6} m (frames {}..{}) · max single step {:.6} m (frame {}) · max penetration {:.6} m",
        worst.0, worst.1, worst.2, step.0, step.1, sink
    );
}
