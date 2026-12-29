//! Neutral, transient D1 setup for inspecting a rig. No game project writes.
//! The editor and multi-angle capture use identical sets and light placement.
use glam::DVec3;
use luma_engine::{
    document::{Body, Document, Light, Local, Material, Mesh, Node, Sun},
    game::{LightKind, VehicleSpec},
};

pub const SOURCES: [([f64; 3], [u8; 3], f32); 7] = [
    ([-3.55, 4.67, -3.2], [255, 233, 217], 21.),
    ([3.57, 3.65, 2.61], [215, 236, 255], 29.),
    ([-0.4, 5.21, 0.48], [250, 254, 255], 14.),
    ([-3.25, 2.9, 2.8], [255, 242, 229], 8.),
    ([2.81, 2.51, -3.55], [234, 248, 255], 11.),
    ([-2.58, 1.06, -5.9], [227, 239, 255], 8.),
    ([1.09, 1.06, 5.51], [255, 232, 209], 8.),
];

/// Driver mount in the sprung body's frame. Orbit is relative to straight ahead.
pub fn driver(pivot: [f64; 3], yaw: f64, rise: f64) -> ([f64; 3], [f64; 3]) {
    let eye = DVec3::from_array(pivot) + DVec3::new(0., 0.302, 0.557);
    let target = eye + DVec3::new(yaw.sin(), -0.164 - 0.25 * rise, -yaw.cos());
    (eye.to_array(), target.to_array())
}

