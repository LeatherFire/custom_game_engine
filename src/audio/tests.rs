use super::*;

const WINGS: &[u8] = include_bytes!("../../assets/audio/wings.wav");

fn tone() -> StaticSoundData {
    StaticSoundData {
        sample_rate: 48000,
        frames: (0..4800)
            .map(|i| kira::Frame::from_mono(0.125 * (i as f32 * std::f32::consts::TAU / 96.).sin()))
            .collect(),
        settings: Default::default(),
        slice: None,
    }
}

fn setup() -> (Scene, Mixer<Sink>) {
    let mut scene = Scene::sample();
    let bird = scene
        .world
        .query_mut::<&Object>()
        .into_iter()
        .find(|(_, o)| o.id == 2)
        .unwrap()
        .0;
    scene.sounds.push(Sound {
        vehicle: None,
        id: 1,
        path: "test".into(),
        follow: Some(bird),
        clip: Some("Flight".into()),
        looping: false,
        resume_at: 0.,
        queued_seconds: 0.,
        sample: Some((0., 1., 1.)),
    });
    scene.camera.eye = Vec3::ZERO;
    scene.camera.focus = -Vec3::Z;
    let mut mixer = Mixer::offline();
    mixer
        .library
        .files
        .insert("test".into(), Asset::Ready(Box::new(tone())));
    (scene, mixer)
}

fn levels(mixer: &mut Mixer<Sink>) -> (f32, f32) {
    let mut out = [0.; 9600];
    mixer.write(&mut out);
    let mut energy = [0.; 2];
    for (i, x) in out[4800..].iter().enumerate() {
        assert!(x.is_finite());
        energy[i % 2] += x * x;
    }
    let [l, r] = energy.map(|x: f32| (x / 2400.).sqrt());
    (l, r)
}

#[test]
fn stereo_tracks_the_actual_listener_and_survives_a_rebase() {
    let measure = |x, origin: glam::DVec3, reverse| {
        let (mut s, mut mixer) = setup();
        s.origin = origin;
        if reverse {
            s.camera.focus = Vec3::Z;
        }
        let bird = s.sounds[0].follow.unwrap();
        s.world.get::<&mut Object>(bird).unwrap().position = origin + glam::DVec3::new(x, 0., 0.);
        mixer.update(&mut s);
        levels(&mut mixer)
    };
    let far = glam::DVec3::new(60000., 0., -80000.);
    let left = measure(-6., glam::DVec3::ZERO, false);
    let right = measure(6., far, false);
    let back = measure(6., far, true);
    assert!(left.0 > 0.05 && left.1 == 0.);
    assert_eq!(left, (right.1, right.0));
    assert_eq!(left, back);
    let distant = measure(30., far, false);
    assert!(distant.1 < right.1 * 0.3 && distant.1 > 0.);
    let centre = measure(0., far, false);
    assert!(centre.0 > 0. && centre.0 == centre.1);
    eprintln!("S01 · 6m left {left:?} right {right:?} · 30m right {distant:?} · centre {centre:?}");
}

#[test]
fn clip_weight_and_pause_control_the_real_mix_without_retriggering() {
    let (mut s, mut mixer) = setup();
    mixer.update(&mut s);
    let full = levels(&mut mixer);
    s.sounds[0].sample = Some((0.05, 1., 0.5));
    mixer.update(&mut s);
    let half = levels(&mut mixer);
    assert!((half.0 / full.0 - 0.5).abs() < 0.001);
    mixer.pause(true);
    levels(&mut mixer);
    assert_eq!(levels(&mut mixer), (0., 0.));
    mixer.pause(false);
    assert!(levels(&mut mixer).0 > 0.);
    s.sounds[0].sample = None;
    mixer.update(&mut s);
    levels(&mut mixer);
    assert_eq!(levels(&mut mixer), (0., 0.));
    s.sounds[0].sample = Some((0.09, 0., 1.));
    mixer.update(&mut s);
    assert!(mixer.voices.is_empty());
}

