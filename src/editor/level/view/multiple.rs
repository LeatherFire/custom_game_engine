//! UI11 · Yerel dönüşüm yalnız seçim köklerine, diğer alanlar ilgili bileşenlere yazılır.
use super::*;
use egui::{Align, Button, Label, Layout};
use std::ops::RangeInclusive;

#[derive(Clone, Copy)]
struct Field<T> {
    primary: T,
    mixed: bool,
}

// Birincil nesne bu bölüme katılmıyorsa uygun son seçimi kullan.
fn field<T: PartialEq>(mut values: impl DoubleEndedIterator<Item = T>) -> Field<T> {
    let primary = values.next_back().unwrap();
    let mixed = values.any(|v| v != primary);
    Field { primary, mixed }
}

fn section(ui: &mut Ui, name: &str, count: usize, total: usize) {
    ui.add_space(2.);
    egui::Frame::new()
        .fill(FIELD)
        .corner_radius(4)
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(Text::new(name).font(bold(12.)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let tint = if count == total { MUTED } else { BLUE };
                    ui.label(
                        Text::new(format!("{count} / {total}"))
                            .font(bold(11.))
                            .color(tint),
                    );
                });
            });
        });
}

// Karışık alana birincil değerin kendisini yazmak da düzenlemedir.
// Biçimlendirilmiş sayıya yalnızca odaklanıp çıkmak hassasiyeti değiştirmez.
fn drag(
    ui: &mut Ui,
    w: f32,
    value: Field<f64>,
    range: RangeInclusive<f64>,
    speed: f64,
) -> (egui::Response, Option<f64>) {
    let Field { primary, mixed } = value;
    let display = if mixed {
        "—".to_owned()
    } else {
        let digits = ((w - 10.) / 7.5).max(4.) as usize;
        let places = digits
            .saturating_sub(format!("{primary:.0}").len() + 1)
            .min(5);
        let text = format!("{primary:.places$}");
        let text = if places == 0 {
            &text
        } else {
            text.trim_end_matches('0').trim_end_matches('.')
        };
        if text.len() <= digits && (primary == 0. || !matches!(text, "0" | "-0")) {
            text.to_owned()
        } else {
            let places = digits
                .saturating_sub(format!("{primary:.0e}").len() + 1)
                .min(5);
            format!("{primary:.places$e}")
        }
    };
    let mut edit = None;
    let widget = DragValue::from_get_set(|write| {
        if let Some(v) = write.filter(|v| v.is_finite()) {
            edit = Some(v.clamp(*range.start(), *range.end()));
        }
        edit.unwrap_or(primary)
    })
    .update_while_editing(false)
    .speed(speed)
    .range(range.clone())
    .clamp_existing_to_range(false)
    .max_decimals(5)
    .custom_formatter(|_, _| display.clone())
    .custom_parser(|s| {
        if s == display {
            return None;
        }
        s.trim().replace('−', "-").replace(',', ".").parse().ok()
    });
    let response = ui.add_sized([w, 22.], widget);
    (
        response,
        edit.filter(|&v| ui.is_enabled() && (mixed || v != primary)),
    )
}

fn scalar(
    ui: &mut Ui,
    name: &str,
    values: impl DoubleEndedIterator<Item = f32>,
    range: RangeInclusive<f64>,
    speed: f64,
) -> Option<f32> {
    ui.horizontal(|ui| {
        let value = field(values.map(f64::from));
        let (response, edit) = drag(ui, 77., value, range, speed);
        response.on_hover_text(format!("{name}   ·   {}", value.primary as f32));
        ui.add(Label::new(Text::new(name).size(12.)).truncate())
            .on_hover_text(name);
        edit.map(|v| v as f32)
    })
    .inner
}

fn tint<'a>(
    ui: &mut Ui,
    l: Lang,
    values: impl DoubleEndedIterator<Item = &'a str>,
) -> Option<String> {
    let mut values = values;
    let primary = values.next_back().unwrap();
    let mixed = values.any(|v| !v.eq_ignore_ascii_case(primary));
    let mut rgb = [1, 3, 5].map(|i| u8::from_str_radix(&primary[i..i + 2], 16).unwrap_or(255));
    ui.horizontal(|ui| {
        let changed = ui.color_edit_button_srgb(&mut rgb).changed();
        let apply = if mixed {
            ui.label(Text::new("—").color(WARM));
            ui.small_button(primary)
                .on_hover_text(l.t("Bu rengi hepsine uygula", "Apply this color to all"))
                .clicked()
        } else {
            ui.monospace(primary);
            false
        };
        ui.label(l.t("Renk", "Color"));
        (changed || apply).then(|| format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]))
    })
    .inner
}

