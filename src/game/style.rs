//! Shared illustration settings. Palette stops are display-referred sRGB,
//! after exposure and tonemapping, never inputs to illumination.
use super::{CameraLook, CameraSettings};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StylePreset {
    Line,
    Print,
}

const fn contour() -> u8 {
    80
}
const fn tones() -> u8 {
    6
}
pub type Palette = [[u8; 3]; 4];
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CameraStyle {
    pub preset: StylePreset,
    /// Edge ink in percent, 0 to 100.
    #[serde(default = "contour")]
    pub contour: u8,
    /// Perceptual luminance levels before print screening, 2 to 12.
    #[serde(default = "tones")]
    pub tones: u8,
    /// Line ink, shadow tint, light tint and sky tint, in that order.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "colors")]
    pub palette: Option<Palette>,
}
impl CameraStyle {
    pub const fn line() -> Self {
        Self {
            preset: StylePreset::Line,
            contour: contour(),
            tones: tones(),
            palette: None,
        }
    }
    pub const fn print() -> Self {
        Self {
            preset: StylePreset::Print,
            ..Self::line()
        }
    }
    pub fn colors(&self) -> Palette {
        self.palette.unwrap_or(match self.preset {
            StylePreset::Line => [
                [24, 23, 45],
                [123, 115, 168],
                [255, 231, 202],
                [255, 146, 79],
            ],
            StylePreset::Print => [
                [22, 36, 48],
                [52, 104, 105],
                [255, 234, 188],
                [242, 155, 80],
            ],
        })
    }
    pub(crate) fn valid(self) -> bool {
        self.contour <= 100 && (2..=12).contains(&self.tones)
    }
    pub(crate) fn uniform(self) -> [[f32; 4]; 5] {
        let mut data = [[0.; 4]; 5];
        data[0] = [
            if self.preset == StylePreset::Line {
                1.
            } else {
                2.
            },
            self.contour as f32 / 100.,
            self.tones as f32,
            0.,
        ];
        for (field, color) in data[1..].iter_mut().zip(self.colors()) {
            field[..3].copy_from_slice(&color.map(|v| f32::from(v) / 255.));
        }
        data
    }
}
impl CameraSettings {
    /// Keeps all lens fields, manual mode and the underlying AgX response.
    /// None returns to the original display pipeline.
    pub fn with_style(mut self, style: Option<CameraStyle>) -> Self {
        let natural = self.natural();
        self.look = match style {
            Some(style) => CameraLook::Styled { natural, style },
            None if natural => CameraLook::Natural,
            None => CameraLook::Standard,
        };
        self
    }
    pub fn style(&self) -> Option<CameraStyle> {
        if let CameraLook::Styled { style, .. } = self.look {
            Some(style)
        } else {
            None
        }
    }
    pub fn natural(&self) -> bool {
        matches!(
            self.look,
            CameraLook::Natural | CameraLook::Styled { natural: true, .. }
        )
    }
}

mod colors {
    use super::*;
    pub(super) fn serialize<S: serde::Serializer>(
        p: &Option<Palette>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        p.map(|cs| cs.map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}")))
            .serialize(s)
    }
    pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
        d: D,
    ) -> Result<Option<Palette>, D::Error> {
        let raw = <[String; 4]>::deserialize(d)?;
        let mut palette = [[0u8; 3]; 4];
        for (out, code) in palette.iter_mut().zip(raw) {
            *out = crate::document::color(&code).map_err(serde::de::Error::custom)?;
        }
        Ok(Some(palette))
    }
}