#[test]
fn one_shot_finishes_once_and_reload_cannot_duplicate_a_loop() {
    let (mut s, mut mixer) = setup();
    s.sounds[0].clip = None;
    mixer.update(&mut s);
    assert!(levels(&mut mixer).0 > 0.);
    for _ in 0..4 {
        mixer.update(&mut s);
        levels(&mut mixer);
    }
    assert!(s.sounds.is_empty() && mixer.voices.is_empty());
    let mut packet = vec![0.; 16];
    packet[0] = 11.;
    packet[2] = 1.;
    let path = "assets/audio/wings.wav";
    packet[15] = path.len() as f32;
    packet.extend(path.bytes().map(|b| b as f32));
    for _ in 0..5 {
        s.apply(&[0.; 16]).unwrap();
        s.apply(&packet).unwrap();
        mixer.update(&mut s);
        if !mixer.library.requests.is_empty() {
            assert_eq!(mixer.library.requests.pop().unwrap(), path);
            mixer
                .library
                .provide(s.audio_generation, path, || Ok(tone()));
            mixer.update(&mut s);
        }
        assert_eq!(mixer.voices.len(), 1);
        assert!((levels(&mut mixer).0 - 0.08839).abs() < 0.001);
    }
    s.apply(&[0.; 16]).unwrap();
    mixer.update(&mut s);
    levels(&mut mixer);
    assert_eq!(levels(&mut mixer), (0., 0.));
    assert!(mixer.library.files.is_empty());
}

#[test]
fn late_reply_cannot_replace_the_new_request_for_the_same_path() {
    let (mut scene, mut mixer) = setup();
    mixer.library.files.clear();
    mixer.update(&mut scene);
    let old = scene.audio_generation;
    assert_eq!(mixer.library.requests.pop().as_deref(), Some("test"));
    scene.audio_generation += 1;
    mixer.update(&mut scene);
    assert_eq!(mixer.library.requests.pop().as_deref(), Some("test"));
    mixer
        .library
        .provide(old, "test", || panic!("stale decode"));
    mixer
        .library
        .provide(scene.audio_generation, "test", || Ok(tone()));
    mixer
        .library
        .provide(old, "test", || Err("late failure".into()));
    mixer.update(&mut scene);
    assert_eq!(mixer.voices.len(), 1);
    assert!(levels(&mut mixer).0 > 0.);
}

#[test]
fn locked_output_keeps_bindings_but_does_not_queue_old_events() {
    let (mut scene, _) = setup();
    let mut output = Output::default();
    let mut packet = vec![0.; 16];
    packet[0] = 11.;
    let path = "assets/audio/wings.wav";
    packet[15] = path.len() as f32;
    packet.extend(path.bytes().map(|b| b as f32));
    packet[2] = 1.;
    scene.apply(&packet).unwrap();
    packet[2] = 0.;
    for _ in 0..90 {
        scene.apply(&packet).unwrap();
        output.update(&mut scene, false, 1. / 60.);
        assert_eq!(scene.sounds.len(), 2);
        assert!(scene.sounds[0].clip.is_some() && scene.sounds[1].looping);
    }
}

#[test]
fn wav_rejects_bad_sizes_and_deduplicates_loading() {
    let data = wav::decode(WINGS).unwrap();
    assert_eq!(data.frames.len(), 96000);
    assert!(data.frames.iter().all(|f| f.left == f.right));
    for i in [0, 11, 17, WINGS.len() - 1] {
        assert!(wav::decode(&WINGS[..i]).is_err());
    }
    let mut invalid = WINGS.to_vec();
    invalid[16..20].fill(255);
    assert!(wav::decode(&invalid).is_err());
    let mut library = Library::default();
    for _ in 0..30 {
        assert!(library.get("wings").is_none());
    }
    assert_eq!(library.requests.len(), 1);
    library.provide(0, "wings", || Ok(data));
    assert!(library.get("wings").is_some());
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "opens the default CoreAudio output with the Kira master silenced"]
fn coreaudio_advances_the_flight_mix_with_silent_master() {
    use std::time::Instant;
    let mut output = Output {
        enabled: true,
        silent_master: true,
        ..Default::default()
    };
    let mut scene = Scene::default();
    let mut script = crate::script::Script::with_scene(19).unwrap();
    scene
        .apply(&script.frame(1. / 60., 0., [0.; 4]).unwrap())
        .unwrap();
    for s in &mut scene.sounds {
        if s.clip.is_some() {
            s.sample = Some((0., 1., 1.));
        }
    }
    assert_eq!(scene.sounds.len(), 4);
    let start = Instant::now();
    output.update(&mut scene, false, 1. / 60.);
    let first = start.elapsed();
    assert!(output.mixer.is_none() && output.native.opening.is_some());
    loop {
        output.update(&mut scene, false, 1. / 60.);
        if let Some(mixer) = &output.mixer
            && mixer.voices.len() == 4
            && mixer.voices.values().all(|v| v.handle.position() > 0.)
        {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(4),
            "CoreAudio did not process the streams"
        );
        std::thread::sleep(Duration::from_millis(4));
    }
    eprintln!(
        "S01 · first update {:?} · four voices advancing after {:?} including CoreAudio and WAV load",
        first,
        start.elapsed()
    );
    output.update(&mut scene, true, 1. / 60.);
    std::thread::sleep(Duration::from_millis(150));
    assert!(
        output
            .mixer
            .as_ref()
            .unwrap()
            .voices
            .values()
            .all(|v| v.handle.state() == PlaybackState::Paused)
    );
    scene.apply(&[0.; 16]).unwrap();
    output.update(&mut scene, false, 1. / 60.);
    assert!(output.mixer.as_ref().unwrap().voices.is_empty());
}

