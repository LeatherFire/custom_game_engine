//! Kamera hızına göre önden getir. Yükleme tamamlanana kadar hazır olan
//! yüzeyin kullanılması ve aktarım bütçesi yükleyicinin sorumluluğundadır.
use glam::{Vec2, Vec3};

pub(super) const COUNT: usize = 8 * 8;
pub(super) const NEAR: f32 = 30.;
pub(super) const PREFETCH: f32 = 46.;
const AHEAD_RADIUS: f32 = 36.;
pub(super) const LOOKAHEAD: f32 = 0.45;
pub(super) const MAX_LEAD: f32 = 32.;
pub(super) const TELEPORT: f32 = 24.;
pub(super) const HOLD: f32 = 1.;
pub(super) const RECENT: usize = 8;
pub(super) const WANTED_LIMIT: usize = 32;

pub(super) struct Plan {
    bounds: [(Vec2, Vec2); COUNT],
    previous: Option<Vec2>,
    lead: Vec2,
    distance_sq: [f32; COUNT],
    remaining: [f32; COUNT],
    wanted: Vec<usize>,
}

impl Plan {
    pub(super) fn new(bounds: [(Vec2, Vec2); COUNT]) -> Self {
        Self {
            bounds,
            previous: None,
            lead: Vec2::ZERO,
            distance_sq: [f32::INFINITY; COUNT],
            remaining: [0.; COUNT],
            wanted: Vec::with_capacity(COUNT),
        }
    }

    pub(super) fn near(&self, id: usize) -> bool {
        self.distance_sq[id] <= NEAR * NEAR
    }

    pub(super) fn keep(&self, id: usize) -> bool {
        self.remaining[id] > 0.
    }

    pub(super) fn wanted(&self) -> &[usize] {
        &self.wanted
    }

