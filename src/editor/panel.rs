//! The host owns the simulation. The workspace only sends explicit commands.
use super::{
    content::{self, Content, SCENES},
    dock::{Drag, Layout, STATUS, TOP, Tab},
    icons::{self, Icon},
    inspect::Inspector,
    theme::*,
};
mod scenes;
use crate::native::Presentation;
use egui::{
    Align2, Color32 as Color, Context, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    Vec2, pos2, vec2,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Projects,
    OpenDocument,
    Code(usize),
    Inputs,
    Workspace,
    Select(usize),
    Reset,
    Toggle(OptionKey),
    Hide,
    Pause,
    Restart,
    Save,
    Undo,
    Redo,
    Ground,
    Revert,
    AddBox,
    AddSphere,
    AddPointLight,
    AddSpotLight,
    Duplicate,
    Delete,
    Play,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKey {
    Wind,
    Fog,
    Clouds,
    Focus,
    Transmission,
    Reflections,
    Gi,
    FrameGen,
    Lod,
    Occlusion,
    Impostors,
}
impl OptionKey {
    pub(super) const ALL: [Self; 11] = [
        Self::Wind,
        Self::Fog,
        Self::Clouds,
        Self::Focus,
        Self::Transmission,
        Self::Reflections,
        Self::Gi,
        Self::FrameGen,
        Self::Lod,
        Self::Occlusion,
        Self::Impostors,
    ];
    pub(super) fn label(self, l: Lang) -> (&'static str, &'static str) {
        use OptionKey::*;
        match self {
            Wind => (
                l.t("Rüzgâr", "Wind"),
                l.t("Bitki hareketi", "Vegetation movement"),
            ),
            Fog => (
                l.t("Hacimsel sis", "Volumetric fog"),
                l.t("Havadaki ışık saçılması", "Scattered light in the air"),
            ),
            Clouds => (
                l.t("Dinamik gökyüzü", "Dynamic sky"),
                l.t("Bulutlar ve gökyüzü", "Clouds and sky"),
            ),
            Focus => (
                l.t("Alan derinliği", "Depth of field"),
                l.t("Odak dışı bulanıklık", "Out-of-focus blur"),
            ),
            Transmission => (
                l.t("Işık geçirgenliği", "Transmission"),
                l.t("Cam ve saydam yüzeyler", "Glass and transparent surfaces"),
            ),
            Reflections => (
                l.t("Yerel yansımalar", "Local reflections"),
                l.t("Yerel yansıma küpleri", "Local reflection probes"),
            ),
            Gi => (
                l.t("Dolaylı ışık · DDGI", "Indirect light · DDGI"),
                l.t("Yüzeylerden seken ışık", "Light bouncing off surfaces"),
            ),
            FrameGen => (
                l.t("Kare üretimi · MetalFX", "Frame gen · MetalFX"),
                l.t("Ek sunum kareleri", "Extra presentation frames"),
            ),
            Lod => (
                l.t("Ayrıntı seviyeleri", "Level of detail"),
                l.t(
                    "Bitki ve sabit model ayrıntısı",
                    "Plant and static mesh detail",
                ),
            ),
            Occlusion => (
                l.t("Örtülme elemesi", "Occlusion culling"),
                l.t("Örtülü nesneleri atla", "Skip occluded geometry"),
            ),
            Impostors => (
                l.t("Uzak ağaçlar", "Tree impostors"),
                l.t("Uzak ağaç temsilleri", "Distant tree representations"),
            ),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Default)]
pub(super) struct State {
    pub scene: usize,
    pub paused: bool,
    pub flags: [bool; OptionKey::ALL.len()],
    pub frame_gen_supported: bool,
    pub size: [u32; 2],
    pub revision: (bool, u64, u32),
}

// Keep recent frame times even when the GPU reuses the previous draw list.
// A short rolling average avoids strobing numbers at high refresh rates.
#[derive(Default)]
pub struct Rates {
    pub(super) standby: bool,
    pub(super) end: Option<std::time::Instant>,
    frames: std::collections::VecDeque<(f32, Presentation)>,
    seconds: f32,
    pub revision: u64,
    // Wall clock only, no GPU readback. Keep spikes longer than the FPS label.
    history: std::collections::VecDeque<Sample>,
    pinned: Option<std::collections::VecDeque<Sample>>,
}

#[derive(Clone, Copy)]
struct Sample {
    ms: [f32; 3],
    generated: bool,
}
impl Rates {
    // Use one completed submission for the frame interval, drawable wait and
    // CPU work. Comparing acquire-to-acquire with current CPU work attributes
    // a spike to two different frames, especially after a long drawable wait.
    pub(super) fn submit(
        &mut self,
        wait: std::time::Instant,
        acquired: std::time::Instant,
        end: std::time::Instant,
        kind: Presentation,
    ) {
        let Some(previous) = self.end.replace(end) else {
            return;
        };
        let interval = (end - previous).as_secs_f32();
        self.tick(interval, kind);
        self.record(
            interval,
            (acquired - wait).as_secs_f32(),
            (end - acquired).as_secs_f32(),
        );
    }
    pub(super) fn record(&mut self, interval: f32, wait: f32, work: f32) {
        if !interval.is_finite() || interval <= 0. {
            return;
        }
        if self.history.len() == 240 {
            self.history.pop_front();
        }
        self.history.push_back(Sample {
            ms: [interval * 1000., wait * 1000., work * 1000.],
            generated: self
                .frames
                .back()
                .is_some_and(|f| f.1 == Presentation::Interpolated),
        });
    }
    pub(super) fn hold(&mut self, hold: bool) {
        self.pinned = hold.then(|| self.history.clone());
    }
    fn view(&self) -> &std::collections::VecDeque<Sample> {
        self.pinned.as_ref().unwrap_or(&self.history)
    }
    fn stats(&self) -> Option<[f32; 4]> {
        let n = self.view().len();
        if n < 3 {
            return None;
        }
        let mut samples = [0f32; 240];
        let (mut acquiring, mut recording) = (0., 0.);
        for (i, frame) in self.view().iter().enumerate() {
            let [time, wait, work] = frame.ms;
            samples[i] = time;
            acquiring += wait;
            recording += work;
        }
        samples[..n].sort_unstable_by(f32::total_cmp);
        Some([
            samples[(n * 95).div_ceil(100) - 1],
            samples[n - 1],
            acquiring / n as f32,
            recording / n as f32,
        ])
    }
    pub fn tick(&mut self, seconds: f32, submission: Presentation) {
        if seconds <= 0. || !seconds.is_finite() {
            return;
        }
        if self.frames.len() == 32 {
            self.frames.pop_front();
        }
        self.frames.push_back((seconds, submission));
        self.seconds += seconds;
        if self.seconds >= 0.125 {
            self.revision += 1;
            self.seconds = 0.;
        }
    }
    fn average(&self) -> Option<f32> {
        let total: f32 = self.frames.iter().map(|(t, _)| *t).sum();
        (self.frames.len() >= 3 && total > 0.).then(|| self.frames.len() as f32 / total)
    }
    fn rate(&self, count: impl Fn(Presentation) -> bool) -> Option<f32> {
        let per_frame = self.average()? / self.frames.len() as f32;
        Some(self.frames.iter().filter(|(_, s)| count(*s)).count() as f32 * per_frame)
    }
}

#[test]
fn rates_separate_submissions_interpolation_and_3d_work() {
    use Presentation::*;
    let mut rates = Rates::default();
    for kind in [Direct, Direct, Interpolated, Held, Interpolated] {
        rates.tick(0.01, kind);
    }
    for (rate, expected) in [
        (rates.average(), 100.),
        (rates.rate(|s| s != Held), 80.),
        (rates.rate(|s| s == Interpolated), 40.),
    ] {
        assert!((rate.unwrap() - expected).abs() < 0.001);
    }
}

#[test]
fn frame_stats_match_the_submit_that_encountered_the_delay() {
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut r = Rates::default();
    r.submit(at(0), at(1), at(3), Presentation::Direct);
    r.submit(at(5), at(106), at(109), Presentation::Direct);
    r.submit(at(110), at(111), at(120), Presentation::Direct);
    assert_eq!(r.history.len(), 2);
    assert_eq!(r.history[0].ms, [106., 101., 3.]);
    assert_eq!(r.history[1].ms, [11., 1., 9.]);
    r.end = None;
    r.submit(at(4000), at(4002), at(4006), Presentation::Direct);
    assert_eq!(r.history.len(), 2);
}

#[test]
fn spikes_survive_a_short_fps_window_but_expire_and_remain_separate_from_cpu() {
    let mut r = Rates::default();
    r.record(0.1, 0.03, 0.02);
    for _ in 0..239 {
        r.record(0.008, 0.002, 0.004);
    }
    let [p95, worst, wait, work] = r.stats().unwrap();
    assert_eq!((p95, worst), (8., 100.));
    assert!(wait > 2. && work > 4.);
    r.pinned = Some(r.history.clone());
    r.record(0.008, 0.002, 0.004);
    assert_eq!(r.stats().unwrap()[1], 100.);
    r.pinned = None;
    assert_eq!(r.stats().unwrap(), [8., 8., 2., 4.]);
}

fn hit(ui: &mut Ui, rect: Rect, key: impl std::hash::Hash, label: &str) -> Response {
    let response = ui
        .interact(rect, ui.id().with(key), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.),
            6,
            Stroke::new(1.5, BLUE),
            StrokeKind::Outside,
        );
        if response.gained_focus() {
            response.scroll_to_me(None);
        }
    }
    response
}