#[test]
fn rapid_scene_resets_survive_a_full_kira_track_and_leave_one_voice() {
    let (mut scene, mut mixer) = setup();
    scene.sounds[0].clip = None;
    scene.sounds[0].looping = true;
    let limit = mixer.manager.main_track().sound_capacity();
    // No callback during this burst. Fading voices cannot vacate their slots.
    for _ in 0..limit * 2 {
        scene.audio_generation += 1;
        mixer.update(&mut scene);
        assert_eq!(scene.sounds.len(), 1);
    }
    assert_eq!(mixer.manager.main_track().num_sounds(), limit);
    let mut peak = 0f32;
    for _ in 0..12 {
        let mut samples = [0.; 2048];
        mixer.write(&mut samples);
        for sample in samples {
            assert!(sample.is_finite());
            peak = peak.max(sample.abs());
        }
        mixer.update(&mut scene);
    }
    assert_eq!(mixer.manager.main_track().num_sounds(), 1);
    assert_eq!(mixer.voices.len(), 1);
    let (left, right) = levels(&mut mixer);
    eprintln!(
        "S02 · {} resets · capacity {limit} · active 1 · RMS {left:.6}/{right:.6} · burst peak {peak:.6}",
        limit * 2
    );
    assert!((left - 0.08839).abs() < 0.001 && left == right);
    assert!(peak < 1.);
}

#[test]
fn two_minutes_paused_are_silent_and_leave_no_orphaned_samples() {
    let (mut scene, mut mixer) = setup();
    scene.sounds[0].clip = None;
    scene.sounds[0].looping = true;
    mixer.update(&mut scene);
    levels(&mut mixer);
    mixer.pause(true);
    levels(&mut mixer);
    // Kira publishes position at the next callback boundary, after the fade.
    assert_eq!(mixer.voices[&1].handle.state(), PlaybackState::Paused);
    assert_eq!(levels(&mut mixer), (0., 0.));
    let start = mixer.voices[&1].handle.position();
    let mut samples = [0.; 3200];
    for _ in 0..3600 {
        mixer.update(&mut scene);
        mixer.write(&mut samples);
        assert!(samples.iter().all(|&x| x == 0.));
    }
    assert_eq!(mixer.voices[&1].handle.position(), start);
    mixer.pause(false);
    assert!(levels(&mut mixer).0 > 0.);
    assert_eq!(mixer.manager.main_track().num_sounds(), 1);
    // Removing the emitter in the same scene must free its clip even if paused.
    mixer.pause(true);
    levels(&mut mixer);
    scene.sounds.clear();
    mixer.update(&mut scene);
    for _ in 0..3 {
        levels(&mut mixer);
    }
    assert!(mixer.voices.is_empty() && mixer.library.files.is_empty());
    assert_eq!(mixer.manager.main_track().num_sounds(), 0);
    eprintln!(
        "S02 · 120 s offline pause · 5760000 silent stereo frames · position delta 0 · resumed 1 · remaining voices 0 · cached files 0"
    );
}

