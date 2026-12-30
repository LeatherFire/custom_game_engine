//! UI12 · Bırakma anında, kaymasız editör kamerası ve U03 yüzeyleriyle
//! tam içerme. Örtme gerektiğinde yalnız çerçevenin piksel merkezlerini sına.
use super::*;
use glam::{UVec2, Vec2, Vec4};

impl Engine {
    /// Panel hariç sol üst ve sağ alt, 0..1. Sıra D1 belge sırasıdır.
    pub fn editor_area_hits(&self, rect: [f32; 4], through: bool) -> Vec<u32> {
        let scene = self.editor_source();
        let Some(mount) = scene.documents.iter().next() else {
            return Vec::new();
        };
        let size = Vec2::new(self.size.0 as f32, self.size.1 as f32);
        let Some(mut area) = Area::new(rect, size, mount.doc.nodes.len(), through) else {
            return Vec::new();
        };
        let view = pixels(size) * self.editor_camera().0;
        for (entity, o) in scene.world.query::<&Object>().iter() {
            if Some(entity) == scene.hidden_avatar || scene.editor_hidden.contains(&o.id) {
                continue;
            }
            // 0 yalnız örter. Şasi, teker, kapı ve diğer bağlı parçalar aynı
            // kimliğe yazılır. Tek bir parça taşarsa araç seçilemez.
            let id = match o.shape {
                crate::scene::Shape::Ground => 0,
                _ if scene.editor_pick_locked.contains(&o.id) => 0,
                _ => self.editor_document_node(o.id).map_or(0, |i| i as u32 + 1),
            };
            let Some(meshes) = self.assets.meshes.get(&o.shape) else {
                continue;
            };
            let matrix = view * o.transform;
            for mesh in meshes {
                if let Some(surface) = triangles(mesh) {
                    area.add(id, matrix, mesh.min, mesh.max, surface);
                }
            }
        }
        area.hits()
    }
}

// Bölmeden önce x ve y'yi piksel uzayına al. Ters derinlik ve w korunur.
fn pixels(size: Vec2) -> Mat4 {
    let half = size * 0.5;
    Mat4::from_cols(
        Vec4::X * half.x,
        -Vec4::Y * half.y,
        Vec4::Z,
        Vec4::new(half.x, half.y, 0., 1.),
    )
}

struct Area<'a> {
    lo: Vec2,
    hi: Vec2,
    through: bool,
    // None henüz yüzey yok, Some(false) en az bir yüzey dışarı taşıyor.
    inside: Vec<Option<bool>>,
    draws: Vec<Draw<'a>>,
}

struct Draw<'a> {
    id: u32,
    matrix: Mat4,
    surface: &'a Surface,
    top: f32,
    bottom: f32,
}

impl<'a> Area<'a> {
    fn new(rect: [f32; 4], size: Vec2, nodes: usize, through: bool) -> Option<Self> {
        let [x, y, right, bottom] = rect;
        if rect.iter().any(|v| !(0.0..=1.).contains(v)) || x >= right || y >= bottom {
            return None;
        }
        Some(Self {
            lo: size * Vec2::new(x, y),
            hi: size * Vec2::new(right, bottom),
            through,
            inside: vec![None; nodes + 1],
            draws: Vec::new(),
        })
    }

    // Dört yan düzlem ile uzak ve yakın kırpma. Kamera arkasındaki bir
    // noktayı perspektif bölmeden sonra yanlışlıkla içeride sayma.
    fn outside(&self, p: Vec4) -> u8 {
        (p.x < self.lo.x * p.w) as u8
            | ((p.x > self.hi.x * p.w) as u8) << 1
            | ((p.y < self.lo.y * p.w) as u8) << 2
            | ((p.y > self.hi.y * p.w) as u8) << 3
            | ((p.z < 0.) as u8) << 4
            | ((p.z > p.w) as u8) << 5
    }