// Belgeyi ilk değişiklikte bir kez kopyala.
struct Edits<'a> {
    current: &'a Version,
    next: Option<Version>,
}

impl Edits<'_> {
    fn apply(&mut self, ids: &[usize], mut update: impl FnMut(&mut Node)) {
        let next = self.next.get_or_insert_with(|| self.current.clone());
        for &i in ids {
            update(&mut next.doc.nodes[i]);
        }
    }
}

#[derive(Clone, Copy)]
enum Row {
    Position,
    Rotation,
    Scale,
    BoxSize,
}

impl Row {
    fn value(self, n: &Node, axis: usize) -> f64 {
        match self {
            Self::Position => n.transform.position[axis],
            Self::Rotation => n.transform.rotation[axis].to_degrees(),
            Self::Scale => n.transform.scale[axis],
            Self::BoxSize => n.body.unwrap().box_size.unwrap()[axis],
        }
    }

    fn set(self, n: &mut Node, axis: usize, value: f64) {
        let t = &mut n.transform;
        match self {
            Self::Position => t.position[axis] = value,
            Self::Rotation => t.rotation[axis] = value.to_radians(),
            Self::Scale if n.mesh == Some(Mesh::Sphere) && n.body.is_some() => {
                let factor = value / t.scale[axis];
                t.scale = t.scale.map(|s| s * factor);
            }
            Self::Scale => t.scale[axis] = value,
            Self::BoxSize => {
                if let Some(size) = n.body.as_mut().and_then(|b| b.box_size.as_mut()) {
                    size[axis] = value;
                }
            }
        }
    }

    fn show(self, ui: &mut Ui, l: Lang, ids: &[usize], edits: &mut Edits) {
        let (name, speed) = match self {
            Self::Position => (l.t("Konum · m", "Pos · m"), 0.01),
            Self::Rotation => (l.t("Dönüş · °", "Rotate · °"), 0.25),
            Self::Scale => (l.t("Ölçek", "Scale"), 0.01),
            Self::BoxSize => (l.t("Kutu · m", "Box · m"), 0.005),
        };
        let wide = ui.available_width() >= 241.;
        let title = Text::new(name).size(11.5).color(MUTED);
        if !wide {
            ui.label(title.clone());
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.;
            ui.spacing_mut().button_padding.x = 3.;
            if wide {
                ui.add_sized([56., 22.], Label::new(title).halign(Align::Min));
            }
            let w = (ui.available_width() - 6.) / 3.;
            for (axis, (letter, color)) in [
                ("X", Color32::from_rgb(235, 115, 116)),
                ("Y", GREEN),
                ("Z", BLUE),
            ]
            .into_iter()
            .enumerate()
            {
                let value = field(
                    ids.iter()
                        .map(|&i| self.value(&edits.current.doc.nodes[i], axis)),
                );
                let range = if matches!(self, Self::Scale | Self::BoxSize) {
                    0.00001..=1e6
                } else {
                    -1e9..=1e9
                };
                let (r, edit) = drag(ui, w, value, range, speed);
                ui.painter()
                    .rect_filled(r.rect.with_max_x(r.rect.min.x + 2.), 1, color);
                r.on_hover_text(format!("{name}   ·   {letter}   {}", value.primary));
                if let Some(x) = edit {
                    edits.apply(ids, |n| self.set(n, axis, x));
                }
            }
        });
    }
}

fn set_body(n: &mut Node, mode: Option<bool>) {
    n.body = mode.map(|dynamic| Body {
        dynamic,
        ..n.body.unwrap_or_else(|| Body {
            box_size: matches!(n.mesh, Some(Mesh::Model(_))).then_some([1.; 3]),
            ..Body::default()
        })
    })
}

