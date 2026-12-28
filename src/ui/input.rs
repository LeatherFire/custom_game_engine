//! Girdiyi yalnız son çizilen ekrandaki görünür alanlara yönlendir.
use super::{Action, Area, Kind, Node, State, paint::Painter};
use crate::{Engine, scene::Scene};
use egui::{Pos2, pos2};
use std::{cell::RefCell, collections::HashMap};

#[derive(Default)]
pub(crate) struct Runtime {
    painter: Option<Painter>,
    generation: Option<u64>,
    scale: f32,
    areas: Vec<Area>,
    focus: Option<String>,
    // Pointer focus on a HUD button must not capture the game's horizontal axis.
    navigating: bool,
    hover: Option<String>,
    capture: Option<String>,
    modal: Option<String>,
    restore: HashMap<String, Option<String>>,
    scroll: HashMap<String, f32>,
    actions: RefCell<Vec<Action>>,
}

fn controls<'a>(list: &'a [Node], out: &mut Vec<&'a str>) {
    for n in list {
        if n.hidden || n.disabled {
            continue;
        }
        if n.kind.interactive() {
            out.push(&n.id);
        }
        controls(&n.children, out);
    }
}
impl State {
    fn controls(&self) -> Vec<&str> {
        let mut ids = Vec::new();
        if let Some(i) = self.modal() {
            controls(&self.roots[i..=i], &mut ids);
        } else {
            controls(&self.roots, &mut ids);
        }
        ids
    }
}
impl Runtime {
    pub(crate) fn take_actions(&self) -> Vec<Action> {
        self.actions.take()
    }
    fn send(&mut self, id: &str, value: f32) {
        let actions = self.actions.get_mut();
        if actions.len() < 256 {
            actions.push(Action {
                id: id.to_owned(),
                value,
            });
        }
    }
    fn sync(&mut self, state: &State) {
        let modal = state.modal().map(|i| state.roots[i].id.as_str());
        if modal != self.modal.as_deref() {
            self.hover = None;
            self.capture = None;
            if let Some(old) = self.modal.take() {
                if !state.enabled(&old) && !state.node(&old).is_some_and(|n| !n.hidden) {
                    self.focus = self.restore.remove(&old).flatten();
                }
            }
            if let Some(id) = modal {
                self.restore
                    .entry(id.to_owned())
                    .or_insert_with(|| self.focus.clone());
                self.modal = Some(id.to_owned());
            }
        }
        if self.focus.as_ref().is_some_and(|id| !state.enabled(id)) {
            self.focus = None;
        }
        if self.focus.is_none() && modal.is_some() {
            self.focus = state.controls().first().map(|s| s.to_string());
        }
        if self.capture.as_ref().is_some_and(|id| !state.enabled(id)) {
            self.capture = None;
        }
        if self.hover.as_ref().is_some_and(|id| !state.enabled(id)) {
            self.hover = None;
        }
        self.scroll.retain(|id, _| state.node(id).is_some());
        self.restore.retain(|id, _| state.node(id).is_some());
    }

