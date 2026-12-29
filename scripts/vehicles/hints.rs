use luma_engine::game::{Commands, FrameInput};

// Present one primary key per direction. A signed stick covers both directions.
pub fn show(input: &FrameInput, scene: &mut Commands, circuit: bool) {
    let key = |id: &str, sign: i8| {
        let bindings = input.bindings(id).iter().filter(|b| {
            sign == 0
                || b.scale.signum() as i8 == sign
                || matches!(
                    b.source.as_str(),
                    "PadLeftX" | "PadLeftY" | "PadRightX" | "PadRightY"
                )
        });
        let Some(b) = bindings.min_by_key(|b| b.source.starts_with("Pad")) else {
            return "-";
        };
        match b.source.as_str() {
            "ArrowLeft" => "Sol ok",
            "ArrowRight" => "Sağ ok",
            "ArrowUp" => "Yukarı ok",
            "ArrowDown" => "Aşağı ok",
            "Space" => "Boşluk",
            "ShiftLeft" => "Sol Shift",
            "ShiftRight" => "Sağ Shift",
            "Backspace" => "Backspace",
            "PadLeftTrigger" => "LT",
            "PadRightTrigger" => "RT",
            "PadLeftShoulder" => "LB",
            "PadRightShoulder" => "RB",
            "PadLeftX" => "LS X",
            "PadLeftY" => "LS Y",
            "PadRightX" => "RS X",
            "PadRightY" => "RS Y",
            "MouseLeft" => "M1",
            "MouseRight" => "M2",
            "MouseMiddle" => "M3",
            s => s
                .strip_prefix("Key")
                .or_else(|| s.strip_prefix("Digit"))
                .or_else(|| s.strip_prefix("Pad"))
                .unwrap_or(s),
        }
    };
    let axis = |id: &str, sign: i8| {
        let first = key(id, sign);
        let second = key(id, -sign);
        if first == second {
            first.to_owned()
        } else {
            format!("{first}/{second}")
        }
    };
    let mut ui = scene.ui();
    ui.text(
        if circuit { "road" } else { "drive" },
        format!(
            "{} gaz   {} yön\n{} fren   {} el freni",
            axis("throttle", 1),
            axis("steer", -1),
            key("brake", 0),
            key("handbrake", 0)
        ),
    );
    let mut button = |id: &str, name: &str| {
        let shortcut = key(id, 0);
        if shortcut != "-" && shortcut.chars().count() <= 3 {
            ui.text(id, format!("{name} {shortcut}"));
        }
    };
    button("camera", "Kamera");
    button("reset", "Sıfırla");
    if circuit {
        button("change", "Araç");
        button("down", "- Vites");
        button("up", "+ Vites");
    }
}
