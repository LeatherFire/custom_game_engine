//! A pure pursuit driver for the test loop. Only builds with physics-check.
//! The generated analogue inputs can be replayed without this controller.
use luma_engine::vehicle::Drive;
use std::f64::consts::PI;

fn path(t: f64, r: f64) -> [f64; 2] {
    let a = PI * r;
    let s = t.rem_euclid(480. + a * 2.);
    if s < 240. {
        [38. - r, 30. - s]
    } else if s < 240. + a {
        let q = (s - 240.) / r;
        [38. - r * q.cos(), -210. - r * q.sin()]
    } else if s < 480. + a {
        [38. + r, s - 450. - a]
    } else {
        let q = (s - 480. - a) / r;
        [38. + r * q.cos(), 30. + r * q.sin()]
    }
}

pub fn lap(doc: &str, id: &str, hz: u32) -> Result<Vec<Drive>, String> {
    let robot = if id == "kora" {
        (39., 0.0043, 2.845, 13.1)
    } else {
        (35., 0.0035, 2.799, 14.2)
    };
    let r = 40.33;
    let mut s = 26.;
    let mut log = Vec::new();
    let mut finished = false;
    luma_engine::vehicle_trial(doc, id, hz, 2100, |_, state| {
        let [x, _, z] = state.position;
        let [fx, _, fz] = state.forward;
        let speed = state.speed;
        let nearest = (-25..=36)
            .map(|i| {
                let t = s + f64::from(i) * 0.1;
                let p = path(t, r);
                ((p[0] - x).hypot(p[1] - z), t)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        s = nearest.1;
        let [tx, tz] = path(s + 5.5 + speed * 0.43, r);
        let (dx, dz) = (tx - x, tz - z);
        let turn = (2. * robot.2 * (fx * dz - fz * dx) / (dx * dx + dz * dz)).atan();
        let steer = (turn * (1. + robot.1 * speed * speed) / (robot.0 * PI / 180.)).clamp(-1., 1.);
        let limit = robot.3;
        let gas = ((limit - speed) * 0.36 + 0.107).clamp(0., 1.);
        let action = Drive {
            throttle: gas,
            steer,
            brake: ((speed - limit) * 0.18).clamp(0., 1.),
            ..Default::default()
        };
        if !finished {
            log.push(action);
            finished = s >= 480. + 2. * PI * r + 26.;
        }
        action
    })?;
    if !finished {
        eprintln!("Incomplete test drive at {s:.2} m");
    }
    Ok(log)
}