    fn add(&mut self, id: u32, matrix: Mat4, min: Vec3, max: Vec3, surface: &'a Surface) {
        let project = |v: Vec3| matrix * v.extend(1.);
        let mut all = u8::MAX;
        let mut any = 0;
        let (mut top, mut bottom) = (f32::INFINITY, f32::NEG_INFINITY);
        for corner in corners(Mat4::IDENTITY, min, max) {
            let p = project(corner.into());
            let mask = self.outside(p);
            all &= mask;
            any |= mask;
            if p.w > 0. {
                top = top.min(p.y / p.w);
                bottom = bottom.max(p.y / p.w);
            } else {
                (top, bottom) = (self.lo.y, self.hi.y);
            }
        }
        if id != 0 && self.inside[id as usize] != Some(false) {
            // Kutunun boş köşeleri taşıyorsa yalnız başvurulan köşeleri sına.
            let fits = |i: u32| self.outside(project(surface.positions[i as usize])) == 0;
            let inside = any == 0
                || (all == 0
                    && match &surface.indices {
                        Indices::Narrow(data) => data.iter().all(|&i| fits(i.into())),
                        Indices::Wide(data) => data.iter().all(|&i| fits(i)),
                    });
            self.inside[id as usize] = Some(inside);
        }
        // Seçilemeyen duvarın çerçeve içindeki kısmı yine örter.
        if !self.through && all == 0 {
            self.draws.push(Draw {
                id,
                matrix,
                surface,
                top,
                bottom,
            });
        }
    }

    fn hits(self) -> Vec<u32> {
        let mut ids: Vec<_> = self
            .inside
            .iter()
            .enumerate()
            .filter_map(|(i, &ok)| (ok == Some(true)).then_some(i as u32))
            .collect();
        if ids.is_empty() || self.through {
            return ids;
        }
        // Yüksek çözünürlükte şeritleri sırayla işle. Tam çözünürlük
        // korunurken geçici derinlik ve kimlik tamponu en çok 16 MiB.
        const PIXELS: usize = 2 * 1024 * 1024;
        let lo = self.lo.floor().as_uvec2();
        let hi = self.hi.ceil().as_uvec2();
        let width = (hi.x - lo.x) as usize;
        if width == 0 || width > PIXELS {
            return Vec::new();
        }
        let rows = (PIXELS / width).min((hi.y - lo.y) as usize);
        let mut buffer = vec![(0f32, 0u32); rows * width];
        let mut visible = vec![false; self.inside.len()];
        for y in (lo.y..hi.y).step_by(rows.max(1)) {
            let end = (y + rows as u32).min(hi.y);
            let mut strip = Strip {
                lo: UVec2::new(lo.x, y),
                hi: UVec2::new(hi.x, end),
                depth: &mut buffer,
            };
            for draw in &self.draws {
                if draw.bottom >= y as f32 && draw.top < end as f32 {
                    match &draw.surface.indices {
                        Indices::Narrow(data) => strip.draw(draw, data),
                        Indices::Wide(data) => strip.draw(draw, data),
                    }
                }
            }
            for &(_, id) in &buffer {
                visible[id as usize] = true;
            }
            if end < hi.y {
                buffer.fill((0., 0));
            }
        }
        ids.retain(|&i| visible[i as usize]);
        ids
    }
}

struct Strip<'a> {
    lo: UVec2,
    hi: UVec2,
    depth: &'a mut [(f32, u32)],
}

