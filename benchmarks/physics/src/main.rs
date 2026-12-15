//! R01 · One native macOS experiment. Neither candidate is in Luma's dependency tree.
mod backends;
use backends::{Backend, DT, Jolt, Kind, Point, Profile, Rapier, State, with_jolt};
use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

const TICKS: usize = 120;
const FAR: f64 = 100_000.;
const RUNS: usize = 6;
const TIERS: usize = 8;

#[derive(Clone, Copy)]
enum Case {
    Drop,
    Tower,
    Field,
}

impl Case {
    fn count(self) -> usize {
        match self {
            Self::Drop => 2,
            Self::Tower => TIERS,
            Self::Field => 64 * TIERS,
        }
    }

    // Binary fractions avoid injecting different initial round-off into the towers.
    fn target(self, i: usize) -> Point {
        match self {
            Self::Drop => [if i == 0 { -1. } else { 1. }, 0.5, 0.],
            Self::Tower => [0., (i % TIERS) as f64 + 0.5, 0.],
            Self::Field => {
                let t = i / TIERS;
                [
                    (t % 8) as f64 * 3. - 10.5,
                    (i % TIERS) as f64 + 0.5,
                    (t / 8) as f64 * 3. - 10.5,
                ]
            }
        }
    }

    fn spawn<B: Backend>(self, distance: f64, sleep: bool, profile: Profile) -> B {
        let mut world = B::new(sleep, profile);
        let [dx, dz] = offset(distance);
        world.add(Kind::Floor, [dx, -0.5, dz], [32., 0.5, 32.]);
        for i in 0..self.count() {
            let [x, y, z] = self.target(i);
            let (kind, gap) = match self {
                Self::Drop => (if i == 0 { Kind::Box } else { Kind::Ball }, 4.),
                _ => (Kind::Box, 0.25 + (i % TIERS) as f64 / 64.),
            };
            world.add(kind, [x + dx, y + gap, z + dz], [0.5; 3]);
        }
        world
    }
}

fn offset(d: f64) -> [f64; 2] {
    [0.6 * d, -0.8 * d]
}

fn normalized(mut state: State, d: f64) -> State {
    let [dx, dz] = offset(d);
    state[0] -= dx;
    state[2] -= dz;
    assert!(state.iter().all(|v| v.is_finite()));
    state
}

fn difference(a: &State, b: &State) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

// Replay an actual accumulator using f32 frame deltas like the game host.
// Sample every physics tick, including substeps between two display frames.
fn replay<B: Backend>(case: Case, d: f64, hz: usize, profile: Profile) -> Vec<State> {
    let mut world = case.spawn::<B>(d, true, profile);
    let mut trace = Vec::new();
    let mut bank = 0.;
    for _ in 0..10 * hz {
        bank += f64::from(1. / hz as f32);
        while bank >= DT {
            bank -= DT;
            world.step();
            for id in 1..=case.count() {
                trace.push(normalized(world.read(id), d));
            }
        }
    }
    assert_eq!(trace.len(), 10 * TICKS * case.count());
    trace
}

type Table = BufWriter<File>;

fn accuracy<B: Backend>(quality: &mut Table, samples: &mut Table) {
    for case in [Case::Drop, Case::Tower, Case::Field] {
        let n = case.count();
        for profile in [Profile::Base, Profile::Tight, Profile::Extra] {
            let center = replay::<B>(case, 0., 120, profile);
            for d in [0., 1000., 10_000., FAR] {
                if n > TIERS && d != 0. && d != FAR {
                    continue;
                }
                let trace = replay::<B>(case, d, 120, profile);
                for hz in [30, 60] {
                    let other = replay::<B>(case, d, hz, profile);
                    assert!(trace == other, "{} {n} {d} {hz} Hz", B::NAME);
                }
                // Validate both the falling interval and the settled geometry.
                let mut max_shift = 0_f64;
                let mut final_shift = 0_f64;
                let mut height = 0_f64;
                let mut drift = 0_f64;
                let mut jitter = 0_f64;
                let mut asleep = 0;
                let mut last_awake = 0;
                let mut approach = vec![0; n];
                let count = trace.len();
                for (j, state) in trace.iter().enumerate() {
                    let i = j % n;
                    let tick = j / n + 1;
                    let [x, y, z] = case.target(i);
                    if tick == 12 {
                        assert!(state[1] > y + 0.15 && state[8] < -0.9);
                    }
                    if state[1] <= y + 0.01 && approach[i] == 0 {
                        approach[i] = tick;
                    }
                    if state[13] == 0. {
                        last_awake = tick;
                    }
                    let shift = difference(state, &center[j]);
                    max_shift = max_shift.max(shift);
                    if j >= count - TICKS * n {
                        jitter = jitter.max(difference(state, &trace[count - n + i]));
                    }
                    if j >= count - n {
                        height = height.max((state[1] - y).abs());
                        drift = drift.max((state[0] - x).hypot(state[2] - z));
                        final_shift = final_shift.max(shift);
                        asleep += state[13] as usize;
                        assert!(approach[i] > 0 && state[1] > 0.);
                    }
                    if d == FAR
                        && ((n <= TIERS
                            && (tick % 120 == 0
                                || (tick < 240 && tick % 12 == 0)
                                || tick == approach[i]))
                            || (n > TIERS && tick == 10 * TICKS))
                    {
                        writeln!(
                            samples,
                            "{}\t{}\t{n}\t{d}\t{tick}\t{i}\t{:.10}\t{:.10}\t{:.10}\t{:.8}\t{}",
                            B::NAME,
                            profile.name(),
                            state[0],
                            state[1],
                            state[2],
                            state[8],
                            state[13]
                        )
                        .unwrap();
                    }
                }
                let sleep_tick = if last_awake < 10 * TICKS {
                    last_awake + 1
                } else {
                    0
                };
                writeln!(quality, "{}\t{}\t{n}\t{d}\t30,60,120\t{asleep}\t{sleep_tick}\t{:.9}\t{:.9}\t{:.9}\t{:.9}\t{:.9}",
                    B::NAME, profile.name(), height*1000., drift*1000., jitter*1000., max_shift*1000., final_shift*1000.).unwrap();
            }
        }
    }
}