#[test]
fn paused_and_delayed_effects_do_not_pile_up_behind_a_device() {
    let mut scene = Scene::default();
    let mut output = Output {
        enabled: true,
        ..Default::default()
    };
    let mut shot = vec![0.; 16];
    shot[0] = 11.;
    let path = "assets/audio/wings.wav";
    shot[15] = path.len() as f32;
    shot.extend(path.bytes().map(|b| b as f32));
    for _ in 0..240 {
        scene.apply(&shot).unwrap();
        output.update(&mut scene, true, 1. / 60.);
        assert!(scene.sounds.is_empty());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        // Simulate an opening that has not returned yet without touching a device.
        let (release, pending) = std::sync::mpsc::channel();
        output.native.opening = Some(std::thread::spawn(move || {
            let _ = pending.recv();
            Err("simulated".into())
        }));
        let mut max = 0;
        for _ in 0..120 {
            scene.apply(&shot).unwrap();
            output.update(&mut scene, false, 1. / 60.);
            max = max.max(scene.sounds.len());
        }
        assert!(max <= 16);
        for _ in 0..20 {
            output.update(&mut scene, false, 1. / 60.);
        }
        assert!(scene.sounds.is_empty());
        release.send(()).unwrap();
        let _ = output.native.opening.take().unwrap().join().unwrap();
        eprintln!(
            "S02 · paused events 240 · delayed events 120 · max pending {max} · expired backlog 0"
        );
    }
}

#[test]
fn vehicle_audio_survives_pause_and_reset_without_orphaned_voices() {
    use crate::game::{
        Body, Commands, Drive, Object as GameObject, Vehicle, VehicleAudio, VehicleSpec,
    };
    let mut s = Scene::default();
    let mut c = Commands::default();
    let spec = VehicleSpec {
        audio: Some(VehicleAudio {
            idle: Some("assets/idle.wav".into()),
            throttle: Some("assets/go.wav".into()),
            skid: Some("assets/slide.wav".into()),
            impact: Some("assets/thud.wav".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    c.spawn(GameObject::ground().body(Body::Fixed));
    let car = c.vehicle(Vehicle::new(spec).at([0., 0.6, 0.])).unwrap();
    s.apply_commands(&mut c).unwrap();
    let mut m = Mixer::offline();
    m.update(&mut s);
    assert_eq!(m.library.requests.len(), 4);
    for path in std::mem::take(&mut m.library.requests) {
        m.library.files.insert(path, Asset::Ready(Box::new(tone())));
    }
    m.update(&mut s);
    assert_eq!(m.voices.len(), 1);
    assert!(levels(&mut m).0 > 0.);
    c.drive_vehicle(
        car,
        Drive {
            throttle: 1.,
            ..Default::default()
        },
    );
    s.apply_commands(&mut c).unwrap();
    let mut pitch = vec![];
    for _ in 0..90 {
        s.advance_physics(1. / 60.);
        s.flush_vehicle_impacts(true);
        m.update(&mut s);
        m.write(&mut [0.; 1600]);
        if let Some(v) = m.voices.get(&s.sounds[1].id) {
            pitch.push(v.target.speed)
        }
    }
    assert!(pitch.len() > 10 && pitch.windows(2).any(|x| x[1] > x[0]));
    m.pause(true);
    m.update(&mut s);
    levels(&mut m);
    assert_eq!(levels(&mut m), (0., 0.));
    m.pause(false);
    for enabled in [false, true] {
        c.reset_vehicle(car, Some(([0., 3., 0.], 0.)));
        s.apply_commands(&mut c).unwrap();
        for _ in 0..48 {
            s.advance_physics(1. / 60.);
            s.flush_vehicle_impacts(enabled);
        }
        m.update(&mut s);
        assert_eq!(s.sounds.len(), 4 + usize::from(enabled));
        if enabled {
            let hit = s.sounds.last().unwrap();
            assert!(
                !hit.looping && hit.path == "assets/thud.wav" && m.voices.contains_key(&hit.id)
            );
        }
    }
    c.reset_vehicle(car, None);
    s.apply_commands(&mut c).unwrap();
    m.update(&mut s);
    assert_eq!((s.sounds.len(), m.voices.len()), (4, 1));
    c.remove_vehicle(car);
    s.apply_commands(&mut c).unwrap();
    m.update(&mut s);
    assert!(s.sounds.is_empty() && m.voices.is_empty() && m.library.files.is_empty());
}