    pub(super) fn update(&mut self, eye: Vec3, dt: f32) {
        let here = Vec2::new(eye.x, eye.z);
        if !here.is_finite() {
            self.previous = None;
            self.lead = Vec2::ZERO;
            return;
        }
        let dt = if dt.is_finite() { dt.max(0.) } else { 0. };
        let delta = here - self.previous.replace(here).unwrap_or(here);
        // Dönüşte ve duruşta eski yönü taşıma. Bir karedeki büyük konum
        // değişimini hız sanmak, sıçramanın ötesindeki bölgeleri de ister.
        self.lead = if dt <= 0. || dt > 0.25 || delta.length_squared() > TELEPORT * TELEPORT {
            Vec2::ZERO
        } else {
            let next = (delta * (LOOKAHEAD / dt)).clamp_length_max(MAX_LEAD);
            if self.lead.dot(next) <= 0. {
                next
            } else {
                self.lead.lerp(next, dt / (dt + 0.05))
            }
        };
        let ahead = here + self.lead;
        self.wanted.clear();
        let mut rank = [0.; COUNT];
        let mut critical = 0;
        for (id, &(lo, hi)) in self.bounds.iter().enumerate() {
            // A01 ızgarası eşit aralıklı değil. Büyük bir parça kamera
            // altında olsa bile merkezi onlarca metre uzakta olabilir.
            let now = here.distance_squared(here.clamp(lo, hi));
            let future = ahead.distance_squared(ahead.clamp(lo, hi));
            self.distance_sq[id] = now;
            if now <= PREFETCH * PREFETCH || future <= AHEAD_RADIUS * AHEAD_RADIUS {
                let near = self.near(id);
                critical += usize::from(near);
                rank[id] = if near { now } else { now.min(future + 100.) };
                self.wanted.push(id);
            }
        }
        let distance = &self.distance_sq;
        self.wanted.sort_unstable_by(|&a, &b| {
            let optional = |i: usize| distance[i] > NEAR * NEAR;
            optional(a)
                .cmp(&optional(b))
                .then_with(|| rank[a].total_cmp(&rank[b]))
                .then(a.cmp(&b))
        });
        // Bir sonraki ızgara daha sık olsa da kritik bölgeyi sıradan atma.
        self.wanted.truncate(WANTED_LIMIT.max(critical));

        // Geçmiş sadece hazır veya yoldaki işi tutar. Bu listeyi yeni
        // istekler için kullanmamak sınırda yeniden yüklemeyi önler.
        for ttl in &mut self.remaining {
            *ttl = (*ttl - dt).max(0.);
        }
        let mut recent = [0; COUNT];
        let mut count = 0;
        for &id in &self.wanted {
            self.remaining[id] = 0.;
        }
        for (id, &ttl) in self.remaining.iter().enumerate() {
            if ttl > 0. {
                recent[count] = id;
                count += 1;
            }
        }
        if count > RECENT {
            recent[..count]
                .sort_unstable_by(|&a, &b| distance[a].total_cmp(&distance[b]).then(a.cmp(&b)));
            for &id in &recent[RECENT..count] {
                self.remaining[id] = 0.;
            }
        }
        for &id in &self.wanted {
            self.remaining[id] = HOLD;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1. / 60.;

    fn band(a: f32, b: f32) -> (Vec2, Vec2) {
        (Vec2::new(a, -1.), Vec2::new(b, 1.))
    }

    fn eye(x: f32) -> Vec3 {
        Vec3::new(x, 180., 0.)
    }

    #[test]
    fn distance_uses_nearest_edge_and_holds_across_boundary_jitter() {
        let mut boxes = [band(500., 510.); COUNT];
        boxes[0] = band(-190., 0.);
        let mut plan = Plan::new(boxes);
        plan.update(eye(30.), DT);
        assert!(plan.near(0));
        plan.update(eye(30.1), DT);
        assert!(!plan.near(0));
        for _ in 0..90 {
            for x in [45.9, 46.1] {
                plan.update(eye(x), DT);
                assert!(plan.keep(0));
            }
        }
        plan.update(eye(46.1), DT);
        assert!(plan.wanted().is_empty() && plan.keep(0));
        plan.update(eye(46.1), HOLD);
        assert!(!plan.keep(0));
    }

    #[test]
    fn prediction_changes_direction_immediately_and_resets_after_jump() {
        let mut boxes = [band(500., 510.); COUNT];
        boxes[..6].copy_from_slice(&[
            band(60., 70.),
            band(-70., -60.),
            band(-2., 2.),
            band(-45., -40.),
            band(45., 50.),
            band(260., 265.),
        ]);
        let mut plan = Plan::new(boxes);
        plan.update(eye(0.), DT);
        assert_eq!(plan.wanted(), &[2, 3, 4]);
        plan.update(eye(1.), DT);
        assert_eq!(plan.wanted(), &[2, 4, 0, 3]);
        plan.update(eye(0.), DT);
        assert_eq!(plan.wanted(), &[2, 3, 1, 4]);
        assert!(plan.keep(0));
        plan.update(eye(200.), DT);
        assert!(plan.wanted().is_empty());
        plan.update(eye(201.), 0.);
        assert!(plan.wanted().is_empty());
        plan.update(eye(202.), DT);
        assert_eq!(plan.wanted(), &[5]);
    }

    #[test]
    fn prefetch_and_recent_regions_are_bounded_even_when_turning() {
        let mut boxes = [band(100., 101.); COUNT];
        for (i, bounds) in boxes[..10].iter_mut().enumerate() {
            *bounds = band(i as f32, i as f32 + 1.);
        }
        boxes[10..42].fill(band(80., 81.));
        let mut plan = Plan::new(boxes);
        for x in [0., 22., 44., 66.] {
            plan.update(eye(x), DT);
            assert!(plan.wanted().len() <= WANTED_LIMIT);
            assert!((0..COUNT).filter(|&i| plan.keep(i)).count() <= WANTED_LIMIT + RECENT);
            assert!((0..COUNT).all(|i| !plan.near(i) || plan.wanted().contains(&i)));
        }
        assert!(!plan.keep(1) && plan.keep(2));
        plan.update(eye(66.), HOLD);
        assert_eq!((0..COUNT).filter(|&i| plan.keep(i)).count(), WANTED_LIMIT);
    }
}
