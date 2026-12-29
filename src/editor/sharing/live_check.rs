//! Only compiled into the local verification binary. The test driver uses a
//! private pipe independent from MCP. No control commands exist in the app.
use super::*;
use crate::editor::Action;
use std::{
    io::{self, BufRead},
    sync::mpsc::{self, Receiver},
};

impl Editor {
    pub fn next_check_command() -> Option<String> {
        thread_local! {
            static COMMANDS: Receiver<String>={
                let (tx,rx)=mpsc::channel();
                std::thread::spawn(move|| {
                    for line in io::stdin().lock().lines().map_while(Result::ok) {
                        if tx.send(line).is_err(){return}
                    }
                    let _=tx.send("quit".into());
                });
                rx
            };
        }
        COMMANDS.with(|r| r.try_recv()).ok()
    }
    pub fn check_session(&mut self, command: &str, engine: &Engine) -> Option<Action> {
        let p = &mut self.gui.panel;
        match command {
            "share" | "images" => {
                assert!(!p.share.active());
                let session = Session::start(
                    crate::native::SCENES[self.scene as usize],
                    command == "images",
                )
                .unwrap();
                println!("LUMA_TEST {}", session.token);
                p.share.session = Some(session);
            }
            "pick" => {
                let mut scene = luma_engine::editor_scene::Snapshot::default();
                scene.sync(engine);
                p.inspector.sync(engine);
                p.inspector.select(Some(
                    scene.objects.iter().find(|o| o.id == 3).unwrap().key(),
                ));
                println!("LUMA_TEST picked");
            }
            "stop" => {
                p.share.stop();
                println!("LUMA_TEST stopped");
            }
            "scene" => {
                println!("LUMA_TEST switched");
                return Some(Action::Select(1));
            }
            "standby" => {
                println!(
                    "LUMA_TEST {}",
                    serde_json::json!({
                        "idle":p.rates.standby,"draws":self.still.renders,
                        "overlays":self.still.overlays,"editing":p.tools.editing,
                        "objects":engine.editor_scene_key().2,
                        "dirty":p.level.as_ref().is_some_and(|level| level.dirty()),
                        "camera":engine.editor_viewpoint(),"flags":super::super::flags(engine),
                        "throttle":engine.input_actions().held("throttle"),
                        "speed":engine.editor_vehicle(1).and_then(|id| engine.world().vehicle(id).map(|v| v.speed)),
                        "continuous":p.space.prefs.continuous
                    })
                );
                return None;
            }
            "continuous" => p.space.prefs.continuous = !p.space.prefs.continuous,
            "repaint" => self.still.repaint = Some(std::time::Instant::now()),
            "focus" => {
                p.space.frame = true;
                self.still.repaint = Some(std::time::Instant::now());
            }
            "box" => return Some(Action::AddBox),
            "undo" => return Some(Action::Undo),
            "light" => return Some(Action::Toggle(crate::editor::OptionKey::Fog)),
            "play" => return Some(Action::Play),
            "quit" => return Some(Action::Quit),
            _ => panic!("invalid test step"),
        }
        self.gui.drawn = None;
        None
    }
}
