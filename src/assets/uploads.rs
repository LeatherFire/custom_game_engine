//! Share immutable textures while assembling a set of models. Keep the
//! original level only until the batch ends, never inside a game object.
//! A lookup compares the actual pixels and size after all channel packing.
use super::{RgbaImage, TextureView};

const CAP: usize = 64 * 1024 * 1024;
const MAX_ENTRIES: usize = 128;

struct Entry<V> {
    image: RgbaImage,
    srgb: bool,
    view: V,
    mip_bytes: u64,
    hits: u32,
}

pub(super) struct Uploads<V = TextureView> {
    pub charts: super::charts::Charts,
    entries: Vec<Entry<V>>,
    bytes: usize,
}
impl<V> Default for Uploads<V> {
    fn default() -> Self {
        Self {
            charts: Default::default(),
            entries: Vec::new(),
            bytes: 0,
        }
    }
}

fn same(a: &RgbaImage, b: &RgbaImage, srgb: bool, old_srgb: bool) -> bool {
    srgb == old_srgb && a.dimensions() == b.dimensions() && a.as_raw() == b.as_raw()
}

impl<V: Clone> Uploads<V> {
    // Keep repeated surfaces hot, but allow a late model to share maps too.
    // Evict the oldest entry among those with the fewest hits. Only drop
    // staging references: submitted materials retain the actual GPU views.
    pub fn reserve(&mut self, img: &RgbaImage) -> bool {
        if img.len() > CAP {
            return false;
        }
        while self.entries.len() >= MAX_ENTRIES || img.len() > CAP - self.bytes {
            let victim = self
                .entries
                .iter()
                .enumerate()
                .min_by_key(|(_, entry)| entry.hits)
                .unwrap()
                .0;
            self.bytes -= self.entries.remove(victim).image.len();
        }
        true
    }

    pub fn store(&mut self, image: RgbaImage, srgb: bool, view: V, mip_bytes: u64) {
        debug_assert!(self.entries.len() < MAX_ENTRIES && image.len() <= CAP - self.bytes);
        self.bytes += image.len();
        self.entries.push(Entry {
            image,
            srgb,
            view,
            mip_bytes,
            hits: 0,
        });
    }

    pub fn get(&mut self, img: &RgbaImage, srgb: bool) -> Option<(V, u64)> {
        let index = self
            .entries
            .iter()
            .rposition(|old| same(&old.image, img, srgb, old.srgb))?;
        let mut entry = self.entries.remove(index);
        entry.hits = entry.hits.saturating_add(1);
        let result = (entry.view.clone(), entry.mip_bytes);
        self.entries.push(entry);
        Some(result)
    }

    pub fn clear(&mut self) {
        self.charts.end_batch();
        self.entries.clear();
        self.bytes = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn size_colour_space_and_every_channel_must_match() {
        let a = RgbaImage::new(256, 4);
        let mut b = a.clone();
        assert!(same(&a, &b, true, true));
        assert!(!same(&a, &b, false, true));
        assert!(!same(&a, &RgbaImage::new(512, 2), true, true));
        b.get_pixel_mut(255, 3).0[3] = 1;
        assert!(!same(&a, &b, true, true));
    }
    #[test]
    fn late_maps_share_without_evicting_the_most_reused_images() {
        let mut cache = Uploads::<usize>::default();
        let pixels = |index: u8| RgbaImage::from_pixel(64, 16, image::Rgba([index; 4]));
        for i in 0..MAX_ENTRIES {
            let img = pixels(i as u8);
            assert!(cache.reserve(&img));
            cache.store(img, false, i, 5640);
        }
        assert_eq!(cache.get(&pixels(0), false), Some((0, 5640)));
        for i in MAX_ENTRIES..(MAX_ENTRIES + 3) {
            let img = pixels(i as u8);
            assert!(cache.reserve(&img));
            cache.store(img, false, i, 5640);
            assert_eq!(cache.get(&pixels(i as u8), false), Some((i, 5640)));
        }
        assert_eq!(cache.entries.len(), MAX_ENTRIES);
        assert_eq!(cache.bytes, 4096 * MAX_ENTRIES);
        assert_eq!(cache.get(&pixels(0), false), Some((0, 5640)));
        assert!(cache.get(&pixels(0), true).is_none());
        for i in 1..4 {
            assert!(cache.get(&pixels(i), false).is_none())
        }
        // Model pressure from other decoded data without allocating 64 MiB.
        cache.bytes = CAP - 1;
        assert!(cache.reserve(&pixels(255)));
        assert_eq!(cache.bytes, CAP - 1 - 4096);
        assert!(cache.get(&pixels(4), false).is_none());
        cache.clear();
        assert_eq!(cache.bytes, 0);
        assert!(cache.get(&pixels(0), false).is_none());
    }
}
