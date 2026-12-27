//! Only compiled into the local verification binary. The test driver uses a
//! private pipe independent from MCP. No control commands exist in the app.
use super::*;
use crate::editor::Action;
use std::{
    io::{self, BufRead},
    sync::mpsc::{self, Receiver},
};

impl Editor {
    pub fn check_session(&mut self, engine: &Engine) -> Option<Action> {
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
        let command = COMMANDS.with(|r| r.try_recv()).ok()?;
        let p = &mut self.gui.panel;
        match command.as_str() {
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
            "quit" => return Some(Action::Quit),
            _ => panic!("invalid test step"),
        }
        self.gui.drawn = None;
        None
    }
}