fn collision(
    ui: &mut Ui,
    l: Lang,
    meshes: &[usize],
    total: usize,
    edits: &mut Edits,
) -> Result<(), String> {
    let doc = &edits.current.doc;
    let nodes = &doc.nodes;
    let mode = field(meshes.iter().map(|&i| nodes[i].body.map(|b| b.dynamic)));
    let name = if mode.mixed {
        l.t("Çarpışma   —", "Collision   —")
    } else {
        l.t("Çarpışma", "Collision")
    };
    section(ui, name, meshes.len(), total);
    let parents: HashSet<_> = nodes.iter().filter_map(|n| n.parent.as_deref()).collect();
    let dynamic = meshes.iter().all(|&i| {
        let n = &nodes[i];
        matches!(n.mesh, Some(Mesh::Box | Mesh::Sphere))
            && !parents.contains(n.id.as_str())
            && n.light.is_none()
            && n.sun.is_none()
            && n.camera.is_none()
    });
    let mut spheres = meshes
        .iter()
        .copied()
        .filter(|&i| nodes[i].mesh == Some(Mesh::Sphere) && nodes[i].body.is_none())
        .peekable();
    let uniform = if spheres.peek().is_some() {
        let world = doc.resolve()?;
        spheres.all(|i| {
            let scale = world[i].scale.as_vec3();
            scale.min_element() == scale.max_element()
        })
    } else {
        true
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.;
        ui.spacing_mut().button_padding.x = 2.;
        let w = (ui.available_width() - 6.) / 3.;
        for (v, name, tint) in [
            (None, l.t("Kapalı", "Off"), WARM),
            (Some(false), l.t("Sabit", "Fixed"), GREEN),
            (Some(true), l.t("Dinamik", "Dynamic"), BLUE),
        ] {
            let active = !mode.mixed && mode.primary == v;
            let enabled = v.is_none() || uniform && (v != Some(true) || dynamic);
            let button = Button::new(
                Text::new(name)
                    .font(bold(if w < 60. { 10.5 } else { 11.5 }))
                    .color(if active { tint } else { TEXT }),
            )
            .fill(if active {
                tint.linear_multiply(0.17)
            } else {
                FIELD
            })
            .stroke((
                1.,
                if active {
                    tint.gamma_multiply(0.72)
                } else {
                    LINE
                },
            ))
            .min_size(vec2(w, 25.));
            if ui
                .add_enabled(enabled, button)
                .on_disabled_hover_text(if !uniform {
                    l.t(
                        "Küre için eşit dünya ölçeği gerekir.",
                        "A sphere needs uniform world scale.",
                    )
                } else {
                    l.t(
                        "Yalnız alt nesnesi, ışığı veya kamerası olmayan küp ve küreler.",
                        "Only cubes and spheres without children, lights or cameras.",
                    )
                })
                .clicked()
                && !active
            {
                edits.apply(meshes, |n| set_body(n, v));
            }
        }
    });
    let bodies: Vec<_> = meshes
        .iter()
        .copied()
        .filter(|&i| nodes[i].body.is_some())
        .collect();
    if !bodies.is_empty() {
        let grip = bodies.iter().map(|&i| nodes[i].body.unwrap().grip);
        if let Some(x) = scalar(ui, l.t("Lastik tutuşu", "Tire grip"), grip, 0.0..=4., 0.01) {
            edits.apply(&bodies, |n| {
                if let Some(b) = &mut n.body {
                    b.grip = x;
                }
            });
        }
        let boxes: Vec<_> = bodies
            .iter()
            .copied()
            .filter(|&i| nodes[i].body.unwrap().box_size.is_some())
            .collect();
        if !boxes.is_empty() {
            Row::BoxSize.show(ui, l, &boxes, edits);
        }
    }
    Ok(())
}

// Henüz malzemesi olmayan geometriyi de düzenle. Yalnızca değiştirilen
// katsayıyı yazarken görünür rengi ve glTF çarpanlarını oyundan devral.
fn material(n: &Node) -> Material {
    use luma_engine::game::Object;
    if let Some(m) = &n.material {
        return m.clone();
    }
    let m = match n.mesh.as_ref().unwrap() {
        Mesh::Box => Object::cube(),
        Mesh::Ground => Object::ground(),
        Mesh::Sphere => Object::sphere(),
        Mesh::Model(path) => Object::model(path.as_str()),
    }
    .material;
    let [r, g, b] = m.color.map(|x| (x * 255.).round() as u8);
    Material {
        color: format!("#{r:02x}{g:02x}{b:02x}"),
        metallic: m.metallic,
        roughness: m.roughness,
    }
}

