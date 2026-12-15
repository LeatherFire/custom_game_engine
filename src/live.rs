//! H01 – only the instrumented macOS executable links the public Metal callback.
use luma_engine::Engine;
use std::sync::Mutex;

static TIMES: Mutex<Vec<Option<f64>>> = Mutex::new(Vec::new());

#[unsafe(no_mangle)]
pub extern "C" fn luma_presented(id: usize, seconds: f64) {
    if let Ok(mut times) = TIMES.lock()
        && let Some(slot) = times.get_mut(id)
    {
        *slot = Some(seconds);
    }
}

use std::{
    io::Write,
    path::PathBuf,
    time::{Duration, Instant},
};

#[link(name = "QuartzCore", kind = "framework")]
unsafe extern "C" {
    fn CACurrentMediaTime() -> f64;
}
pub fn now() -> f64 {
    // SAFETY: QuartzCore's monotonic clock takes no arguments and is also
    // the clock domain of MTLDrawable.presentedTime.
    unsafe { CACurrentMediaTime() * 1000. }
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
struct Segment {
    end: f64,
    keys: f32,
    orbit: [f64; 2],
}
struct Row {
    probes: [u32; 14],
    start: f64,
    acquired: f64,
    scripted: f64,
    rendered: f64,
    submitted: f64,
    route: f64,
    keys: f32,
    dx: f32,
    dt: f32,
}
pub struct Run {
    dir: PathBuf,
    boot: f64,
    profile: bool,
    warm: Option<f64>,
    start: Option<f64>,
    pub done: bool,
    path: Vec<Segment>,
    frames: Vec<Row>,
}

impl Run {
    pub fn new(boot: f64, profile: bool) -> Result<Self> {
        let dir = PathBuf::from(std::env::var_os("LUMA_LIVE_DIR").ok_or("Missing LUMA_LIVE_DIR")?);
        if !dir.is_dir() || dir.join("host.tsv").exists() {
            return Err("Expected a new output directory".into());
        }
        let mut path: Vec<Segment> = Vec::new();
        for line in std::fs::read_to_string("scripts/live/route.tsv")?
            .lines()
            .skip(1)
        {
            let fields: Vec<_> = line.split('\t').collect();
            let [end, _, keys, x, y] = fields[..] else {
                return Err("Invalid live route".into());
            };
            let row = Segment {
                end: end.parse()?,
                keys: keys.parse()?,
                orbit: [x.parse()?, y.parse()?],
            };
            if row.end <= path.last().map_or(0., |s| s.end)
                || !row.end.is_finite()
                || !row.keys.is_finite()
                || !row.orbit.iter().all(|v| v.is_finite())
            {
                return Err("Invalid live step".into());
            }
            path.push(row);
        }
        if path.is_empty() {
            return Err("Empty route".into());
        }
        TIMES.lock().unwrap().resize(8192, None);
        Ok(Self {
            dir,
            boot,
            profile,
            warm: None,
            start: None,
            done: false,
            path,
            frames: Vec::with_capacity(4096),
        })
    }

    // Input is a function of elapsed time. A slow host cannot lengthen the
    // walk by replaying fixed ticks. Integrate drag across segment boundaries.
    pub fn sample(&mut self, acquired: f64) -> ([f32; 4], [f32; 4]) {
        let elapsed = acquired - *self.warm.get_or_insert(acquired);
        if elapsed >= 2000. {
            self.start.get_or_insert(acquired);
        }
        let t = self.start.map_or(-1., |s| acquired - s);
        let last = self.frames.last().map_or(-1., |r| r.route);
        let mut input = [0_f32; 4];
        let mut keys = 0.;
        let mut base = 0.;
        for row in &self.path {
            if t >= base && t < row.end {
                keys = row.keys;
            }
            if row.orbit != [0., 0.] {
                let ease = |at: f64| {
                    let u = ((at - base) / (row.end - base)).clamp(0., 1.);
                    0.5 - 0.5 * (std::f64::consts::PI * u).cos()
                };
                let delta = ease(t) - ease(last);
                for (axis, amount) in row.orbit.iter().enumerate() {
                    input[axis] += (amount * delta) as f32;
                }
            }
            base = row.end;
        }
        self.done = t >= base;
        (input, [keys, -1., -1., 0.])
    }

    pub fn record(
        &mut self,
        times: [f64; 5],
        probes: [u32; 14],
        dt: f32,
        keys: f32,
        dx: f32,
    ) -> Result<()> {
        let [start, acquired, scripted, rendered, submitted] = times;
        if self.frames.len() >= 8192 {
            return Err("Live trace capacity exceeded".into());
        }
        self.frames.push(Row {
            probes,
            start,
            acquired,
            scripted,
            rendered,
            submitted,
            route: self.start.map_or(-1., |s| acquired - s),
            keys,
            dx,
            dt,
        });
        Ok(())
    }

    pub fn finish(&mut self, engine: &mut Engine) -> Result<()> {
        // Drain after the final present. No poll/wait in the measured path.
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut gpu = Vec::new();
        let mut pending = self.profile;
        loop {
            if pending {
                let trace = engine.take_gpu_trace().ok_or("Missing GPU trace")?;
                pending = trace.lines().next().and_then(|s| s.split('\t').nth(2)) != Some("0");
                gpu.push(trace);
            }
            if !pending
                && TIMES.lock().unwrap()[..self.frames.len()]
                    .iter()
                    .all(Option::is_some)
            {
                break;
            }
            if Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        if self.profile {
            std::fs::write(self.dir.join("gpu.txt"), gpu.join("\n---\n"))?;
        }
        let mut file =
            std::io::BufWriter::new(std::fs::File::create_new(self.dir.join("host.tsv"))?);
        writeln!(
            file,
            "id\tstart\tacquired\tscripted\trendered\tsubmitted\troute\tkeys\tdx\tdt\tpresented"
        )?;
        let mut probes =
            std::io::BufWriter::new(std::fs::File::create_new(self.dir.join("probes.tsv"))?);
        writeln!(
            probes,
            "id\tgrid\tchanged\tfixed\tlive\trecord\treuse\tsamples\tbytes\tserial\tstatus\tfaces\tcenter\tpatch\tpatch_triangles"
        )?;
        for (i, row) in self.frames.iter().enumerate() {
            write!(probes, "{i}")?;
            for value in row.probes {
                write!(probes, "\t{value}")?;
            }
            writeln!(probes)?;
        }
        probes.flush()?;
        let times = TIMES.lock().unwrap();
        for (i, r) in self.frames.iter().enumerate() {
            let shown = match times[i] {
                None => -1.,
                Some(0.) => 0.,
                Some(t) => t * 1000. - self.boot,
            };
            writeln!(
                file,
                "{i}\t{:.5}\t{:.5}\t{:.5}\t{:.5}\t{:.5}\t{:.5}\t{}\t{:.5}\t{:.5}\t{:.5}",
                r.start - self.boot,
                r.acquired - self.boot,
                r.scripted - self.boot,
                r.rendered - self.boot,
                r.submitted - self.boot,
                r.route,
                r.keys,
                r.dx,
                r.dt * 1000.,
                shown
            )?;
        }
        file.flush()?;
        Ok(())
    }
}
