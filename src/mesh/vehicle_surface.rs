//! Material-level classification is done once at import. Only an instance
//! carrying an actual vehicle hit uses it. Do not match model paths or
//! substring fragments like "DashLight", "SilverGlass" or "BrakeDisc".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum VehicleSurface {
    #[default]
    Body,
    Pane,
    Lamp,
}

impl VehicleSurface {
    pub(super) fn classify(name: Option<&str>, transmission: f32, alpha: f32, emits: bool) -> Self {
        let Some(name) = name else { return Self::Body };
        let name = name.to_ascii_lowercase();
        // Blender disambiguates identical material names with .001 etc.
        let key = name
            .rsplit_once('.')
            .filter(|(_, n)| n.len() == 3 && n.bytes().all(|b| b.is_ascii_digit()))
            .map_or(name.as_str(), |(base, _)| base);
        match key {
            "window" | "windscreen" | "windshield" | "glass" | "canopy" | "heated"
            | "luma.window"
                if transmission > 0. || alpha == -2. =>
            {
                Self::Pane
            }
            "lens" | "optic" | "reflector" | "prism" | "blinker" | "signal" | "headlight"
            | "headlamp" | "taillight" | "brakelight" | "signallight" | "luma.lamp" => Self::Lamp,
            "led" | "redline" | "reverse" | "tail" | "stop" | "back-up" if emits => Self::Lamp,
            _ => Self::Body,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::VehicleSurface::{self, *};
    #[test]
    fn vehicle_surface_classification_is_conservative() {
        for (name, t, a, emits, expected) in [
            ("Glass", 0., -2., false, Pane),
            ("canopy", 1., -1., false, Pane),
            ("heated", 0.8, -1., false, Pane),
            ("Luma.Window.001", 1., -1., false, Pane),
            ("Glass", 0., -1., false, Body),
            ("silverglass", 1., -1., false, Body),
            ("lens", 0.9, -1., false, Lamp),
            ("Headlight", 0., -1., true, Lamp),
            ("LED", 0., -1., true, Lamp),
            ("tail", 0., -1., false, Body),
            ("brake", 0., -1., false, Body),
            ("Dashboard", 0., -1., true, Body),
            ("Luma.Lamp", 0., -1., false, Lamp),
            ("mirror", 1., -1., false, Body),
        ] {
            assert_eq!(
                VehicleSurface::classify(Some(name), t, a, emits),
                expected,
                "{name}"
            );
        }
        assert_eq!(VehicleSurface::classify(None, 1., -2., true), Body);
    }
}
