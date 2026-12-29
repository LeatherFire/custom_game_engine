//! PCG · Sampling is a pure function of slot and seed. Rejecting a point
//! cannot reshuffle subsequent variant/rotation draws.
use super::*;
use glam::DVec2;
use luma_engine::document::scatter::{MAX_SAMPLES, Pattern};

pub(super) struct Point {
    pub slot: u32,
    pub xz: DVec2,
    pub choice: usize,
    pub scale: f64,
    pub yaw: f64,
}

struct Sequence(u64);
impl Sequence {
    fn random(&mut self) -> f64 {
        // 53-bit unit interval, local to each candidate, no platform RNG.
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

pub(super) fn generate(rule: &Scatter) -> Result<Vec<Point>, String> {
    rule.validate()?;
    let e = DVec2::from_array(rule.extent);
    let len = e.length();
    let line = rule.pattern == Pattern::Line;
    let [nx, nz] = if line {
        if len < 0.05 {
            return Err("Çizgi çok kısa / Line is too short".into());
        }
        [1 + (len / rule.spacing).floor() as usize, 1]
    } else {
        if e.abs().min_element() < 0.05 {
            return Err("Alan çok dar / Empty area".into());
        }
        e.abs()
            .to_array()
            .map(|v| ((v / rule.spacing).floor() as usize).max(1))
    };
    if nx.saturating_mul(nz) > MAX_SAMPLES {
        return Err(format!(
            "Aralığı artır / Increase spacing   ·   {} > {MAX_SAMPLES}",
            nx.saturating_mul(nz)
        ));
    }
    let cell = if line {
        DVec2::ZERO
    } else {
        e / DVec2::new(nx as f64, nz as f64)
    };
    let weights = rule.choices.iter().map(|m| m.weight).sum::<u32>() as f64;
    let mut points = Vec::with_capacity(nx * nz);
    for iz in 0..nz {
        for ix in 0..nx {
            let slot = (iz * MAX_SAMPLES + ix) as u32;
            let mut rng = Sequence(
                (u64::from(slot) + 1).wrapping_mul(0x9e3779b97f4a7c15)
                    ^ u64::from(rule.seed).wrapping_mul(0x5851f42d4c957f2d),
            );
            let delta = DVec2::new(rng.random() - 0.5, rng.random() - 0.5) * rule.jitter;
            let xz = if line {
                let f = e / len;
                f * (ix as f64 * rule.spacing) + f.perp() * (delta.y * rule.spacing)
            } else {
                cell * (DVec2::new(ix as f64 + 0.5, iz as f64 + 0.5) + delta)
            };
            let mut roll = rng.random() * weights;
            let choice = rule
                .choices
                .iter()
                .position(|m| {
                    roll -= m.weight as f64;
                    roll < 0.
                })
                .unwrap_or(rule.choices.len() - 1);
            let scale = (rule.scale[0] + rng.random() * (rule.scale[1] - rule.scale[0]))
                * rule.choices[choice].scale;
            let angle = if line { (-e.x).atan2(-e.y) } else { 0. };
            let yaw = angle
                + (rule.yaw_deg + (rng.random() * 2. - 1.) * rule.random_yaw_deg).to_radians();
            points.push(Point {
                slot,
                xz,
                choice,
                scale,
                yaw,
            });
        }
    }
    Ok(points)
}

#[derive(Default)]
pub(super) struct Distances(HashMap<(i32, i32), Vec<DVec2>>);
impl Distances {
    pub(super) fn insert(&mut self, p: DVec2, gap: f64) -> bool {
        let d = (p / gap).floor().as_ivec2();
        for x in d.x - 1..=d.x + 1 {
            for z in d.y - 1..=d.y + 1 {
                if self.0.get(&(x, z)).is_some_and(|ps| {
                    ps.iter()
                        .any(|q| q.distance_squared(p) < gap * gap * (1. - 1e-9))
                }) {
                    return false;
                }
            }
        }
        self.0.entry((d.x, d.y)).or_default().push(p);
        true
    }
}