fn materials(ui: &mut Ui, l: Lang, meshes: &[usize], edits: &mut Edits) {
    let values: Vec<_> = meshes
        .iter()
        .map(|&i| material(&edits.current.doc.nodes[i]))
        .collect();
    let color = tint(ui, l, values.iter().map(|m| m.color.as_str()));
    let metallic = scalar(
        ui,
        l.t("Metalik", "Metallic"),
        values.iter().map(|m| m.metallic),
        0.0..=1.,
        0.01,
    );
    let roughness = scalar(
        ui,
        l.t("Pürüzlülük", "Roughness"),
        values.iter().map(|m| m.roughness),
        0.0..=1.,
        0.01,
    );
    if color.is_some() || metallic.is_some() || roughness.is_some() {
        edits.apply(meshes, |n| {
            let mut m = material(n);
            if color
                .as_ref()
                .is_some_and(|c| !m.color.eq_ignore_ascii_case(c))
                || metallic.is_some_and(|v| m.metallic != v)
                || roughness.is_some_and(|v| m.roughness != v)
            {
                if let Some(c) = &color {
                    m.color.clone_from(c);
                }
                if let Some(x) = metallic {
                    m.metallic = x;
                }
                if let Some(x) = roughness {
                    m.roughness = x;
                }
                n.material = Some(m);
            }
        });
    }
}

fn lights(ui: &mut Ui, l: Lang, ids: &[usize], edits: &mut Edits) {
    let nodes = &edits.current.doc.nodes;
    let lamps = || ids.iter().map(|&i| nodes[i].light.as_ref().unwrap());
    let kind = field(lamps().map(|s| s.kind));
    ui.horizontal(|ui| {
        if kind.mixed {
            ui.colored_label(WARM, "—");
        }
        for (k, name) in [
            (LightKind::Point, l.t("Nokta", "Point")),
            (LightKind::Spot, "Spot"),
        ] {
            if ui
                .selectable_label(!kind.mixed && k == kind.primary, name)
                .clicked()
            {
                edits.apply(ids, |n| n.light.as_mut().unwrap().kind = k);
            }
        }
    });
    if let Some(c) = tint(ui, l, lamps().map(|s| s.color.as_str())) {
        edits.apply(ids, |n| n.light.as_mut().unwrap().color.clone_from(&c));
    }
    if let Some(x) = scalar(
        ui,
        l.t("Şiddet", "Intensity"),
        lamps().map(|s| s.intensity),
        0.0..=1e8,
        0.1,
    ) {
        edits.apply(ids, |n| n.light.as_mut().unwrap().intensity = x);
    }
    if let Some(x) = scalar(
        ui,
        l.t("Menzil · m", "Range · m"),
        lamps().map(|s| s.range),
        0.001..=1e6,
        0.05,
    ) {
        edits.apply(ids, |n| n.light.as_mut().unwrap().range = x);
    }
    let shadow = field(lamps().map(|s| s.shadow));
    let mut checked = !shadow.mixed && shadow.primary;
    if ui
        .add(
            egui::Checkbox::new(&mut checked, l.t("Gölge üret", "Cast shadows"))
                .indeterminate(shadow.mixed),
        )
        .changed()
    {
        edits.apply(ids, |n| n.light.as_mut().unwrap().shadow = checked);
    }
    if !kind.mixed && kind.primary == LightKind::Spot {
        if let Some(x) = scalar(
            ui,
            l.t("Yarı açı · °", "Half angle · °"),
            lamps().map(|s| s.angle_deg),
            0.6..=89.4,
            0.25,
        ) {
            edits.apply(ids, |n| n.light.as_mut().unwrap().angle_deg = x);
        }
        if let Some(x) = scalar(
            ui,
            l.t("Yumuşaklık", "Penumbra"),
            lamps().map(|s| s.penumbra),
            0.0..=1.,
            0.01,
        ) {
            edits.apply(ids, |n| n.light.as_mut().unwrap().penumbra = x);
        }
    }
}

