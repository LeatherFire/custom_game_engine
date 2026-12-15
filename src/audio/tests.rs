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
        id: 1,
        path: "test".into(),
        follow: Some(bird),
        clip: Some("Flight".into()),
        looping: false,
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
        output.update(&mut scene, false);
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
    output.update(&mut scene, false);
    let first = start.elapsed();
    assert!(output.mixer.is_none() && output.opening.is_some());
    loop {
        output.update(&mut scene, false);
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
    output.update(&mut scene, true);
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
    output.update(&mut scene, false);
    assert!(output.mixer.as_ref().unwrap().voices.is_empty());
}
