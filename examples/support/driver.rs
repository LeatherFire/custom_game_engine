// Drive the same action map as an actual keyboard. Legacy axis and movement
// are left in the input for older test games and independent camera tests.
use luma_engine::{
    Engine,
    actions::{Bindings, Map},
};
pub fn bindings() -> Result<Bindings, String> {
    let read = |name: &str| std::fs::read_to_string(name).map_err(|e| format!("{name} · {e}"));
    if let Ok(s) = read("input.json") {
        return serde_json::from_str(&s).map_err(|e| e.to_string());
    }
    let doc = serde_json::from_str(&read("Game.json")?).map_err(|e| e.to_string())?;
    luma_engine::actions::read(&doc)
}
pub fn set(e: &mut Engine, keys: u8, brake: bool) {
    for (i, code) in ["KeyW", "KeyA", "KeyS", "KeyD"].into_iter().enumerate() {
        e.action_key(code, keys & (1 << i) != 0);
    }
    e.action_key("ArrowLeft", brake);
}
pub fn replay() -> Result<Map, String> {
    Map::new(bindings()?)
}