fn properties(
    ui: &mut Ui,
    l: Lang,
    current: &Version,
    ids: &[usize],
) -> Result<Option<Version>, String> {
    let mut edits = Edits {
        current,
        next: None,
    };
    let nodes = &current.doc.nodes;
    let roots: HashSet<_> = current.roots().into_iter().collect();
    let roots: Vec<_> = ids.iter().copied().filter(|i| roots.contains(i)).collect();
    let total = ids.len();
    let scales: Vec<_> = roots
        .iter()
        .copied()
        .filter(|&i| nodes[i].vehicle.is_none())
        .collect();
    let meshes: Vec<_> = ids
        .iter()
        .copied()
        .filter(|&i| nodes[i].mesh.is_some())
        .collect();
    let lamps: Vec<_> = ids
        .iter()
        .copied()
        .filter(|&i| nodes[i].light.is_some())
        .collect();
    ui.style_mut().explanation_tooltips = false;
    section(
        ui,
        l.t("Yerel dönüşüm", "Local transform"),
        roots.len(),
        total,
    );
    if roots.len() != total {
        ui.label(
            Text::new(l.t(
                "Alt nesneler üst nesneyi izler.",
                "Children follow their parents.",
            ))
            .size(11.5)
            .color(MUTED),
        );
    }
    Row::Position.show(ui, l, &roots, &mut edits);
    Row::Rotation.show(ui, l, &roots, &mut edits);
    if !scales.is_empty() {
        Row::Scale.show(ui, l, &scales, &mut edits);
        if scales.len() != roots.len() {
            ui.label(
                Text::new(l.t("Araç ölçeği sabit.", "Vehicle scale is fixed."))
                    .size(11.5)
                    .color(MUTED),
            );
        }
    }
    if !meshes.is_empty() {
        collision(ui, l, &meshes, total, &mut edits)?;
        section(ui, l.t("Malzeme", "Material"), meshes.len(), total);
        materials(ui, l, &meshes, &mut edits);
    }
    if !lamps.is_empty() {
        section(ui, l.t("Işık", "Light"), lamps.len(), total);
        lights(ui, l, &lamps, &mut edits);
    }
    if let Some(next) = &edits.next {
        if next.doc == current.doc {
            return Ok(None);
        }
        next.doc.resolve()?;
    }
    Ok(edits.next)
}