#[derive(Copy, Clone, PartialEq)]
enum Menu {
    Scenes,
    Window,
    Help,
}
#[derive(Clone)]
enum Entry {
    Scene(usize),
    Change(Action),
    Added(String),
    Error(String),
    Ready,
}

pub(super) struct Panel {
    pub level: Option<Box<super::level::Level>>,
    pub tools: super::tools::Tools,
    pub layout: Layout,
    pub rates: Rates,
    pub inspector: Inspector,
    pub share: super::sharing::Share,
    pub space: super::workspace::Workspace,
    pub drag: Drag,
    content: Content,
    menu: Option<(Menu, Pos2)>,
    project_scenes: scenes::Picker,
    log: std::collections::VecDeque<(std::time::Duration, Entry)>,
    start: std::time::Instant,
    pub last: Option<State>,
}
impl Panel {
    pub fn new(ctx: &Context) -> Result<Self, String> {
        setup(ctx);
        Ok(Self {
            level: None,
            tools: Default::default(),
            layout: Layout::default(),
            rates: Rates::default(),
            inspector: Inspector::default(),
            share: Default::default(),
            space: Default::default(),
            content: Content::new(ctx)?,
            drag: Drag::default(),
            menu: None,
            project_scenes: scenes::Picker::default(),
            log: [(std::time::Duration::ZERO, Entry::Ready)].into(),
            start: std::time::Instant::now(),
            last: None,
        })
    }
    pub fn modal(&self) -> bool {
        self.level
            .as_ref()
            .is_some_and(|l| l.reviewing || l.distributing() || l.prefab_reviewing())
            || self.space.open
            || self.share.open
            || self.menu.is_some()
            || self.tools.confirm.is_some()
    }
    pub fn dismiss(&mut self) {
        self.inspector.cancel_rename();
        self.share.open = false;
        self.space.open = false;
        self.menu = None;
        self.drag.cancel();
        self.content.cancel_drag();
    }
    pub fn dragging_content(&self) -> bool {
        self.content.dragging()
    }
    pub fn error(&mut self, message: String) {
        self.push(Entry::Error(message));
        self.layout.open(Tab::Log);
    }
    fn push(&mut self, e: Entry) {
        if self.log.len() >= 200 {
            self.log.pop_front();
        }
        self.log.push_back((self.start.elapsed(), e))
    }
    pub fn record(&mut self, a: Action) {
        self.push(Entry::Change(a))
    }
    pub fn record_added(&mut self, name: String) {
        self.push(Entry::Added(name))
    }
    fn notify(&mut self, s: State) {
        if self
            .last
            .is_none_or(|p| p.scene != s.scene || p.revision.1 != s.revision.1)
        {
            self.push(Entry::Scene(s.scene));
        }
        if let Some(prev) = self.last {
            for key in OptionKey::ALL {
                if prev.flags[key as usize] != s.flags[key as usize] {
                    self.record(Action::Toggle(key));
                }
            }
        }
        self.last = Some(s);
    }
    pub fn tab(&mut self, t: Tab) {
        self.menu = None;
        self.layout.open(t);
    }
    pub fn help(&mut self) {
        self.menu = Some((Menu::Help, pos2(110., 34.)));
    }
    pub fn open_scenes(&mut self) {
        if let Some(level) = &self.level {
            self.project_scenes = scenes::Picker::read(level);
            self.menu = Some((Menu::Scenes, pos2(12., 72.)));
        } else {
            self.tab(Tab::Content);
            self.content.focus_scenes();
        }
    }
    #[cfg(test)]
    pub(super) fn selected_asset(&self) -> Option<&str> {
        self.content.selected_path()
    }
    pub(super) fn reveal_asset(&mut self) -> bool {
        if let Some(doc) = self.level.as_mut() {
            if let Some(i) = doc.selection() {
                let node = &doc.current.doc.nodes[i];
                let path = match &node.mesh {
                    Some(luma_engine::document::Mesh::Model(path)) => Some(path),
                    _ => node.vehicle.as_ref().and_then(|v| v.chassis.as_ref()),
                };
                if let Some(model) = path {
                    doc.filter = model.clone();
                    doc.show_models();
                    self.tab(Tab::Content);
                    return true;
                }
                if self.tools.editing
                    && let Some(link) = &node.prefab
                {
                    doc.reveal_prefab(link.source.clone());
                    self.tab(Tab::Content);
                    return true;
                }
            }
        } else if self
            .inspector
            .selected_path()
            .is_some_and(|path| self.content.reveal_path(path))
        {
            self.tab(Tab::Content);
            return true;
        }
        self.space.tell(self.layout.lang.t(
            "Seçimin dosyası içerikte yok",
            "No file for this selection in Content",
        ));
        false
    }
    pub fn search(&mut self) {
        self.tab(Tab::Content);
        if let Some(doc) = self.level.as_mut() {
            doc.find_model = true;
        } else {
            self.content.focus_search();
        }
    }
    pub fn show_fg_badge_only(&self, ctx: &Context) {
        let view = ctx.screen_rect();
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| fg_badge(ui.painter(), view));
    }
    pub fn show(
        &mut self,
        ctx: &Context,
        s: State,
        engine_dir: &std::path::Path,
    ) -> Option<Action> {
        if self.level.is_some() {
            self.last = Some(s);
        } else {
            self.notify(s);
        }
        let distributing = self.level.as_ref().is_some_and(|l| l.distributing());
        if !distributing {
            self.shortcuts(ctx, s);
        }
        let g = self.layout.geometry(ctx.screen_rect());
        let mut action = None;
        let lang = self.layout.lang;
        let previous_menu = self.menu;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                if distributing {
                    ui.disable();
                }
                self.top(ui, s, &mut action);
                self.status(ui, s);
                if s.flags[OptionKey::FrameGen as usize] {
                    fg_badge(ui.painter(), g.view);
                }
                let blocked = self.modal()
                    || self.drag.active()
                    || self.content.dragging()
                    || self.tools.gizmo.active();
                if self.tools.editing
                    && let Some(level) = &self.level
                    && level.colliders
                {
                    level.draw_colliders(ui, g.view, &self.tools, lang);
                }
                self.space.viewport(
                    ui,
                    g.view,
                    lang,
                    self.tools.editing,
                    blocked,
                    self.tools.projection(),
                    self.level.as_mut().map(|level| &mut level.colliders),
                );
                self.tools.marquee = false;
                if let Some(level) = self.level.as_deref_mut() {
                    let isolated = level.isolated();
                    if self.tools.editing
                        && !blocked
                        && !distributing
                        && (self.space.prefs.toolbar || level.area.armed || isolated)
                    {
                        let count = level.selection_count();
                        level.area.show(
                            ui,
                            g.view,
                            lang,
                            &mut self.space.zones,
                            count,
                            isolated,
                            self.share.active(),
                        );
                        self.tools.marquee = level.area.armed || level.area.request.is_some();
                    } else if level.area.dragging() {
                        level.area.cancel();
                    }
                }
                if self.tools.editing
                    && !blocked
                    && !self.tools.marquee
                    && !egui::Popup::is_any_open(ui.ctx())
                {
                    self.space.pan(ui, g.view);
                }
                let covered =
                    ui.input(|i| i.pointer.press_origin().is_some_and(|p| self.space.hit(p)));
                if !covered && !self.modal() && !self.drag.active() && !self.content.dragging() {
                    if let Some(level) = &self.level {
                        level.wheel_overlay(ui, g.view, &self.tools, lang);
                    }
                    self.tools.overlay(ui, g.view, self.inspector.lights());
                }
                let tools = &mut self.tools;
                let rates = &mut self.rates;
                let log = &mut self.log;
                let inspector = &mut self.inspector;
                let content = &mut self.content;
                let level = &mut self.level;
                let mut reveal = false;
                let mut rename = None;
                self.layout
                    .panels(ui, g, &mut self.drag, |tab, ui| match tab {
                        Tab::Tree | Tab::Details | Tab::Content if level.is_some() => {
                            let scene = level.as_mut().unwrap();
                            scene.panel(tab, ui, lang, tools.editing, &mut action, content);
                        }
                        Tab::Tree => {
                            if inspector.tree(ui, lang, &tools.doc) && tools.editing {
                                self.space.frame = true;
                            }
                        }
                        Tab::Details => {
                            if let Some(edit) = inspector.details(
                                ui,
                                lang,
                                tools.selected,
                                tools.selected_light,
                                &tools.doc,
                            ) {
                                match edit {
                                    super::inspect::DetailsEdit::Rename(id, name) => {
                                        rename = Some((id, name))
                                    }
                                    super::inspect::DetailsEdit::Reveal => reveal = true,
                                    super::inspect::DetailsEdit::Object(change) => {
                                        if let Some((key, _)) = tools.selected {
                                            tools.delta = Some((key, change));
                                        }
                                    }
                                    super::inspect::DetailsEdit::Surface(change) => {
                                        if let Some((key, _)) = tools.selected {
                                            tools.surface_delta = Some((key, change));
                                        }
                                    }
                                    super::inspect::DetailsEdit::Light(change) => {
                                        if let Some((id, _)) = tools.selected_light {
                                            tools.light_delta = Some((id, change));
                                        }
                                    }
                                }
                            }
                        }
                        Tab::World => world(ui, lang, s, &mut action),
                        Tab::Content => {
                            if let Some(slot) = content.show(ui, lang, s.scene) {
                                action = Some(Action::Select(slot))
                            }
                        }
                        Tab::Log => journal(ui, lang, log),
                        Tab::Stats => metrics(ui, lang, s, rates, inspector.count()),
                    });
                if let Some(spawn) = content.finish_drag(ctx, g.view, tools.editing, lang) {
                    tools.spawn = Some(spawn);
                }
                if let Some((key, name)) = rename {
                    if let Err(message) = tools.doc.rename(key, &name, lang) {
                        self.error(message);
                    }
                    ctx.request_repaint();
                }
                if reveal {
                    self.reveal_asset();
                }
            });
        if let Some(s) = self.level.as_mut() {
            if s.prefab_reviewing() {
                s.prefab_dialog(ctx, lang);
                return None;
            }
            if s.distributing() {
                s.distribution_dialog(ctx, lang, g.view);
                return None;
            }
            if s.reviewing || self.tools.confirm.is_some() {
                s.review(ctx, lang, &mut self.tools);
                return None;
            }
            s.notice(ctx, lang);
        }
        if self.tools.confirm.is_some() {
            self.tools.confirm_dialog(ctx, lang);
            return None;
        }
        if self.space.open {
            return self.settings_dialog(ctx, s);
        }
        if self.share.open {
            self.share.dialog(
                ctx,
                lang,
                if self.level.is_some() {
                    usize::MAX
                } else {
                    s.scene
                },
                engine_dir,
            );
            return None;
        }
        if let Some((menu, at)) = self.menu {
            let already_open = self.menu == previous_menu;
            let response = egui::Area::new(egui::Id::new("editor_menu"))
                .order(egui::Order::Foreground)
                .fixed_pos(at)
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style())
                        .inner_margin(7)
                        .show(ui, |ui| self.popup_items(ui, menu, &mut action))
                        .inner
                });
            // The release which opened or switched a menu is outside the popup.
            if response.inner
                || (already_open && response.response.clicked_elsewhere())
                || ctx.input(|i| i.key_pressed(egui::Key::Escape))
            {
                self.menu = None;
            }
        }
        action
    }
    fn top(&mut self, ui: &mut Ui, s: State, out: &mut Option<Action>) {
        let w = ui.max_rect().width();
        let l = self.layout.lang;
        let p = ui.painter().clone();
        p.rect_filled(rect(0., 0., w, 34.), 0, BG);
        p.rect_filled(rect(0., 34., w, TOP - 34.), 0, PANEL);
        p.rect_filled(rect(0., TOP - 1., w, 1.), 0, LINE);
        icons::logo(&p, pos2(23., 17.));
        p.text(pos2(46., 17.), Align2::LEFT_CENTER, "Luma", bold(16.), TEXT);
        self.tools.icons_only = !self.space.prefs.labels;
        let previous = self.tools.tool;
        self.tools.toolbar(ui, l, w, out, self.level.as_deref());
        if previous != self.tools.tool
            && let Some(level) = self.level.as_mut()
        {
            level.area.cancel();
        }
        let code = rect(w - 211., 4., 73., 26.);
        let label = l.t("</>  Kod", "</>  Code");
        let response = hit(ui, code, "source-tab", label);
        p.rect_filled(code, 4, if response.hovered() { HOVER } else { FIELD });
        p.text(code.center(), Align2::CENTER_CENTER, label, bold(12.), BLUE);
        if response
            .on_hover_text(l.t("Oyun kaynaklarını aç", "Open game source"))
            .clicked()
        {
            *out = Some(Action::Code(s.scene));
        }
        let gear = rect(w - 132., 4., 28., 26.);
        let resp = hit(
            ui,
            gear,
            "preferences",
            l.t("Editör ayarları", "Editor settings"),
        );
        if resp.hovered() {
            p.rect_filled(gear, 4, HOVER);
        }
        for (dx, dy) in [(-3., -5.), (3., 0.), (-2., 5.)] {
            let c = gear.center() + vec2(0., dy);
            let color = if resp.hovered() || self.space.open {
                BLUE
            } else {
                MUTED
            };
            p.line_segment([c - vec2(8., 0.), c + vec2(8., 0.)], (1.4, color));
            p.circle(c + vec2(dx, 0.), 2.3, BG, Stroke::new(1.3, color));
        }
        if resp
            .on_hover_text(l.t("Editör ayarları · ⌘,", "Editor settings · ⌘,"))
            .clicked()
        {
            self.space.show(self.space.page);
        }
        for (i, lang) in [Lang::Tr, Lang::En].into_iter().enumerate() {
            let b = rect(w - 89. + i as f32 * 38., 6., 38., 22.);
            let label = lang.t("TR", "EN");
            let r = hit(ui, b, label, label);
            p.rect_filled(
                b,
                4,
                if l == lang {
                    Color::from_rgb(42, 72, 106)
                } else if r.hovered() {
                    HOVER
                } else {
                    FIELD
                },
            );
            p.text(
                b.center(),
                Align2::CENTER_CENTER,
                label,
                bold(11.),
                if l == lang { BLUE } else { MUTED },
            );
            if r.clicked() {
                self.layout.lang = lang;
                self.menu = None;
            }
        }

        let y = 56.;
        let count = SCENES.len();
        let caption = self
            .level
            .as_ref()
            .map(|s| format!("{}   /   {}", s.source.key, s.source.title));
        let name = caption
            .as_deref()
            .unwrap_or_else(|| content::name(s.scene, l));
        let width = if w > 880. { 194. } else { 168. };
        let b = rect(12., 41., width, 30.);
        let r = hit(ui, b, "scene-list", name);
        p.rect_filled(b, 5, if r.hovered() { HOVER } else { FIELD });
        icons::tab(&p, b.left_center() + vec2(16., 0.), Tab::Content, BLUE);
        super::inspect::caption(
            ui,
            Rect::from_min_max(b.min + vec2(30., 0.), b.max - vec2(24., 0.)),
            name,
            bold(12.5),
            TEXT,
        );
        icons::draw(&p, b.right_center() - vec2(14., 0.), Icon::Down, MUTED);
        if r.on_hover_text(format!(
            "{} · {name}",
            l.t("Sahnelerde ara", "Search scenes")
        ))
        .clicked()
        {
            self.open_scenes();
        }
        for (index, icon, tip, slot) in [
            (
                0,
                Icon::Back,
                l.t("Önceki sahne", "Previous scene"),
                (s.scene + count - 1) % count,
            ),
            (
                1,
                Icon::Next,
                l.t("Sonraki sahne", "Next scene"),
                (s.scene + 1) % count,
            ),
        ] {
            if icon_button(
                ui,
                pos2(width + 30. + 28. * index as f32, y),
                icon,
                tip,
                false,
            ) {
                if let Some(level) = self.level.as_mut() {
                    level.cycle(index == 1);
                } else {
                    *out = Some(Action::Select(slot));
                }
            }
        }
        if w > 820. {
            let x = width + 101.;
            p.line_segment(
                [pos2(x - 22., 46.), pos2(x - 22., 66.)],
                Stroke::new(1., LINE),
            );
            if icon_button(
                ui,
                pos2(x, y),
                Icon::Camera,
                if self.level.is_some() && !self.tools.editing {
                    l.t("Kamerayı sıfırla", "Reset camera")
                } else {
                    l.t("Kamerayı sıfırla · K", "Reset camera · K")
                },
                false,
            ) {
                *out = Some(Action::Reset);
            }
            if w > 1020. {
                for (i, (icon, key)) in [
                    (Icon::Wind, OptionKey::Wind),
                    (Icon::Fog, OptionKey::Fog),
                    (Icon::Cloud, OptionKey::Clouds),
                ]
                .into_iter()
                .enumerate()
                {
                    if icon_button(
                        ui,
                        pos2(x + 32. + 31. * i as f32, y),
                        icon,
                        key.label(l).0,
                        s.flags[key as usize],
                    ) {
                        *out = Some(Action::Toggle(key));
                    }
                }
            }
        }
        let center = w / 2.;
        let editing = self.tools.editing;
        let play = rect(center - 69., 41., 101., 30.);
        let label = if editing {
            l.t("Oynat", "Play")
        } else {
            l.t("Durdur", "Stop")
        };
        let r = hit(ui, play, "play", label);
        let color = if editing {
            GREEN
        } else {
            Color::from_rgb(255, 142, 135)
        };
        p.rect_filled(
            play,
            5,
            if r.hovered() {
                HOVER
            } else if editing {
                Color::from_rgb(31, 67, 55)
            } else {
                Color::from_rgb(74, 43, 47)
            },
        );
        let c = play.left_center() + vec2(18., 0.);
        if editing {
            p.add(egui::Shape::convex_polygon(
                vec![c + vec2(-4., -6.), c + vec2(6., 0.), c + vec2(-4., 6.)],
                color,
                Stroke::NONE,
            ));
        } else {
            p.rect_filled(Rect::from_center_size(c, vec2(10., 10.)), 2, color);
        }
        p.text(
            play.center() + vec2(9., 0.),
            Align2::CENTER_CENTER,
            label,
            bold(12.5),
            color,
        );
        if r.on_hover_text(format!("{label} · ⌘↩")).clicked() {
            *out = Some(Action::Play);
        }
        if editing
            && w > 840.
            && let Some(level) = self.level.as_mut()
            && level.has_vehicle()
        {
            let b = rect(center + 76., 41., 91., 30.);
            let tip = l.t(
                "Seçili aracı stüdyoda incele",
                "Inspect the vehicle in a studio",
            );
            let r = hit(ui, b, "vehicle-studio", tip);
            p.rect_filled(
                b,
                5,
                if r.hovered() {
                    HOVER
                } else {
                    Color::from_rgb(32, 54, 76)
                },
            );
            p.text(
                b.center(),
                Align2::CENTER_CENTER,
                l.t("Stüdyo", "Studio"),
                bold(12.5),
                BLUE,
            );
            if r.on_hover_text(tip).clicked() {
                level.studio_requested = true;
            }
        }
        if !editing {
            let b = rect(center + 36., 41., 32., 30.);
            let tip = if s.paused {
                l.t("Devam et", "Resume")
            } else {
                l.t("Duraklat", "Pause")
            };
            let r = hit(ui, b, "pause", tip);
            p.rect_filled(b, 5, if r.hovered() { HOVER } else { FIELD });
            let c = b.center();
            if s.paused {
                p.add(egui::Shape::convex_polygon(
                    vec![c + vec2(-4., -6.), c + vec2(6., 0.), c + vec2(-4., 6.)],
                    GREEN,
                    Stroke::NONE,
                ));
            } else {
                for dx in [-3., 3.] {
                    p.rect_filled(
                        Rect::from_center_size(c + vec2(dx, 0.), vec2(3., 12.)),
                        1,
                        TEXT,
                    );
                }
            }
            if r.on_hover_text(tip).clicked() {
                *out = Some(Action::Pause);
            }
        }
        if editing || w > 820. {
            let b = rect(center + if editing { 36. } else { 72. }, 41., 32., 30.);
            let r = hit(ui, b, "restart", l.t("Yeniden başlat", "Restart"));
            p.rect_filled(b, 5, if r.hovered() { HOVER } else { FIELD });
            let c = b.center();
            p.add(egui::Shape::line(
                (0..23)
                    .map(|i| c + Vec2::angled(-2.34 + i as f32 * 0.246) * 6.5)
                    .collect(),
                Stroke::new(1.6, TEXT),
            ));
            p.add(egui::Shape::line(
                vec![c + vec2(-6., -9.), c + vec2(-6., -3.), c + vec2(0., -3.)],
                Stroke::new(1.4, TEXT),
            ));
            if r.on_hover_text(l.t("Sahneyi yeniden başlat", "Restart scene"))
                .clicked()
            {
                *out = Some(Action::Restart);
            }
        }
        if w > 760. {
            let b = rect(w - 238., 42., 111., 28.);
            let tip = l.t("Dünya ayarları", "World settings");
            let r = hit(ui, b, "world", tip);
            if r.hovered() {
                p.rect_filled(b, 4, HOVER);
            }
            icons::tab(&p, b.left_center() + vec2(14., 0.), Tab::World, BLUE);
            p.text(
                b.left_center() + vec2(29., 0.),
                Align2::LEFT_CENTER,
                l.t("Dünya", "World"),
                bold(12.),
                TEXT,
            );
            if r.on_hover_text(tip).clicked() {
                self.tab(Tab::World);
            }
        }
        let b = rect(w - 134., 42., 83., 28.);
        let label = l.t("Paneller", "Panels");
        let r = hit(ui, b, "panels", label);
        p.rect_filled(b, 4, if r.hovered() { HOVER } else { FIELD });
        p.text(
            b.left_center() + vec2(10., 0.),
            Align2::LEFT_CENTER,
            label,
            bold(12.),
            TEXT,
        );
        icons::draw(&p, b.right_center() - vec2(13., 0.), Icon::Down, MUTED);
        if r.clicked() {
            self.menu = Some((Menu::Window, pos2(w - 255., 72.)));
        }
        if icon_button(
            ui,
            pos2(w - 25., y),
            Icon::Hide,
            l.t("Odak görünümü · U", "Focus view · U"),
            false,
        ) {
            *out = Some(Action::Hide);
        }
    }

    fn status(&mut self, ui: &mut Ui, s: State) {
        let w = ui.max_rect().width();
        let y = ui.max_rect().bottom() - STATUS * 0.5;
        let l = self.layout.lang;
        let p = ui.painter().clone();
        p.rect_filled(rect(0., y - STATUS / 2., w, STATUS), 0, BG);
        let mut x = 10.;
        for (t, width) in [(Tab::Content, 94.), (Tab::Log, 130.)] {
            let b = rect(x, y - 10., width, 20.);
            let label = t.name(l);
            let r = hit(ui, b, ("foot", t), label);
            let c = if r.hovered() || self.layout.current(t) {
                BLUE
            } else {
                MUTED
            };
            icons::tab(&p, pos2(x + 12., y), t, c);
            p.text(pos2(x + 26., y), Align2::LEFT_CENTER, label, bold(11.5), c);
            if r.clicked() {
                self.tab(t);
            }
            x += width;
        }
        if w > 850. {
            p.circle_filled(
                pos2(x + 12., y),
                3.,
                if self.tools.editing {
                    BLUE
                } else if s.paused {
                    WARM
                } else {
                    GREEN
                },
            );
            p.text(
                pos2(x + 23., y),
                Align2::LEFT_CENTER,
                if self.tools.editing {
                    l.t("Sahne düzenleme", "Scene editing")
                } else if s.paused {
                    l.t("Duraklatıldı", "Paused")
                } else {
                    l.t("Canlı önizleme", "Live preview")
                },
                FontId::proportional(11.5),
                MUTED,
            );
        }
        self.share
            .status(ui, if w > 850. { x + 156. } else { x }, y, l);
        let rate = if self.rates.standby {
            l.t("Beklemede", "Standby").to_owned()
        } else {
            self.rates
                .average()
                .map_or_else(|| "— FPS".into(), |fps| format!("{fps:.1} FPS"))
        };
        let backend = if s.flags[OptionKey::FrameGen as usize] {
            "Metal + FG"
        } else {
            "Metal"
        };
        let status = format!(
            "{backend}    /    Quality      ·      {} × {}     ",
            s.size[0], s.size[1]
        );
        p.text(
            pos2(w - 110., y),
            Align2::RIGHT_CENTER,
            if w > 684. { status } else { String::new() },
            FontId::proportional(11.5),
            MUTED,
        );
        let r = hit(ui, rect(w - 110., y - 11., 102., 22.), "stats", "FPS");
        icons::tab(&p, pos2(w - 98., y), Tab::Stats, GREEN);
        p.text(
            pos2(w - 14., y),
            Align2::RIGHT_CENTER,
            rate,
            FontId::monospace(11.5),
            GREEN,
        );
        if r.on_hover_text(Tab::Stats.name(l)).clicked() {
            self.tab(Tab::Stats);
        }
    }
    fn popup_items(&mut self, ui: &mut Ui, kind: Menu, out: &mut Option<Action>) -> bool {
        let l = self.layout.lang;
        let mut close = false;
        ui.set_width(if kind == Menu::Scenes { 312. } else { 226. });
        let mut item = |text: &str, shortcut: &str, enabled: bool| {
            let r = ui.add_enabled(
                enabled,
                egui::Button::new(text)
                    .min_size(vec2(226., 24.))
                    .frame(false),
            );
            if !shortcut.is_empty() {
                ui.painter().text(
                    r.rect.right_center() - vec2(9., 0.),
                    Align2::RIGHT_CENTER,
                    shortcut,
                    FontId::monospace(11.),
                    MUTED,
                );
            }
            close |= r.clicked();
            r.clicked()
        };
        match kind {
            Menu::Scenes => {
                let Some(level) = self.level.as_mut() else {
                    return true;
                };
                return self.project_scenes.show(ui, l, level, out);
            }
            Menu::Window => {
                for t in Tab::ALL {
                    if item(
                        t.name(l),
                        if self.layout.current(t) { "✓" } else { "" },
                        true,
                    ) {
                        self.tab(t);
                    }
                }
                if item(l.t("Düzeni sıfırla", "Reset layout"), "", true) {
                    self.layout.reset();
                }
            }
            Menu::Help => {
                ui.label(egui::RichText::new("Luma Editor").strong().color(BLUE));
                ui.label(format!("{}    ·    Metal", env!("CARGO_PKG_VERSION")));
                ui.separator();
                for (tr, en) in [
                    (
                        "3B görünümde nesne seç. Taşı, Döndür veya Ölçek ile ekseni sürükle. Sayıya tıklayıp değer gir.",
                        "Pick an object in the view. Drag a Move, Rotate or Scale handle, or click a value to type.",
                    ),
                    (
                        "Modeller klasöründen 3B görünüme sürükle-bırak veya çift tıkla nesne ekle. ⌘D çoğaltır, ⌘⌫ siler.",
                        "Drag items from Models into the viewport or double-click to add. ⌘D duplicates, ⌘⌫ deletes.",
                    ),
                    (
                        "⌘S ile kaydet. ⌘Z geri alır, ⇧⌘Z yineler. Oynat ve Durdur için ⌘↩.",
                        "⌘S saves. ⌘Z undoes, ⇧⌘Z redoes. ⌘↩ starts or stops playback.",
                    ),
                    (
                        "Sekmeyi başka bir panelin veya görünümün kenarına bırak. Sınırdan boyutlandır.",
                        "Drag tabs onto another panel or viewport edge. Drag dividers to resize.",
                    ),
                    (
                        "Kamera için sürükle ve tekerlekle yaklaş. K ile sıfırla. U ile panelleri gizle veya geri getir.",
                        "Drag to orbit and scroll to zoom. K resets the camera. U hides or restores panels.",
                    ),
                    (
                        "İçerikte aramak için ⌘F. Dili TR veya EN ile değiştir. Pencere menüsünden düzeni sıfırla.",
                        "Use ⌘F to search content. TR and EN switch languages. Reset the layout under Window.",
                    ),
                ] {
                    ui.add_space(5.);
                    ui.label(l.t(tr, en));
                }
            }
        }
        close
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

/// Compact semi-transparent Luma + FG watermark in the top-right corner of the 3D view.
fn fg_badge(painter: &egui::Painter, view: Rect) {
    if view.width() < 120. || view.height() < 60. {
        return;
    }
    let p = painter.with_clip_rect(view);
    let badge = Rect::from_min_size(pos2(view.right() - 68., view.top() + 12.), vec2(56., 22.));
    p.rect(
        badge,
        6,
        Color::from_rgba_unmultiplied(16, 19, 25, 118),
        Stroke::new(1., Color::from_rgba_unmultiplied(131, 169, 255, 62)),
        StrokeKind::Inside,
    );
    icons::logo_scaled(&p, pos2(badge.left() + 15., badge.center().y), 0.52, 0.78);
    p.text(
        pos2(badge.left() + 28., badge.center().y),
        Align2::LEFT_CENTER,
        "FG",
        bold(10.5),
        Color::from_rgba_unmultiplied(210, 226, 255, 195),
    );
}

fn icon_button(ui: &mut Ui, at: Pos2, icon: Icon, tip: &str, active: bool) -> bool {
    let r = hit(ui, Rect::from_center_size(at, vec2(27., 28.)), tip, tip);
    if r.hovered() || active {
        ui.painter().rect_filled(
            r.rect,
            4,
            if r.hovered() {
                HOVER
            } else {
                Color::from_rgb(38, 52, 70)
            },
        );
    }
    icons::draw(
        ui.painter(),
        at,
        icon,
        if active {
            BLUE
        } else if r.hovered() {
            TEXT
        } else {
            MUTED
        },
    );
    r.on_hover_text(tip).clicked()
}

fn world(ui: &mut Ui, l: Lang, s: State, action: &mut Option<Action>) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for key in OptionKey::ALL {
                if let Some(title) = match key {
                    OptionKey::Wind => Some(l.t("ATMOSFER", "ATMOSPHERE")),
                    OptionKey::Focus => Some(l.t("GÖRÜNTÜ", "RENDERING")),
                    OptionKey::Lod => Some(l.t("GEOMETRİ", "GEOMETRY")),
                    _ => None,
                } {
                    let (r, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 26.), Sense::hover());
                    ui.painter().rect_filled(r, 2, FIELD);
                    ui.painter().text(
                        r.left_center() + vec2(10., 0.),
                        Align2::LEFT_CENTER,
                        title,
                        bold(10.5),
                        MUTED,
                    );
                }
                let (title, explanation) = key.label(l);
                let supported = key != OptionKey::FrameGen || s.frame_gen_supported;
                let (r, res) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 27.), Sense::click());
                let p = ui.painter();
                if supported && res.hovered() {
                    p.rect_filled(r, 3, HOVER);
                }
                let mut label = r.shrink2(vec2(8., 0.));
                label.max.x -= 42.;
                p.with_clip_rect(label).text(
                    label.left_center(),
                    Align2::LEFT_CENTER,
                    title,
                    FontId::proportional(12.5),
                    if supported { TEXT } else { MUTED },
                );
                let res = res.on_hover_text(explanation);
                let on = supported && s.flags[key as usize];
                let c = r.right_center() - vec2(23., 0.);
                p.rect_filled(
                    Rect::from_center_size(c, vec2(27., 15.)),
                    8,
                    if on {
                        Color::from_rgb(48, 126, 214)
                    } else {
                        LINE
                    },
                );
                p.circle_filled(
                    c + vec2(if on { 6. } else { -6. }, 0.),
                    5.5,
                    if supported { Color::WHITE } else { MUTED },
                );
                if supported {
                    if res
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(title)
                        .clicked()
                    {
                        *action = Some(Action::Toggle(key));
                    }
                } else {
                    res.on_hover_text(l.t(
                        "Bu cihazda desteklenmiyor (macOS 26+ MetalFX)",
                        "Unsupported on this device (macOS 26+ MetalFX)",
                    ));
                }
            }
        });
}
fn journal(
    ui: &mut Ui,
    l: Lang,
    log: &mut std::collections::VecDeque<(std::time::Duration, Entry)>,
) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(l.t("Editör olayları", "Editor events")).color(MUTED));
        if ui.button(l.t("Temizle", "Clear")).clicked() {
            log.clear();
        }
    });
    ui.separator();
    egui::ScrollArea::vertical()
        .stick_to_bottom(true)
        .show(ui, |ui| {
            for (time, e) in log.iter() {
                let label = match e {
                    Entry::Ready => l
                        .t("Metal görünümü hazır", "Metal viewport ready")
                        .to_owned(),
                    Entry::Error(s) => s.to_owned(),
                    Entry::Scene(i) => format!(
                        "{} · {}",
                        l.t("Sahne açıldı", "Opened scene"),
                        content::name(*i, l)
                    ),
                    Entry::Added(name) => format!("{} · {name}", l.t("Eklendi", "Added")),
                    Entry::Change(a) => match a {
                        Action::Save => l.t("Sahne kaydedildi", "Scene saved"),
                        Action::Undo => l.t("Geri alındı", "Undone"),
                        Action::Redo => l.t("Yinelendi", "Redone"),
                        Action::Ground => l.t("Zemine oturtuldu", "Snapped to ground"),
                        Action::Revert => l.t("Dönüşüm sıfırlandı", "Transform reset"),
                        Action::AddBox => l.t("Küp eklendi", "Cube added"),
                        Action::AddSphere => l.t("Küre eklendi", "Sphere added"),
                        Action::AddPointLight => l.t("Nokta ışık eklendi", "Point light added"),
                        Action::AddSpotLight => l.t("Spot ışık eklendi", "Spot light added"),
                        Action::Duplicate => l.t("Nesne çoğaltıldı", "Object duplicated"),
                        Action::Delete => l.t("Nesne silindi", "Object deleted"),
                        Action::Play => l.t("Oynatma değişti", "Playback changed"),
                        Action::Reset => l.t("Kamera sıfırlandı", "Camera reset"),
                        Action::Pause => l.t("Oynatma durumu değişti", "Playback changed"),
                        Action::Toggle(k) => k.label(l).0,
                        Action::Restart => l.t("Sahne yeniden başlatıldı", "Scene restarted"),
                        _ => continue,
                    }
                    .to_owned(),
                };
                ui.horizontal_top(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{:02}:{:02}",
                            time.as_secs() / 60,
                            time.as_secs() % 60
                        ))
                        .monospace()
                        .color(MUTED),
                    );
                    let c = if matches!(e, Entry::Error(_)) {
                        WARM
                    } else {
                        TEXT
                    };
                    ui.add(egui::Label::new(egui::RichText::new(label).color(c)).wrap());
                });
            }
        });
}
fn metrics(ui: &mut Ui, l: Lang, s: State, rates: &mut Rates, count: usize) {
    let fg = s.flags[OptionKey::FrameGen as usize];
    let backend = if fg { "MetalFX FG" } else { "Metal" };
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(format!(
                    "{backend}     {} × {}     ·     {count} {}",
                    s.size[0],
                    s.size[1],
                    l.t("nesne", "objects")
                ))
                .strong(),
            );
            if rates.standby{
                ui.colored_label(GREEN,l.t("Beklemede · Son etkin kareler","Standby · Last active frames"));
            }else if fg {
                for (label, rate, color) in [
                    (
                        l.t("Gerçek 3B", "3D renders"),
                        rates.rate(|s| s != Presentation::Held),
                        BLUE,
                    ),
                    (
                        l.t("Ara kare", "Generated"),
                        rates.rate(|s| s == Presentation::Interpolated),
                        GREEN,
                    ),
                    (l.t("Sunum isteği", "Submitted"), rates.average(), TEXT),
                ] {
                    if let Some(value) = rate {
                        ui.colored_label(
                            color,
                            format!("    ·    {label} {value:.1}{}", l.t("/sn", "/s")),
                        );
                    }
                }
            } else if let Some(f) = rates.average() {
                ui.label(
                    egui::RichText::new(format!("     {f:.1} FPS    {:.2} ms", 1000. / f))
                        .color(GREEN),
                );
            }
        });
        ui.horizontal_wrapped(|ui| {
            let paused=rates.pinned.is_some();
            let label=if paused {l.t("Canlıya dön","Resume graph")}else{l.t("Grafiği tut","Hold graph")};
            if ui.add_enabled(rates.history.len()>=3,egui::Button::new(label)).on_hover_text(
                l.t("Grafiğin bir kopyasını tut. Oynatma ve ölçüm sürer.","Hold a snapshot. The simulation and timing continue.")).clicked() {
                rates.hold(!paused);
            }
            if paused {ui.colored_label(WARM,l.t("Sabit grafik","Graph held"));}
            let missed=rates.view().iter().filter(|s|s.ms[0]>1000./30.).count();
            if !rates.view().is_empty(){
                ui.colored_label(if missed>0 {WARM}else{MUTED},
                    format!("{}  {missed} / {}",l.t("33,3 ms üzeri","Over 33.3 ms"),rates.view().len()));
            }
        });
        if let Some([p95,worst,acquire,work])=rates.stats(){
            ui.horizontal_wrapped(|ui|{
                let row=|ui:&mut Ui,label:&str,v:f32,peak:bool,detail:&str|{
                    let color=if peak && v > 1000./30. {WARM} else {TEXT};
                    ui.colored_label(color, format!("{label}  {v:.2} ms")).on_hover_text(detail);
                    ui.add_space(8.);
                };
                row(ui,"P95",p95,true,l.t("Karelerin %95'i bu sürenin altında veya eşit.","95% of intervals are at or below this duration."));
                row(ui,l.t("En uzun","Max"),worst,true,l.t("Sunum istekleri arasındaki en uzun süre","Longest interval between submissions"));
                row(ui,l.t("Yüzey bekleme","Surface wait"),acquire,false,l.t("Yeni görüntü yüzeyini bekleme ortalaması. Ekran eşitlemesi dahildir.","Average time acquiring a surface, including display throttling."));
                row(ui,l.t("Hazırlık ve sunum","Build and present"),work,false,l.t("Yüzey alındıktan sonra sunuma kadar geçen ortalama süre. GPU süresi ayrı ölçülür.","Mean wall time from acquisition through submission. GPU time is separate."));
            });
        }
        if rates.view().len()>=3 {
            timing_chart(ui,l,rates);
        }
    });
}