impl Strip<'_> {
    fn draw<I: Copy + Into<u32>>(&mut self, draw: &Draw, data: &[I]) {
        let point = |i: I| draw.matrix * draw.surface.positions[i.into() as usize].extend(1.);
        for tri in data.chunks_exact(3) {
            let vertices = [tri[0], tri[1], tri[2]].map(point);
            if vertices.iter().all(|v| v.z <= v.w) {
                self.triangle(draw, vertices);
                continue;
            }
            // Gözün arkasına uzanan zemin veya duvar, yakında kalan
            // parçasıyla örtebilir. Bölmeden önce yakın düzlemde kırp.
            let mut poly = [Vec4::ZERO; 4];
            let mut n = 0;
            let mut a = vertices[2];
            for b in vertices {
                let (da, db) = (a.w - a.z, b.w - b.z);
                if (da >= 0.) != (db >= 0.) {
                    // İki komşu üçgende de aynı uçtan başla. Aksi halde
                    // tek piksellik bir çatlak arkadaki nesneyi seçebilir.
                    poly[n] = if da >= 0. {
                        a.lerp(b, da / (da - db))
                    } else {
                        b.lerp(a, db / (db - da))
                    };
                    n += 1;
                }
                if db >= 0. {
                    poly[n] = b;
                    n += 1;
                }
                a = b;
            }
            for i in 2..n {
                self.triangle(draw, [poly[0], poly[i - 1], poly[i]]);
            }
        }
    }

    fn triangle(&mut self, draw: &Draw, points: [Vec4; 3]) {
        let [a, b, c] = points.map(|p| p.truncate() / p.w);
        let min = a.min(b).min(c).truncate() - 0.5;
        let max = a.max(b).max(c).truncate() + 0.5;
        let lo = min.ceil().as_uvec2().max(self.lo);
        let hi = max.floor().as_uvec2().min(self.hi);
        if hi.x <= lo.x || hi.y <= lo.y {
            return;
        }
        // Ekranda Y aşağı gider. U03 ile aynı tek/çift yüz kararı.
        let origin = a.truncate().as_dvec2();
        let ab = b.truncate().as_dvec2() - origin;
        let ac = c.truncate().as_dvec2() - origin;
        let area = ab.perp_dot(ac);
        if area == 0. || (!draw.surface.double_sided && area > 0.) {
            return;
        }
        let width = (self.hi.x - self.lo.x) as usize;
        let inverse = area.recip();
        const EDGE: f64 = 1e-12;
        for y in lo.y..hi.y {
            let row = (y - self.lo.y) as usize * width;
            for x in lo.x..hi.x {
                let ap = glam::DVec2::new(x as f64 + 0.5, y as f64 + 0.5) - origin;
                let u = ap.perp_dot(ac) * inverse;
                let v = ab.perp_dot(ap) * inverse;
                if u >= -EDGE && v >= -EDGE && u + v <= 1. + EDGE {
                    let depth = a.z + (b.z - a.z) * u as f32 + (c.z - a.z) * v as f32;
                    let pixel = &mut self.depth[row + (x - self.lo.x) as usize];
                    if depth > pixel.0 {
                        *pixel = (depth, draw.id);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Vec2 = Vec2::splat(100.);
    const FRAME: [f32; 4] = [0.3, 0.3, 0.7, 0.7];
    const MIN: Vec3 = Vec3::new(-0.5, -0.5, 0.);
    const MAX: Vec3 = Vec3::new(0.5, 0.5, 0.);

    fn panel(narrow: bool) -> Surface {
        Surface {
            parts: Vec::new(),
            base: Vec3::ONE,
            positions: Box::new([MIN, Vec3::new(0.5, -0.5, 0.), MAX, Vec3::new(-0.5, 0.5, 0.)]),
            indices: if narrow {
                Indices::Narrow(Box::new([0, 1, 2, 0, 2, 3]))
            } else {
                Indices::Wide(Box::new([0, 1, 2, 0, 2, 3]))
            },
            double_sided: false,
        }
    }

    fn camera() -> Camera {
        Camera {
            mount: None,
            eye: Vec3::ZERO,
            focus: Vec3::NEG_Z,
            fov: 90.,
        }
    }

    fn at(x: f32, z: f32) -> Mat4 {
        pixels(SIZE) * clip(camera(), 1.) * Mat4::from_translation(Vec3::new(x, 0., z))
    }

    #[test]
    fn one_column_visible_behind_an_overlapping_panel() {
        let (front, back) = (panel(true), panel(false));
        for through in [false, true] {
            let mut area = Area::new(FRAME, SIZE, 3, through).unwrap();
            area.add(3, at(0., -4.), MIN, MAX, &back);
            // Etkin x aralığı 37,5…62,5. Sağda yalnız x=63,5 açık.
            area.add(2, at(0., -2.), MIN, MAX, &front);
            area.add(1, at(0.62, -4.), MIN, MAX, &back);
            assert_eq!(
                area.hits(),
                if through { vec![1, 2, 3] } else { vec![1, 2] }
            );
        }
    }

    #[test]
    fn whole_owner_must_fit_even_if_one_piece_is_offscreen() {
        let face = panel(true);
        for through in [false, true] {
            let mut area = Area::new(FRAME, SIZE, 4, through).unwrap();
            area.add(1, at(-8., -2.), MIN, MAX, &face);
            area.add(1, at(0., -3.), MIN, MAX, &face);
            area.add(2, at(0., -4.), MIN, MAX, &face);
            area.add(2, at(1., -2.), MIN, MAX, &face);
            // Gevşek sınır kutusu taşıyor, çizilen dört köşe içeride.
            area.add(3, at(0., -2.), MIN * 2., MAX * 2., &face);
            area.add(3, at(0., -5.), MIN, MAX, &face);
            assert_eq!(area.hits(), [3]);
        }
    }

    #[test]
    fn camera_planes_clip_blockers_and_reject_candidates_in_both_modes() {
        let face = panel(false);
        for through in [false, true] {
            let mut area = Area::new(FRAME, SIZE, 5, through).unwrap();
            area.add(1, at(0., 2.), MIN, MAX, &face);
            area.add(
                2,
                at(0., -0.03) * Mat4::from_scale(Vec3::splat(0.01)),
                MIN,
                MAX,
                &face,
            );
            area.add(3, at(0., -501.), MIN, MAX, &face);
            area.add(4, at(0., -2.), MIN, MAX, &face);
            // Kamera düzlemini kesen duvarın görünen parçası 4'ü örtüyor.
            area.add(
                5,
                at(0., -0.2) * Mat4::from_rotation_y(0.7),
                MIN,
                MAX,
                &face,
            );
            assert_eq!(area.hits(), if through { vec![4] } else { vec![] });
        }
    }

    #[test]
    fn ground_only_blocks_and_back_facing_glass_does_not() {
        let face = panel(true);
        for through in [false, true] {
            let mut area = Area::new(FRAME, SIZE, 3, through).unwrap();
            area.add(0, at(0., -2.), MIN, MAX, &face);
            area.add(1, at(0., -4.), MIN, MAX, &face);
            area.add(
                2,
                at(0., -1.) * Mat4::from_rotation_y(std::f32::consts::PI),
                MIN,
                MAX,
                &face,
            );
            area.add(3, at(0.92, -4.), MIN, MAX, &face);
            assert_eq!(area.hits(), if through { vec![1, 3] } else { vec![3] });
        }
    }

    #[test]
    fn clipped_depth_matches_single_pick_at_pixel_centers() {
        let mut face = panel(true);
        face.double_sided = true;
        let size = UVec2::new(64, 40);
        let aspect = size.x as f32 / size.y as f32;
        let model = Mat4::from_translation(Vec3::new(0.025, 0.07, -0.22))
            * Mat4::from_rotation_y(0.83)
            * Mat4::from_rotation_z(-0.18);
        let draw = Draw {
            id: 1,
            matrix: pixels(size.as_vec2()) * clip(camera(), aspect) * model,
            surface: &face,
            top: 0.,
            bottom: 40.,
        };
        let mut buffer = vec![(0., 0); (size.x * size.y) as usize];
        let mut strip = Strip {
            lo: UVec2::ZERO,
            hi: size,
            depth: &mut buffer,
        };
        let Indices::Narrow(data) = &face.indices else {
            unreachable!()
        };
        strip.draw(&draw, data);
        for y in 0..size.y {
            for x in 0..size.x {
                let uv = (Vec2::new(x as f32, y as f32) + 0.5) / size.as_vec2();
                let (ray, far) = Ray::view(camera(), aspect, uv.into()).unwrap();
                let local = ray
                    .local(model, model.w_axis.truncate().as_dvec3())
                    .unwrap();
                let mut nearest = Nearest {
                    depth: far,
                    part: None,
                };
                face.intersect(&local, 1, &mut nearest);
                let (depth, id) = buffer[(y * size.x + x) as usize];
                assert_eq!(id == 1, nearest.depth < far, "{x}, {y}");
                if id == 1 {
                    let p = clip(camera(), aspect)
                        .project_point3((ray.direction * nearest.depth).as_vec3());
                    assert!((depth - p.z).abs() < 1e-5, "{x}, {y}");
                }
            }
        }
    }

    #[test]
    fn visible_ids_accumulate_across_strips() {
        let face = panel(true);
        let mut area = Area::new([0., 0., 1., 1.], Vec2::new(2048., 1050.), 2, false).unwrap();
        for (id, y) in [(1, 10.), (2, 1040.)] {
            let matrix = Mat4::from_translation(Vec3::new(50., y, 0.5))
                * Mat4::from_scale(Vec3::new(10., -10., 1.));
            area.add(id, matrix, MIN, MAX, &face);
        }
        assert_eq!(area.hits(), [1, 2]);
    }
}