    pub(crate) fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        output: &wgpu::TextureView,
        size: (u32, u32),
        scene: &Scene,
    ) -> Result<(), String> {
        let state = &scene.ui;
        if self.generation != Some(scene.audio_generation) {
            *self = Self {
                generation: Some(scene.audio_generation),
                scale: self.scale,
                ..Default::default()
            };
        }
        if state.roots.is_empty() {
            if self.painter.is_some() {
                *self = Self {
                    generation: self.generation,
                    scale: self.scale,
                    ..Default::default()
                }
            }
            return Ok(());
        }
        self.sync(state);
        if state.roots.iter().all(|n| n.hidden) {
            self.areas.clear();
            return Ok(());
        }
        let scale = self.scale();
        let painter = self
            .painter
            .get_or_insert_with(|| Painter::new(device, format));
        if let Some(areas) = painter.draw(
            device,
            queue,
            output,
            size,
            scale,
            state,
            self.focus.as_deref(),
            self.hover.as_deref(),
            &self.scroll,
        )? {
            self.areas = areas;
        }
        Ok(())
    }

    fn scale(&self) -> f32 {
        if self.scale > 0. { self.scale } else { 1. }
    }
    fn hit(&self, point: Pos2) -> Option<&Area> {
        // Önce en üstte çizilen alanı bul. Pasif öğe de arkasını örter.
        self.areas
            .iter()
            .rev()
            .find(|a| a.rect.contains(point) && a.clip.contains(point))
    }
    fn scroll_into_view(&mut self, state: &State, id: &str) {
        let Some(target) = self.areas.iter().find(|a| a.id == id) else {
            return;
        };
        let path = &state.paths[id];
        let mut rect = target.rect;
        for a in self
            .areas
            .iter()
            .rev()
            .filter(|a| a.max_scroll > 0. && path.starts_with(&state.paths[&a.id]))
        {
            let delta = (rect.bottom() - a.viewport.bottom()).max(0.)
                + (rect.top() - a.viewport.top()).min(0.);
            let y = self.scroll.entry(a.id.clone()).or_default();
            let before = *y;
            *y = (*y + delta).clamp(0., a.max_scroll);
            rect = rect.translate(egui::vec2(0., before - *y));
        }
    }

    fn key(&mut self, state: &State, code: &str, shift: bool) -> bool {
        let modal = state.paused || state.modal().is_some();
        if code == "Escape" {
            if modal || state.roots.iter().any(|n| !n.hidden) {
                self.send("$escape", 1.);
                return true;
            }
            return false;
        }
        let node = self
            .focus
            .as_ref()
            .filter(|id| state.enabled(id))
            .and_then(|id| state.node(id));
        if let Some(n) = node {
            match code {
                "Enter" | "Space" | "NumpadEnter"
                    if n.kind == Kind::Button || n.kind == Kind::Checkbox =>
                {
                    self.activate(n);
                    return true;
                }
                "ArrowLeft" | "ArrowRight" | "Home" | "End" if n.kind == Kind::Slider => {
                    let current = self.pending_value(n);
                    let value = match code {
                        "Home" => 0.,
                        "End" => 1.,
                        "ArrowLeft" => current - 0.05,
                        _ => current + 0.05,
                    };
                    self.send(&n.id, value.clamp(0., 1.));
                    return true;
                }
                _ => {}
            }
        }
        if code == "Tab"
            || (modal || node.is_some()) && matches!(code, "ArrowUp" | "ArrowDown")
            || (modal || self.navigating && node.is_some())
                && matches!(code, "ArrowLeft" | "ArrowRight")
        {
            let ids = state.controls();
            let len = ids.len();
            if len == 0 {
                return modal;
            }
            let reverse = code == "Tab" && shift || matches!(code, "ArrowUp" | "ArrowLeft");
            let index = ids.iter().position(|id| Some(*id) == self.focus.as_deref());
            let new = match index {
                None if reverse => len - 1,
                None => 0,
                Some(i) if reverse => (i + len - 1) % len,
                Some(i) => (i + 1) % len,
            };
            self.navigating = !modal;
            self.focus = Some(ids[new].into());
            self.scroll_into_view(state, ids[new]);
            return true;
        }
        modal
    }

    // Aynı karede iki ayrı basış iki istektir. Yeni değer çizilene kadar
    // ikinci istek ilkinden devam eder. Son kararı yine oyun verir.
    fn pending_value(&self, n: &Node) -> f32 {
        self.actions
            .borrow()
            .iter()
            .rev()
            .find(|a| a.id == n.id)
            .map_or(n.value, |a| a.value)
    }
    fn activate(&mut self, n: &Node) {
        let value = match n.kind {
            Kind::Button => 1.,
            Kind::Checkbox => f32::from(self.pending_value(n) < 0.5),
            _ => return,
        };
        self.navigating = false;
        self.send(&n.id, value);
    }
    fn slider(&mut self, state: &State, x: f32) {
        let Some(id) = &self.capture else { return };
        if !state.node(id).is_some_and(|n| n.kind == Kind::Slider) {
            return;
        }
        let Some(a) = self.areas.iter().find(|a| a.id == *id) else {
            return;
        };
        let value = ((x - a.rect.left()) / a.rect.width().max(1.)).clamp(0., 1.);
        let actions = self.actions.get_mut();
        if let Some(last) = actions.last_mut().filter(|a| a.id == *id) {
            last.value = value;
        } else if actions.len() < 256 {
            actions.push(Action {
                id: id.clone(),
                value,
            });
        }
    }
    fn pointer(&mut self, state: &State, event: &str, point: Pos2, delta: f32) -> bool {
        let modal = state.paused || state.modal().is_some();
        let captured = self.capture.is_some();
        if matches!(event, "blur" | "cancel") {
            self.capture = None;
            self.hover = None;
            if event == "blur" {
                self.actions.get_mut().clear();
            }
            return modal || captured;
        }
        let area = self.hit(point);
        let covered = area.is_some();
        let path = area.and_then(|a| state.paths.get(&a.id));
        let hit = area
            .filter(|a| state.enabled(&a.id))
            .and_then(|a| state.node(&a.id));
        self.hover = hit.filter(|n| n.kind.interactive()).map(|n| n.id.clone());
        match event {
            "scroll" => {
                // Yalnız işaretçinin altındaki öğenin kendi kaydırma alanına
                // veya üst öğesine ilet. Arkadaki bağımsız bir listeyi oynatma.
                if let Some(path) = path
                    && let Some(a) = self.areas.iter().rev().find(|a| {
                        a.max_scroll > 0.
                            && state.paths.get(&a.id).is_some_and(|p| path.starts_with(p))
                            && state.enabled(&a.id)
                    })
                {
                    let offset = self.scroll.entry(a.id.clone()).or_default();
                    *offset = (*offset + delta).clamp(0., a.max_scroll);
                    return true;
                }
            }
            "down" => {
                self.navigating = false;
                self.capture = hit.map(|n| n.id.clone());
                if !modal || self.hover.is_some() {
                    self.focus = self.hover.clone();
                }
                self.slider(state, point.x);
            }
            "move" => self.slider(state, point.x),
            "up" => {
                self.slider(state, point.x);
                if let Some(n) = hit
                    && self.capture.as_ref() == Some(&n.id)
                {
                    self.activate(n)
                }
                self.capture = None;
            }
            _ => {}
        }
        modal || captured || covered
    }
    #[cfg(any(feature = "diagnostics", all(feature = "editor", target_os = "macos")))]
    pub(crate) fn inventory(&self, state: &State) -> serde_json::Value {
        let rows: Vec<_> = self
            .areas
            .iter()
            .filter_map(|a| {
                let n = state.node(&a.id)?;
                let r = a.rect.intersect(a.clip);
                if !r.is_positive() {
                    return None;
                }
                Some(
                    serde_json::json!({"id":n.id,"role":n.kind,"text":n.text,"value":n.value,
                "enabled":state.enabled(&n.id),"bounds":[r.min.x,r.min.y,r.width(),r.height()]}),
                )
            })
            .collect();
        serde_json::json!({"paused":state.paused,"theme":state.theme,"focus":self.focus,"scale":self.scale(),"items":rows})
    }
}