fn timing<B: Backend>(
    out: &mut Table,
    case: Case,
    d: f64,
    sleep: bool,
    run: usize,
    profile: Profile,
) {
    let n = case.count();
    let mut world = case.spawn::<B>(d, sleep, profile);
    let count = if sleep { 10 * TICKS } else { 4 * TICKS };
    let mut ns = Vec::with_capacity(count);
    for _ in 0..count {
        let start = Instant::now();
        world.step();
        ns.push(start.elapsed().as_nanos() as u64);
    }
    if run == 0 {
        std::hint::black_box(&world);
        return;
    }
    let mut asleep = 0;
    let mut height = 0_f64;
    let mut drift = 0_f64;
    for i in 0..n {
        let state = normalized(world.read(i + 1), d);
        let [x, y, z] = case.target(i);
        height = height.max((state[1] - y).abs());
        drift = drift.max((state[0] - x).hypot(state[2] - z));
        asleep += state[13] as usize;
    }
    if !sleep {
        assert_eq!(asleep, 0);
    }
    let total: u64 = ns.iter().sum();
    let late: u64 = ns[count - TICKS..].iter().sum();
    let over = ns.iter().filter(|&&v| v as f64 > DT * 1e9).count();
    ns.sort_unstable();
    let percentile = |p: usize| ns[(p * count).div_ceil(100) - 1];
    writeln!(out, "{}\t{}\t{run}\t{n}\t{d}\t{sleep}\t{count}\t{asleep}\t{}\t{}\t{}\t{}\t{}\t{}\t{over}\t{:.6}\t{:.6}",
        B::NAME, profile.name(), total/count as u64, percentile(50), percentile(95), percentile(99), ns[count-1],
        late/TICKS as u64, height*1000., drift*1000.).unwrap();
}

fn table(dir: &Path, name: &str, columns: &str) -> Table {
    let mut file = BufWriter::new(File::create(dir.join(name)).unwrap());
    writeln!(file, "{}", columns.replace(' ', "\t")).unwrap();
    file
}

fn run() {
    let dir = std::env::args_os()
        .nth(1)
        .expect("output directory required");
    let dir = Path::new(&dir);
    create_dir_all(dir).unwrap();
    let mut quality = table(
        dir,
        "quality.tsv",
        "engine mode bodies offset_m matched_hz asleep sleep_tick height_mm drift_mm last_second_mm max_offset_delta_mm end_offset_delta_mm",
    );
    let mut samples = table(
        dir,
        "motion.tsv",
        "engine mode bodies offset_m tick id x_m y_m z_m vy_m_s asleep",
    );
    accuracy::<Rapier>(&mut quality, &mut samples);
    accuracy::<Jolt>(&mut quality, &mut samples);
    quality.flush().unwrap();
    samples.flush().unwrap();
    let mut timings = table(
        dir,
        "timing.tsv",
        "engine mode run bodies offset_m sleep_allowed steps asleep mean_ns p50_ns p95_ns p99_ns max_ns last_second_mean_ns over_budget height_mm drift_mm",
    );
    for run in 0..=RUNS {
        let distances = if (run / 2) % 2 != 0 {
            [0., FAR]
        } else {
            [FAR, 0.]
        };
        for profile in if run % 2 == 0 {
            [Profile::Extra, Profile::Tight, Profile::Base]
        } else {
            [Profile::Base, Profile::Tight, Profile::Extra]
        } {
            for d in distances {
                for (case, sleep) in [
                    (Case::Drop, true),
                    (Case::Tower, true),
                    (Case::Field, true),
                    (Case::Field, false),
                ] {
                    if run % 2 == 1 {
                        timing::<Rapier>(&mut timings, case, d, sleep, run, profile);
                        timing::<Jolt>(&mut timings, case, d, sleep, run, profile);
                    } else {
                        timing::<Jolt>(&mut timings, case, d, sleep, run, profile);
                        timing::<Rapier>(&mut timings, case, d, sleep, run, profile);
                    }
                }
            }
        }
        timings.flush().unwrap();
        eprintln!("Completed {run}/{RUNS} (0 = warmup)");
    }
}

fn main() {
    with_jolt(run);
}