impl Level {
    pub(super) fn multiple(&mut self, ui: &mut Ui, l: Lang, editing: bool) {
        let current = &self.current;
        let chosen = current.selected_ids();
        let index: HashMap<_, _> = current
            .doc
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.id.as_str(), i))
            .collect();
        let ids: Vec<_> = chosen
            .iter()
            .filter_map(|id| index.get(id).copied())
            .collect();
        if ids.len() != chosen.len() || ids.is_empty() {
            self.message = Some(
                l.t("Seçili nesne bulunamadı", "Selected object not found")
                    .into(),
            );
            return;
        }
        let primary = &current.doc.nodes[*ids.last().unwrap()];
        ScrollArea::vertical()
            .id_salt(("level-multiple", &chosen))
            .auto_shrink([false; 2])
            .min_scrolled_height(0.)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        Text::new(format!("{} {}", ids.len(), l.t("nesne seçili", "selected")))
                            .font(bold(13.))
                            .color(BLUE),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(editing, Button::new(l.t("Odakla", "Frame")).small())
                            .clicked()
                        {
                            self.focus = true;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(
                        Text::new(l.t("Birincil", "Primary"))
                            .size(11.5)
                            .color(MUTED),
                    );
                    let (r, _) = ui.allocate_exact_size(vec2(18., 20.), egui::Sense::hover());
                    tree::icon(ui.painter(), r.center(), primary, kind(primary, l).1);
                    ui.add(Label::new(Text::new(label(primary)).font(bold(12.))).truncate())
                        .on_hover_text(format!("{}  ·  {}", label(primary), primary.id));
                });
                ui.horizontal(|ui| {
                    ui.label(
                        Text::new(l.t("—  Farklı değerler", "—  Mixed values"))
                            .size(11.5)
                            .color(WARM),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        for (s, c) in [
                            ("Z", BLUE),
                            ("Y", GREEN),
                            ("X", Color32::from_rgb(235, 115, 116)),
                        ] {
                            ui.label(Text::new(s).font(bold(11.)).color(c));
                        }
                    });
                });
                let result = ui
                    .push_id((&chosen, editing), |ui| {
                        ui.add_enabled_ui(editing, |ui| properties(ui, l, current, &ids))
                            .inner
                    })
                    .inner;
                match result {
                    Ok(Some(v)) if editing => self.next = Some(v),
                    Err(e) => self.message = Some(e),
                    _ => (),
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::level::tests::sandbox;
    use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};

    // Ekran koordinatlarını sabitlemeden gerçek paneldeki etikete tıkla.
    // Sayı girişinde "—" ilk karışık eksen, diğer etiketlerde sayı soldadır.
    fn edit(
        level: &mut Level,
        l: Lang,
        enabled: bool,
        target: &str,
        typed: Option<&str>,
    ) -> Option<Document> {
        let ctx = egui::Context::default();
        crate::editor::theme::setup(&ctx);
        let width = if l == Lang::Tr { 194. } else { 310. };
        let mut frame = |events| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 1000.))),
                events,
                ..Default::default()
            };
            ctx.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        level.details(ui, l, enabled);
                        assert!(ui.min_rect().width() <= width + 1.);
                    });
            })
        };
        let idle = frame(vec![]);
        let mut pos = idle
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == target => {
                    Some(t.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Alan bulunamadı · {target}"));
        if typed.is_some() && target != "—" {
            pos.x = 36.;
        }
        for pressed in [true, false] {
            frame(vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    pressed,
                    button: PointerButton::Primary,
                    modifiers: Modifiers::NONE,
                },
            ]);
        }
        if let Some(value) = typed {
            frame(vec![Event::Text(value.into())]);
            frame(vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
            frame(vec![]);
        }
        assert!(level.message.is_none(), "{:?}", level.message);
        level.next.take().map(|v| v.doc)
    }

    #[test]
    fn multiple_edits_only_the_chosen_field_and_eligible_nodes() {
        let root = sandbox("multiple-details");
        files::create(&root, "main").unwrap();
        let mut level = Level::open(&root, "main").unwrap();
        std::fs::remove_dir_all(root).unwrap();
        let doc = Document::parse(
            r##"{"schema":1,"nodes":[
            {"id":"base","mesh":"box","body":{"grip":0.45},"transform":{"position":[1,3,4]}},
            {"id":"trim","parent":"base","mesh":"box","transform":{"position":[5,6,7]},
             "material":{"color":"#112233","roughness":0.73,"metallic":0.92},
             "light":{"intensity":18,"shadow":true,"kind":"spot"}},
            {"id":"lamp","transform":{"position":[2,3,4]},"light":{"intensity":19}},
            {"id":"other","mesh":"box","light":{}}
        ]}"##,
        )
        .unwrap();
        level.current.doc = doc.clone();
        level
            .current
            .set_selection(vec!["base".into(), "trim".into(), "lamp".into()]);
        for l in [Lang::Tr, Lang::En] {
            let fixed = l.t("Sabit", "Fixed");
            assert!(edit(&mut level, l, false, fixed, None).is_none());
            assert!(edit(&mut level, l, true, l.t("Dinamik", "Dynamic"), None).is_none());
            let mut expected = doc.clone();
            expected.nodes[1].body = Some(Body::default());
            assert_eq!(edit(&mut level, l, true, fixed, None), Some(expected));
            let mut expected = doc.clone();
            expected.nodes[0].transform.position[0] = 2.;
            assert_eq!(edit(&mut level, l, true, "—", Some("2")), Some(expected));
            let mut expected = doc.clone();
            expected.nodes[0].material = Some(Material {
                roughness: 0.73,
                ..material(&doc.nodes[0])
            });
            assert_eq!(
                edit(
                    &mut level,
                    l,
                    true,
                    l.t("Pürüzlülük", "Roughness"),
                    Some("0,73")
                ),
                Some(expected)
            );
            let mut expected = doc.clone();
            for n in &mut expected.nodes[1..=2] {
                n.light.as_mut().unwrap().intensity = 22.;
            }
            assert_eq!(
                edit(&mut level, l, true, l.t("Şiddet", "Intensity"), Some("22")),
                Some(expected)
            );
            assert_eq!(level.current.doc, doc);
        }
    }

    #[test]
    fn linked_scale_and_proxy_dimensions_survive_group_edits() {
        let mut doc = Document::parse(r#"{"schema":1,"nodes":[
            {"id":"parent","transform":{"scale":[2,1,0.5]}},
            {"id":"ball","mesh":"sphere","body":{},"parent":"parent","transform":{"scale":[0.5,1,2]}},
            {"id":"crate","mesh":{"model":"assets/crate.glb"},"body":{"boxSize":[2,3,4],"grip":0.6}}
        ]}"#).unwrap();
        Row::Scale.set(&mut doc.nodes[1], 2, 4.);
        set_body(&mut doc.nodes[2], Some(false));
        assert_eq!(doc.resolve().unwrap()[1].scale.to_array(), [2.; 3]);
        assert_eq!(doc.nodes[2].body.unwrap().box_size, Some([2., 3., 4.]));
        assert_eq!(doc.nodes[2].body.unwrap().grip, 0.6);
        assert_eq!(material(&doc.nodes[2]).metallic, 1.);
        assert_eq!(material(&doc.nodes[2]).roughness, 1.);
    }
}
