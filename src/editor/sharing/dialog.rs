use super::{Session, Share};
use crate::editor::{
    content::SCENES,
    projects,
    theme::{BLUE, GREEN, Lang, MUTED, TEXT, WARM},
};
use egui::{Align2, Context, FontId, RichText, Ui, pos2, vec2};
use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
use objc2_foundation::NSString;
use std::path::Path;

fn copy(text: &str) -> bool {
    // SAFETY: only called by the user's button on AppKit's main thread.
    unsafe {
        let board = NSPasteboard::generalPasteboard();
        board.clearContents();
        board.setString_forType(&NSString::from_str(text), NSPasteboardTypeString)
    }
}

fn config(server: &Path, token: &str, codex: bool) -> Option<String> {
    let node = ["/opt/homebrew/bin/node", "/usr/local/bin/node"]
        .into_iter()
        .find(|p| std::path::Path::new(p).is_file())
        .unwrap_or("node");
    let args = [server.to_str()?, "--editor"];
    if codex {
        return Some(format!(
            "[mcp_servers.luma]\ncommand = {node:?}\nargs = {}\n[mcp_servers.luma.env]\nLUMA_MCP_SESSION = {token:?}\n",
            serde_json::to_string(&args).ok()?
        ));
    }
    serde_json::to_string_pretty(&serde_json::json!({"mcpServers":{"luma":{
        "command":node,"args":args,"env":{"LUMA_MCP_SESSION":token}
    }}}))
    .ok()
}

impl Share {
    pub fn status(&mut self, ui: &mut Ui, x: f32, y: f32, l: Lang) {
        let active = self.active();
        let rect = egui::Rect::from_min_size(pos2(x, y - 10.), vec2(67., 20.));
        let response = ui
            .interact(rect, ui.id().with("share"), egui::Sense::click())
            .on_hover_text(if active {
                l.t("Paylaşımı yönet", "Manage sharing")
            } else {
                l.t("Yerel MCP bağlantısı", "Local MCP connection")
            });
        if response.hovered() || active {
            ui.painter()
                .rect_filled(rect, 4., super::super::theme::HOVER);
        }
        if active {
            ui.painter().circle_filled(pos2(x + 11., y), 3.5, GREEN);
        } else {
            ui.painter()
                .circle_stroke(pos2(x + 11., y), 3.5, (1., MUTED));
        }
        ui.painter().text(
            pos2(x + 22., y),
            Align2::LEFT_CENTER,
            "MCP",
            FontId::proportional(11.5),
            if active {
                GREEN
            } else if response.hovered() {
                TEXT
            } else {
                MUTED
            },
        );
        if response.clicked() {
            self.open = true
        }
    }
    pub fn dialog(&mut self, ctx: &Context, l: Lang, scene: usize, engine_dir: &Path) {
        if !self.open {
            return;
        }
        let mut close = false;
        let id = "mcp-settings".into();
        let resp=egui::Modal::new(id).area(egui::Modal::default_area(id).fade_in(false)).show(ctx,|ui|{
            ui.set_width(420_f32.min(ctx.screen_rect().width()-48.));
            ui.spacing_mut().item_spacing.y=9.;
            ui.horizontal(|ui|{
                ui.heading(l.t("Yerel MCP bağlantısı","Local MCP connection"));
                ui.label(RichText::new(if self.active(){l.t("Açık","On")}else{l.t("Kapalı","Off")})
                    .color(if self.active(){GREEN}else{MUTED}));
            });
            let (tr,en)=SCENES.get(scene).map(|s|(s.0,s.1)).unwrap_or(("Proje sahnesi","Project scene"));
            ui.label(RichText::new(l.t(tr,en)).color(BLUE).size(15.));
            ui.label(l.t(
                "Ajan bu sahnenin nesnelerini, seçimini, hatalarını ve kare sürelerini okuyabilir. Sahne değiştirmek veya proje merkezine dönmek bağlantıyı keser.",
                "The agent can read this scene’s objects, selection, errors and timings. Switching scenes or returning to the project center ends access."));
            ui.add_enabled_ui(!self.active(),|ui|{
                ui.checkbox(&mut self.allow_images,l.t("İstendiğinde 3B görünümü de paylaş","Also share the 3D viewport on request"));
            });
            if let Some(session)=&self.session {
                ui.label(RichText::new(l.t(
                    "Bağlantı anahtarı kopyalanan ayardadır. Yalnız güvendiğin yerel istemciye yapıştır. Ajan okuduklarını model sağlayıcısına iletebilir.",
                    "The copied configuration contains the session key. Paste it only into a trusted local client. An agent may send the data to its model provider.")).color(WARM));
                ui.horizontal_wrapped(|ui|{
                    for (codex,caption) in [(true,l.t("Codex ayarını kopyala","Copy Codex config")),(false,l.t("MCP JSON kopyala","Copy MCP JSON"))] {
                        if ui.button(caption).clicked(){
                            self.note=Some(match projects::mcp_path(engine_dir, l) {
                                Err(message) => message,
                                Ok(server) if config(&server, &session.token, codex).is_some_and(|s|copy(&s)) => {
                                    if projects::mcp_installed(engine_dir) {
                                        l.t("Panoya kopyalandı. Bu ayar tek oturum için geçerli.","Copied. This configuration is only valid for this session.")
                                    } else {
                                        l.t("Kopyalandı. Yerel MCP bağımlılıkları bulunamadı. Gerekirse motor klasöründe npm ci çalıştır.",
                                            "Copied. Local MCP dependencies were not found. Run npm ci in the engine folder if needed.")
                                    }.to_owned()
                                },
                                Ok(_) => l.t("Motor yolu veya pano kullanılamıyor.","Engine path or clipboard unavailable.").to_owned(),
                            });
                        }
                    }
                });
            }
            if let Some(note)=&self.note {ui.label(RichText::new(note).color(BLUE));}
            ui.separator();
            ui.horizontal(|ui|{
                if self.active(){
                    if ui.button(l.t("Paylaşımı durdur","Stop sharing")).clicked(){self.stop()}
                }else if ui.button(l.t("Bu sahneyi paylaş","Share this scene")).clicked(){
                    let key=if scene==usize::MAX {"project"} else {crate::native::SCENES.get(scene).copied().unwrap_or("lantern")};
                    match Session::start(key,self.allow_images) {
                        Ok(session)=>{self.session=Some(session);self.note=None;},
                        Err(_)=>self.note=Some(l.t("Yerel bağlantı açılamadı.","Could not open a local connection.").into()),
                    }
                }
                close=ui.button(l.t("Kapat","Close")).clicked();
            });
        });
        if close || resp.should_close() {
            self.open = false;
            self.note = None;
        }
    }
}

#[test]
fn settings_keep_the_selected_engine_path_and_put_the_session_key_in_env() {
    let server = Path::new("/Çalışma alanı/\"Studio\"/Engine/scripts/mcp/server.mjs");
    let key = "fake-in-memory-test-value";
    let data: serde_json::Value =
        serde_json::from_str(&config(server, key, false).unwrap()).unwrap();
    let options = &data["mcpServers"]["luma"];
    let args = serde_json::json!([server, "--editor"]);
    assert_eq!(options["args"], args);
    assert_eq!(options["env"]["LUMA_MCP_SESSION"], key);
    let toml = config(server, key, true).unwrap();
    let (command, env) = toml.split_once("[mcp_servers.luma.env]").unwrap();
    assert!(command.contains(&format!("args = {args}")));
    assert!(!command.contains(key));
    assert!(env.contains(&format!("LUMA_MCP_SESSION = {key:?}")));
}