impl Engine {
    pub fn ui_active(&self) -> bool {
        !self.show_sample && (self.game.ui.paused || self.game.ui.roots.iter().any(|n| !n.hidden))
    }
    pub fn ui_modal(&self) -> bool {
        !self.show_sample && (self.game.ui.paused || self.game.ui.modal().is_some())
    }
    pub fn ui_paused(&self) -> bool {
        !self.show_sample && self.game.ui.paused
    }
    pub fn ui_scale(&mut self, scale: f32) {
        if scale.is_finite() && scale > 0. {
            self.ui.scale = scale.clamp(0.25, 8.);
        }
    }
    pub fn ui_events(&mut self) -> Option<String> {
        let actions = self.ui.take_actions();
        if actions.is_empty() {
            None
        } else {
            serde_json::to_string(&actions).ok()
        }
    }
    pub fn ui_pointer(&mut self, event: &str, x: f32, y: f32, delta: f32) -> bool {
        if !self.ui_active() || !delta.is_finite() || !x.is_finite() || !y.is_finite() {
            return false;
        }
        let scale = self.ui.scale();
        self.ui.pointer(
            &self.game.ui,
            event,
            pos2(x / scale, y / scale),
            delta / scale,
        )
    }
    pub fn ui_key(&mut self, code: &str, shift: bool) -> bool {
        self.ui_active() && self.ui.key(&self.game.ui, code, shift)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::Edit;

    fn area(id: &str, max_scroll: f32) -> Area {
        let rect = egui::Rect::from_min_max(pos2(0., 0.), pos2(40., 40.));
        Area {
            id: id.to_owned(),
            rect,
            clip: rect,
            viewport: rect,
            max_scroll,
        }
    }

    #[test]
    fn covered_controls_and_scene_do_not_receive_pointer_or_wheel() {
        let mut state = State::default();
        let mut ui = Runtime::default();
        let p = pos2(20., 20.);
        state
            .apply(Edit::Mount {
                node: Node::new("liste", Kind::List).children([Node::new("oyna", Kind::Button)]),
            })
            .unwrap();
        state
            .apply(Edit::Mount {
                node: Node::new("üst", Kind::Button).disabled(true),
            })
            .unwrap();
        ui.areas = vec![area("liste", 80.), area("oyna", 0.), area("üst", 0.)];
        for event in ["down", "up", "scroll"] {
            assert!(ui.pointer(&state, event, p, 10.));
        }
        assert!(ui.take_actions().is_empty());
        assert!(ui.scroll.is_empty());
        assert_eq!(ui.focus, None);
        assert_eq!(ui.hover, None);
        // Alttaki düğme olmadan da devre dışı denetim 3B seçimi engeller.
        ui.areas.drain(..2);
        assert!(ui.pointer(&state, "down", p, 0.));
        assert!(ui.pointer(&state, "up", p, 0.));
        assert!(ui.pointer(&state, "scroll", p, 10.));
        assert!(!ui.pointer(&state, "down", pos2(50., 50.), 0.));
        // Üst pencere kalkınca satır üzerindeki tekerlek kendi listesine gider.
        state.apply(Edit::Remove { id: "üst".into() }).unwrap();
        ui.areas = vec![area("liste", 80.), area("oyna", 0.)];
        assert!(ui.pointer(&state, "scroll", p, 10.));
        assert_eq!(ui.scroll["liste"], 10.);
        assert!(ui.pointer(&state, "down", p, 0.));
        assert!(ui.pointer(&state, "up", p, 0.));
        assert!(!ui.key(&state, "ArrowLeft", false));
        assert!(!ui.key(&state, "ArrowRight", false));
        assert!(ui.key(&state, "Tab", false));
        assert!(ui.key(&state, "ArrowRight", false));
        assert_eq!(
            ui.take_actions(),
            [Action {
                id: "oyna".into(),
                value: 1.
            }]
        );
    }

    #[test]
    fn consecutive_activations_use_the_last_requested_value_until_draw() {
        let mut state = State::default();
        state
            .apply(Edit::Mount {
                node: Node::new("menü", Kind::Panel).modal(true).children([
                    Node::new("ışık", Kind::Checkbox),
                    Node::new("ses", Kind::Slider),
                ]),
            })
            .unwrap();
        let mut ui = Runtime::default();
        ui.sync(&state);
        for code in ["Space", "Enter", "Tab", "ArrowRight", "ArrowRight"] {
            assert!(ui.key(&state, code, false));
        }
        assert_eq!(
            ui.take_actions(),
            [
                Action {
                    id: "ışık".into(),
                    value: 1.
                },
                Action {
                    id: "ışık".into(),
                    value: 0.
                },
                Action {
                    id: "ses".into(),
                    value: 0.05
                },
                Action {
                    id: "ses".into(),
                    value: 0.1
                },
            ]
        );
        // Oyun isteği kabul etmemişse sonraki kare kayıtlı değerden başlar.
        assert!(ui.key(&state, "ArrowRight", false));
        assert_eq!(
            ui.take_actions(),
            [Action {
                id: "ses".into(),
                value: 0.05
            }]
        );
    }
}