fn timing_chart(ui: &mut Ui, l: Lang, rates: &Rates) {
    let series = rates.view();
    let n = series.len();
    let (peak, largest) = series
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.ms[0].total_cmp(&b.1.ms[0]))
        .unwrap();
    let height = (ui.available_height() - 28.).clamp(50., 112.);
    let (area, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let p = ui.painter();
    p.rect_filled(area, 3, FIELD);
    let plot = area.shrink2(vec2(3., 5.));
    let step = plot.width() / n as f32;
    let scale = plot.height() / largest.ms[0].max(38.);
    let hovered = response
        .hover_pos()
        .map(|pos| (((pos.x - plot.left()) / step) as usize).min(n - 1));
    let selected = hovered.unwrap_or(peak);
    let mut has_generated = false;
    for (i, frame) in series.iter().enumerate() {
        let x = plot.left() + (i as f32 + 0.5) * step;
        let [time, wait, build] = frame.ms;
        let mut base = plot.bottom();
        for (ms, color) in [
            (build, BLUE),
            (wait, WARM),
            ((time - wait - build).max(0.), MUTED),
        ] {
            let y = base - ms * scale;
            if ms > 0. {
                let width = if step > 3. { step - 1. } else { step.max(0.5) };
                p.vline(x, y..=base, Stroke::new(width, color));
            }
            base = y;
        }
        if frame.generated {
            p.circle_filled(pos2(x, base - 2.), 1.7, GREEN);
            has_generated = true;
        }
        if i == selected {
            p.vline(x, plot.y_range(), Stroke::new(1., TEXT));
            p.circle_filled(pos2(x, base), 2.6, TEXT);
        }
    }
    for hz in [60., 30.] {
        let y = plot.bottom() - scale * 1000. / hz;
        p.hline(
            plot.x_range(),
            y,
            Stroke::new(0.65, Color::from_white_alpha(83)),
        );
    }
    let [total, wait, build] = series[selected].ms;
    ui.horizontal_wrapped(|ui| {
        let label = if hovered.is_some() {
            l.t("Kare", "Frame")
        } else {
            l.t("En uzun", "Longest")
        };
        ui.strong(format!("{label}  {}  ·  {total:.2} ms", selected + 1));
        ui.colored_label(WARM, format!("{}  {wait:.2} ms", l.t("Yüzey", "Surface")));
        ui.colored_label(BLUE, format!("{}  {build:.2} ms", l.t("Hazırlık", "Build")));
        ui.colored_label(
            MUTED,
            format!(
                "{}  {:.2} ms",
                l.t("Diğer", "Other"),
                (total - wait - build).max(0.)
            ),
        );
        if has_generated {
            ui.colored_label(GREEN, l.t("• Ara kare", "• Generated"));
        }
    });
    response.on_hover_text(l.t("Görüntü yüzeyi, hazırlık ve diğer pencere işlemleri. Çizgiler 60 ve 30 FPS. GPU süreleri ayrıca ölçülür.",
        "Drawable wait, build and other window work. Guides at 60 and 30 FPS. GPU timing is separate."));
}
