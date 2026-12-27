//! TS tel biçimini tek komut halinde çöz. Metin ve artıkları okurken tüm kareyi kopyalama.
use super::{
    Animation, Body, CameraLook, CameraSettings, Command, Id, Light, LightId, LightKind, Material,
    Object, Shape, Sound, Transform,
};
use glam::Vec3;

fn uint(x: f32) -> bool {
    (0.0..=16_777_215.).contains(&x) && x.fract() == 0.
}

fn take<'a>(packet: &mut &'a [f32], n: usize, err: &str) -> Result<&'a [f32], String> {
    let (head, rest) = packet.split_at_checked(n).ok_or(err)?;
    *packet = rest;
    Ok(head)
}

fn text(bytes: &[f32]) -> Result<String, String> {
    if bytes
        .iter()
        .any(|v| !(0.0..=255.).contains(v) || v.fract() != 0.)
    {
        return Err("Invalid text payload bytes".into());
    }
    String::from_utf8(bytes.iter().map(|&v| v as u8).collect()).map_err(|e| e.to_string())
}

pub(crate) fn decode(packet: &mut &[f32]) -> Result<Command, String> {
    let c = take(packet, 16, "truncated TS command")?;
    if !c.iter().all(|v| v.is_finite()) {
        return Err("non-finite TS command".into());
    }
    if !uint(c[0]) || !uint(c[1]) {
        return Err("Invalid opcode or entity ID".into());
    }
    let tag = c[0] as u32;
    let op = tag & !16;
    let id = Id(c[1] as u32);
    let mut position = Vec3::from_slice(&c[2..]).as_dvec3();
    let size = Vec3::from_slice(&c[5..]);
    let mut target = size.as_dvec3();
    if tag != op {
        if !matches!(op, 1 | 2 | 3 | 5 | 6 | 7 | 14 | 39 | 33 | 34 | 41 | 42) {
            return Err("Invalid precision flag".into());
        }
        let low = take(
            packet,
            if op == 6 { 6 } else { 3 },
            "Truncated position residual",
        )?;
        if !low.iter().all(|v| v.is_finite()) {
            return Err("Non-finite position residual".into());
        }
        position += Vec3::from_slice(low).as_dvec3();
        if op == 6 {
            target += Vec3::from_slice(&low[3..]).as_dvec3();
        }
    }
    let transform = Transform {
        position: position.to_array(),
        size: size.to_array(),
        yaw: c[8],
    };
    let color = [c[9], c[10], c[11]];
    Ok(match op {
        0 => Command::Reset,
        1 | 2 | 3 | 5 => {
            let shape = match op {
                1 => Shape::Box,
                2 => Shape::Sphere,
                3 => Shape::Ground,
                _ => {
                    if !uint(c[15]) {
                        return Err("Invalid model path length".into());
                    }
                    let path = text(take(packet, c[15] as usize, "bad model path")?)?;
                    if path.is_empty() {
                        Shape::Lantern
                    } else {
                        Shape::Model(path)
                    }
                }
            };
            let body = match c[14] {
                0. => None,
                1. => Some(Body::Fixed),
                2. => Some(Body::Dynamic),
                _ => return Err("Invalid body mode".into()),
            };
            Command::Spawn(
                id,
                Object {
                    shape,
                    transform,
                    material: Material {
                        color,
                        metallic: c[12],
                        roughness: c[13],
                    },
                    body,
                },
            )
        }
        4 => Command::Sun([c[2], c[3], c[4]], c[14]),
        // A camera uses neither yaw nor material. Old packets set c[12]
        // to zero. Never interpret their white colour as lens settings.
        6 => {
            let manual = match c[8] {
                0. => false,
                1. => true,
                _ => return Err("Invalid camera controls".into()),
            };
            let settings = match c[12] {
                0. => CameraSettings {
                    manual,
                    ..Default::default()
                },
                1. => CameraSettings {
                    manual,
                    focus_distance: (c[9] != 0.).then_some(c[9]),
                    f_stop: (c[10] != 0.).then_some(c[10]),
                    exposure_ev: c[11],
                    look: match c[13] {
                        0. => CameraLook::Standard,
                        1. => CameraLook::Natural,
                        _ => return Err("Invalid camera look".into()),
                    },
                },
                _ => return Err("Invalid camera flags".into()),
            };
            Command::Camera(position.to_array(), target.to_array(), c[14], settings)
        }
        7 => Command::Set(id, transform),
        8 => Command::Remove(id),
        9 | 10 => {
            if (op == 10 && c[3..15].iter().any(|&x| x != 0.))
                || !matches!(c[4], 0. | 1.)
                || !uint(c[15])
            {
                return Err("Invalid animation options".into());
            }
            let clip = text(take(packet, c[15] as usize, "Truncated animation name")?)?;
            if op == 9 {
                Command::Animate(
                    id,
                    Animation {
                        clip,
                        start: c[2],
                        speed: c[3],
                        looping: c[4] == 1.,
                    },
                )
            } else {
                Command::Play(id, clip, c[2])
            }
        }
        11 => {
            if !matches!(c[2], 0. | 1.)
                || !uint(c[3])
                || !uint(c[15])
                || c[3] >= c[15]
                || c[4..15].iter().any(|&v| v != 0.)
            {
                return Err("Invalid sound command".into());
            }
            let payload = take(packet, c[15] as usize, "Truncated sound command")?;
            let (path, clip) = payload.split_at(payload.len() - c[3] as usize);
            Command::Sound(Sound {
                path: text(path)?,
                follow: (id.0 != 0).then_some(id),
                looping: c[2] == 1.,
                clip: if clip.is_empty() {
                    None
                } else {
                    Some(text(clip)?)
                },
            })
        }
        12 if c[1..].iter().all(|&n| n == 0.) => Command::ClaimMovement,
        13 => {
            if !uint(c[2])
                || !matches!(c[3], 0. | 1.)
                || c[4..9].iter().chain(&c[12..]).any(|&v| v != 0.)
                || color.iter().any(|v| !(0.0..=c[3]).contains(v))
            {
                return Err("Invalid part color command".into());
            }
            Command::Paint(id, c[2] as u32, (c[3] == 1.).then_some(color))
        }
        14 if id.0 == 0 && c[5..].iter().all(|&v| v == 0.) => {
            Command::Character(position.to_array())
        }
        15 if id.0 == 0 && c[4..].iter().all(|&v| v == 0.) => Command::Drive([c[2], c[3]]),
        32 if c[1..15].iter().all(|v| *v == 0.) && uint(c[15]) && c[15] <= 1_048_576. => {
            let json = text(take(packet, c[15] as usize, "Truncated UI command")?)?;
            Command::Ui(serde_json::from_str(&json).map_err(|e| format!("Arayüz komutu · {e}"))?)
        }
        33 | 34 | 41 | 42 if c[15] == 0. => Command::SpawnLight(
            LightId(id.0),
            Light {
                kind: if matches!(op, 33 | 41) {
                    LightKind::Point
                } else {
                    LightKind::Spot
                },
                position: position.to_array(),
                direction: [c[5], c[6], c[7]],
                color,
                intensity: c[12],
                range: c[8],
                angle: c[13],
                penumbra: c[14],
            }
            .shadow(matches!(op, 41 | 42)),
        ),
        35 if c[2..].iter().all(|v| *v == 0.) => Command::RemoveLight(LightId(id.0)),
        36 | 37 => {
            if id.0 == 0
                || c[2..15].iter().any(|&x| x != 0.)
                || !uint(c[15])
                || !(1.0..=65_536.).contains(&c[15])
            {
                return Err("Invalid animator header".into());
            }
            let json = text(take(packet, c[15] as usize, "Truncated animator command")?)?;
            // Serde structs also accept positional arrays. The public wire format
            // always names its fields, even for a one-parameter change.
            if !json.trim_start().starts_with('{') {
                return Err("Expected an animator object".into());
            }
            let error = |e| format!("Invalid animator command {op} for model {} · {e}", id.get());
            if op == 36 {
                Command::Animator(id, serde_json::from_str(&json).map_err(error)?)
            } else {
                Command::AnimationInputs(id, serde_json::from_str(&json).map_err(error)?)
            }
        }
        38 if id.0 != 0 && c[2..].iter().all(|&x| x == 0.) => Command::ResumeAnimation(id),
        39 if id.0 == 0 && c[5..].iter().all(|&v| v == 0.) => {
            Command::ResetCharacter(position.to_array())
        }
        40 if c[1..15].iter().all(|&v| v == 0.) && uint(c[15]) && c[15] <= 16_384. => {
            let json = text(take(packet, c[15] as usize, "Truncated save")?)?;
            if !json.is_empty()
                && !serde_json::from_str::<serde_json::Value>(&json).is_ok_and(|v| v.is_object())
            {
                return Err("Expected a JSON save object".into());
            }
            Command::Checkpoint(json)
        }
        _ => return Err(format!("Unknown TS opcode {op}")),
    })
}
