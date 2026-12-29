use super::Layout;
use luma_engine::editor_scene::Viewpoint;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

const MAX: u64 = 384 * 1024;

pub(in crate::editor) fn read_settings(path: &Path) -> io::Result<Vec<u8>> {
    let meta = path.symlink_metadata()?;
    if !meta.is_file() || meta.len() > MAX {
        return Err(io::Error::other("invalid settings file"));
    }
    let mut data = Vec::new();
    fs::File::open(path)?.take(MAX + 1).read_to_end(&mut data)?;
    if data.len() > MAX as usize {
        return Err(io::Error::other("settings file too large"));
    }
    Ok(data)
}

pub(in crate::editor) fn save_settings(path: &Path, settings: &impl Serialize) -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let data = serde_json::to_vec_pretty(settings)?;
    if data.len() > MAX as usize || path.symlink_metadata().is_ok_and(|m| !m.is_file()) {
        return Err(io::Error::other("invalid settings destination"));
    }
    fs::create_dir_all(
        path.parent()
            .ok_or_else(|| io::Error::other("settings path"))?,
    )?;
    let temp = path.with_extension(format!(
        "{}.{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)?;
    let write = || {
        file.write_all(&data)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
    };
    let result = write();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(in crate::editor) struct Snap {
    pub linear: bool,
    pub angular: bool,
    pub scaling: bool,
    pub meters: f64,
    pub degrees: f32,
    pub percent: f32,
}
impl Default for Snap {
    fn default() -> Self {
        Self {
            linear: false,
            angular: false,
            scaling: false,
            meters: 0.25,
            degrees: 15.,
            percent: 10.,
        }
    }
}
impl Snap {
    pub fn valid(self) -> bool {
        (0.001..=100.).contains(&self.meters)
            && (0.1..=180.).contains(&self.degrees)
            && (0.1..=100.).contains(&self.percent)
    }
    pub fn distance(self, value: f64) -> f64 {
        if self.linear {
            (value / self.meters).round() * self.meters
        } else {
            value
        }
    }
    pub fn angle(self, value: f32) -> f32 {
        if self.angular {
            (value.to_degrees() / self.degrees).round() * self.degrees.to_radians()
        } else {
            value
        }
    }
    pub fn factor(self, value: f32) -> f32 {
        if !self.scaling {
            return value;
        }
        let step = self.percent / 100.;
        (1. + ((value - 1.) / step).round() * step).max(0.001)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(in crate::editor) struct Preferences {
    pub snap: Snap,
    pub continuous: bool,
    pub orbit: f32,
    pub zoom: f32,
    pub pan: f32,
    pub invert_y: bool,
    pub invert_zoom: bool,
    pub framing: f64,
    pub axes: bool,
    pub bounds: bool,
    pub light_markers: bool,
    pub light_radius: bool,
    pub grid: bool,
    pub grid_y: f64,
    pub grid_size: f64,
    pub thirds: bool,
    pub safety: bool,
    pub reticle: bool,
    pub ratio: usize,
    pub toolbar: bool,
    pub labels: bool,
    pub precision: usize,
    pub bookmarks: BTreeMap<String, [Option<Viewpoint>; 4]>,
    pub layouts: [Option<Layout>; 3],
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            snap: Snap::default(),
            continuous: false,
            orbit: 1.,
            zoom: 1.,
            pan: 1.,
            invert_y: false,
            invert_zoom: false,
            framing: 1.15,
            axes: true,
            bounds: true,
            light_markers: true,
            light_radius: true,
            grid: false,
            grid_y: 0.,
            grid_size: 1.,
            thirds: false,
            safety: false,
            reticle: false,
            ratio: 0,
            toolbar: true,
            labels: true,
            precision: 2,
            bookmarks: BTreeMap::default(),
            layouts: Default::default(),
        }
    }
}
impl Preferences {
    fn path() -> Option<PathBuf> {
        Some(Layout::path()?.with_file_name("preferences-v1.json"))
    }
    pub fn valid(&self) -> bool {
        self.snap.valid()
            && [self.orbit, self.zoom, self.pan]
                .iter()
                .all(|v| (0.05..=5.).contains(v))
            && (1.0..=4.).contains(&self.framing)
            && (-1e10..=1e10).contains(&self.grid_y)
            && (0.01..=100.).contains(&self.grid_size)
            && self.ratio < 5
            && (1..=5).contains(&self.precision)
            && self.layouts.iter().flatten().all(Layout::valid)
            && self.bookmarks.len() <= 256
            && self.bookmarks.iter().all(|(scene, slots)| {
                !scene.is_empty()
                    && scene.len() <= 72
                    && scene.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                    && slots.iter().flatten().all(|v| v.valid())
            })
    }
    pub fn load() -> io::Result<Self> {
        let path = Self::path().ok_or_else(|| io::Error::other("HOME"))?;
        match read_settings(&path) {
            Ok(data) => {
                let p: Self = serde_json::from_slice(&data)?;
                if p.valid() {
                    Ok(p)
                } else {
                    Err(io::Error::other("preferences-v1.json"))
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }
    pub fn save(&self) -> io::Result<()> {
        if !self.valid() {
            return Err(io::Error::other("preferences-v1.json"));
        }
        save_settings(&Self::path().ok_or_else(|| io::Error::other("HOME"))?, self)
    }
    pub fn reset_controls(&mut self) {
        *self = Self {
            bookmarks: std::mem::take(&mut self.bookmarks),
            layouts: std::mem::take(&mut self.layouts),
            ..Default::default()
        }
    }
}
