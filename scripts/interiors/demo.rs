//! İki Oda · oda değişirken yalnız mobilyalar ve ışıklar yenilenir.
mod rooms;
use luma_engine::{
    game::{Commands, FrameInput, Game, Id, LightId, LightSettings, Object, World},
    ui::{Action, Anchor, Kind::*, Node, Patch},
};

#[derive(Default)]
pub struct Island {
    props: Vec<Id>,
    lights: Vec<(LightId, LightSettings)>,
    sun: ([f32; 3], f32),
    night: bool,
    close: bool,
    lit: bool,
    hidden: bool,
    english: bool,
    alternate: bool,
}

impl Island {
    fn place(&mut self, s: &mut Commands, path: &str, p: [f64; 3], yaw: f32, size: f32) {
        let object = Object::model(path).at(p).yaw(yaw).size([size; 3]);
        self.props.push(s.spawn(object));
    }

    fn lamp(&mut self, s: &mut Commands, settings: LightSettings) {
        self.lights.push((s.spawn_light(settings), settings));
    }

    fn open(&mut self, s: &mut Commands) {
        for id in self.props.drain(..) {
            s.remove(id);
        }
        for (id, _) in self.lights.drain(..) {
            s.remove_light(id);
        }
        self.lit = true;
        self.alternate = false;
        if self.night {
            rooms::listening(self, s);
        } else {
            rooms::garden(self, s);
        }
        s.sun(self.sun.0, self.sun.1);
        rooms::camera(s, self.night, self.close);
    }

    fn relight(&self, s: &mut Commands) {
        if self.night {
            for &(id, mut settings) in &self.lights {
                if !self.lit {
                    settings.light.intensity = 0.;
                }
                settings.shadow &= !self.alternate;
                s.set_light(id, settings);
            }
        } else {
            let (mut dir, power) = self.sun;
            if self.alternate {
                dir[2] = -dir[2];
            }
            s.sun(dir, power * if self.lit { 1. } else { 0.17 });
        }
    }

    fn labels(&self) -> [(&'static str, &'static str); 8] {
        let t = |tr, en| if self.english { en } else { tr };
        [
            (
                "room",
                if self.night {
                    t("Plak Odası", "Listening Room")
                } else {
                    t("Bahçe Salonu", "Garden Room")
                },
            ),
            ("other", t("Oda değiştir", "Switch room")),
            (
                "angle",
                if self.close {
                    t("Geniş açı", "Wide view")
                } else {
                    t("Yakın plan", "Close-up")
                },
            ),
            (
                "light",
                match (self.night, self.lit) {
                    (true, true) => t("Işıkları kapat", "Lights off"),
                    (true, false) => t("Işıkları aç", "Lights on"),
                    (false, true) => t("Güneşi kıs", "Dim sun"),
                    (false, false) => t("Tam güneş", "Full sun"),
                },
            ),
            ("reset", t("İlk bakış", "Reset view")),
            (
                "shadow",
                match (self.night, self.alternate) {
                    (true, false) => t("Gölgeyi kapat", "Shadows off"),
                    (true, true) => t("Gölgeyi aç", "Shadows on"),
                    (false, false) => t("Güneşi çevir", "Turn sun"),
                    (false, true) => t("Yönü geri al", "Restore sun"),
                },
            ),
            ("lang", t("English", "Türkçe")),
            (
                "tip",
                t(
                    "Esc ile gizle, tıklayarak geri getir.",
                    "Esc to hide. Click to show.",
                ),
            ),
        ]
    }
}

impl Game for Island {
    fn start(&mut self, s: &mut Commands) -> Result<(), String> {
        self.open(s);
        let labels = self.labels();
        let node = |(id, text), kind| Node::new(id, kind).text(text);
        s.ui().mount(
            Node::new("controls", Panel)
                .anchor(Anchor::BottomLeft)
                .width(304.)
                .padding(14.)
                .gap(8.)
                .children([
                    node(labels[0], Heading),
                    Node::new("actions", Grid)
                        .columns(2)
                        .gap(8.)
                        .children(labels[1..7].iter().map(|&label| node(label, Button))),
                    node(labels[7], Text),
                ]),
        );
        Ok(())
    }

    fn ui_action(&mut self, event: &Action, s: &mut Commands) -> Result<(), String> {
        let old = self.labels();
        let disabled = self.night && !self.lit;
        match event.id.as_str() {
            "$escape" => {
                self.hidden = true;
                s.ui().hidden("controls", true);
                return Ok(());
            }
            "angle" | "reset" => {
                self.close = event.id == "angle" && !self.close;
                rooms::camera(s, self.night, self.close);
            }
            "light" => {
                self.lit = !self.lit;
                self.relight(s);
            }
            "shadow" if !disabled => {
                self.alternate = !self.alternate;
                self.relight(s);
            }
            "lang" => self.english = !self.english,
            "other" => {
                self.night = !self.night;
                self.open(s);
            }
            _ => {}
        }
        for ((_, before), (id, after)) in old.into_iter().zip(self.labels()) {
            if before != after {
                s.ui().text(id, after);
            }
        }
        if disabled != (self.night && !self.lit) {
            s.ui().set(
                "shadow",
                Patch {
                    disabled: Some(self.night && !self.lit),
                    ..Default::default()
                },
            );
        }
        Ok(())
    }

    fn update(&mut self, input: FrameInput, _: World<'_>, s: &mut Commands) -> Result<(), String> {
        if self.hidden && input.clicked {
            self.hidden = false;
            s.ui().hidden("controls", false);
        }
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub async fn start(
    canvas: web_sys::HtmlCanvasElement,
) -> Result<luma_engine::WebEngine, wasm_bindgen::JsValue> {
    luma_engine::create_game(canvas, Island::default()).await
}