pub fn dimensions(spec: &VehicleSpec) -> (f64, f64) {
    let mut length = spec.size[2];
    let mut width = spec.size[0];
    let mut clearance = spec.size[1] * 0.5;
    for w in &spec.wheels {
        length = length.max(2. * (w.center[2].abs() + w.radius));
        width = width.max(2. * w.center[0].abs() + w.width);
        clearance = clearance.max(w.radius - w.center[1]);
    }
    // Maintain throw, illuminance and framing on vehicles of different sizes.
    let scale = (length / 4.42)
        .max(width / 2.55)
        .max((clearance + spec.size[1] * 0.65) / 1.7);
    (scale.clamp(0.18, 14.), clearance)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BodyView {
    #[default]
    Complete,
    Section,
    Frame,
}

impl BodyView {
    /// Only change the transient subject. Section mode retains the lower
    /// door and its hinge even when its sash has been removed.
    pub fn setup(self, spec: &VehicleSpec, paper: bool) -> Document {
        let mut doc = set(spec);
        if paper {
            high_key(&mut doc, spec, self);
        }
        let subject = doc.nodes[0].vehicle.as_mut().unwrap();
        // The isolated inspection set has no destructive impacts.
        subject.damage = None;
        if self != Self::Complete {
            subject
                .panels
                .retain(|p| self == Self::Section && !p.cutaway);
            for piece in &mut subject.panels {
                piece.upper_model = None;
            }
            // The user can bind a lamp to any detached piece. There is no
            // lighting test in the two stripped-down inspection modes.
            subject.lamps = None;
            if self == Self::Frame {
                subject.instruments = None;
            }
        }
        doc
    }
}

pub fn set(spec: &VehicleSpec) -> Document {
    let (scale, height) = dimensions(spec);
    let mut nodes = Vec::with_capacity(34);
    let basic = |name: &str| Node {
        id: name.to_owned(),
        ..Default::default()
    };
    nodes.push(Node {
        vehicle: Some(spec.clone()),
        transform: Local {
            position: [0., height, 0.],
            ..Default::default()
        },
        ..basic("subject")
    });
    nodes.push(Node {
        mesh: Some(Mesh::Ground),
        body: Some(Body::default()),
        transform: Local {
            scale: [200. * scale; 3],
            ..Default::default()
        },
        material: Some(Material {
            color: "#7c8084".into(),
            metallic: 0.22,
            roughness: 0.345,
        }),
        ..basic("floor")
    });
    let rotation = |d: DVec3| {
        let v = d.normalize();
        [v.y.asin(), (-v.x).atan2(-v.z), 0.]
    };
    nodes.push(Node {
        sun: Some(Sun { intensity: 0.16 }),
        transform: Local {
            rotation: rotation(DVec3::new(0.62, -0.515, 0.58)),
            ..Default::default()
        },
        ..basic("ambient")
    });
    for i in 0..24 {
        let a = std::f64::consts::TAU * i as f64 / 24.;
        nodes.push(Node {
            mesh: Some(Mesh::Box),
            transform: Local {
                position: [a.sin() * 14., 20.5, a.cos() * 14.].map(|v| v * scale),
                rotation: [0., a, 0.],
                scale: [3.96, 42., 0.38].map(|v| v * scale),
            },
            material: Some(Material {
                color: "#6c7077".into(),
                metallic: 0.2,
                roughness: 0.59,
            }),
            ..basic(&format!("wall-{i}"))
        });
    }
    for (i, (p, [r, g, b], power)) in SOURCES.into_iter().enumerate() {
        let aim = DVec3::Y * 0.85 - DVec3::from_array(p);
        nodes.push(Node {
            light: Some(Light {
                kind: LightKind::Spot,
                color: format!("#{r:02x}{g:02x}{b:02x}"),
                intensity: power * (scale * scale) as f32,
                range: 16. * scale as f32,
                angle_deg: 54.,
                shadow: true,
                ..Default::default()
            }),
            transform: Local {
                position: p.map(|v| v * scale),
                rotation: rotation(aim),
                ..Default::default()
            },
            ..basic(&format!("light-{i}"))
        });
    }
    Document {
        schema: 1,
        fog: None,
        nodes,
    }
}

/// High-key photographic setup. All surfaces and lights are ordinary scene
/// components. A matte plinth replaces the normal tiled inspection floor.
fn high_key(doc: &mut Document, spec: &VehicleSpec, mode: BodyView) {
    let (scale, height) = dimensions(spec);
    for node in &mut doc.nodes {
        if let Some(sun) = node.sun.as_mut() {
            sun.intensity = 0.24;
        }
        if let Some(mat) = &mut node.material {
            if node.body.is_some() {
                node.mesh = Some(Mesh::Box);
                node.transform.scale = [34. * scale, 0.12 * scale, 34. * scale];
                node.transform.position[1] = -0.06 * scale;
                mat.color = "#c1bec4".into();
                mat.metallic = 0.03;
                mat.roughness = 0.75;
            } else {
                mat.color = "#e0dfe6".into();
                mat.metallic = 0.02;
                mat.roughness = 0.94;
            }
        }
        if let Some(lamp) = &mut node.light {
            lamp.intensity *= 0.83;
            lamp.angle_deg = 74.;
            lamp.color = "#fffcfa".into();
        }
    }
    for (i, (x, y, z, power)) in [
        (-4.56, 2.93, -1.12, 37.),
        (4.53, 3.28, 1.62, 47.),
        (-0.79, 3.49, -5.38, 39.),
        (0.54, 3.11, 5.37, 42.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = DVec3::new(x, y, z);
        let v = (DVec3::Y * 0.72 - p).normalize();
        doc.nodes.push(Node {
            id: format!("fill-{i}"),
            light: Some(Light {
                kind: LightKind::Spot,
                color: "#f8faff".into(),
                intensity: power * (scale * scale) as f32,
                range: 9.5 * scale as f32,
                angle_deg: 55.,
                penumbra: 0.42,
                shadow: true,
                ..Default::default()
            }),
            transform: Local {
                position: (p * scale).into(),
                rotation: [v.y.asin(), (-v.x).atan2(-v.z), 0.],
                ..Default::default()
            },
            ..Default::default()
        });
    }
    // Aim a pair of short-range diffuse fills into a closed cabin. The
    // steering mount locates the cockpit in chassis space on either side.
    if mode == BodyView::Complete
        && let Some(wheel) = spec
            .instruments
            .as_ref()
            .and_then(|i| i.steering_wheel.as_ref())
    {
        let center = DVec3::new(0., height + wheel.pivot[1], wheel.pivot[2]);
        for (id, offset, pitch, intensity, reach) in [
            (
                "cabin-fill",
                DVec3::new(0., 0.338, 0.604),
                -0.38,
                0.96,
                1.53,
            ),
            (
                "foot-fill",
                DVec3::new(0., -0.212, 0.129),
                -0.61,
                0.149,
                0.92,
            ),
        ] {
            doc.nodes.push(Node {
                id: id.into(),
                light: Some(Light {
                    kind: LightKind::Spot,
                    color: "#fffaf6".into(),
                    intensity: intensity * (scale * scale) as f32,
                    range: reach * scale as f32,
                    angle_deg: 74.,
                    penumbra: 0.54,
                    shadow: true,
                    ..Default::default()
                }),
                transform: Local {
                    position: (center + offset * scale).into(),
                    rotation: [pitch, 0., 0.],
                    ..Default::default()
                },
                ..Default::default()
            });
        }
    }
    for i in 0..12 {
        let a = std::f64::consts::TAU * i as f64 / 12.;
        let v = DVec3::new(a.sin(), 0., a.cos());
        // Feather the junction of the matte floor and the wall without
        // spilling another key onto the car or taking up the shadow atlas.
        doc.nodes.push(Node {
            id: format!("cove-{i}"),
            light: Some(Light {
                kind: LightKind::Spot,
                color: "#fffcfc".into(),
                intensity: 157. * (scale * scale) as f32,
                range: 13. * scale as f32,
                angle_deg: 63.,
                penumbra: 0.7,
                ..Default::default()
            }),
            transform: Local {
                position: ((v * 11.63 + DVec3::Y * 7.13) * scale).into(),
                rotation: [-1.43, (-v.x).atan2(-v.z), 0.],
                ..Default::default()
            },
            ..Default::default()
        });
        let p = (v * 1.84 + DVec3::Y * 5.7) * scale;
        doc.nodes.push(Node {
            id: format!("bounce-{i}"),
            light: Some(Light {
                kind: LightKind::Spot,
                color: "#fffbf9".into(),
                intensity: 126. * (scale * scale) as f32,
                range: 26. * scale as f32,
                angle_deg: 72.,
                penumbra: 0.55,
                ..Default::default()
            }),
            transform: Local {
                position: p.into(),
                rotation: [-0.48, (-v.x).atan2(-v.z), 0.],
                ..Default::default()
            },
            ..Default::default()
        });
    }
}
