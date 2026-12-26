//! glTF 2.0 §§3.7.3, 3.11 and Appendix C. The loaded rig is immutable and
//! shared between materials and instances. Each playback owns its pose buffer.

use glam::{Mat4, Quat, Vec3, Vec4};
use gltf::{
    Semantic,
    accessor::{DataType as D, Dimensions},
    animation::{Interpolation, Property, util::ReadOutputs},
    scene::Transform,
};
use std::{collections::BTreeMap, sync::Arc};

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Influence {
    pub joints: [u32; 4],
    pub weights: [f32; 4],
}

pub struct Skin {
    pub rig: Arc<Rig>,
    pub weights: Vec<Influence>,
}

impl Skin {
    pub fn append(
        &mut self,
        prim: &gltf::Primitive<'_>,
        buffers: &[Vec<u8>],
        expand: Option<&[u32]>,
    ) -> Result<(), String> {
        if prim.morph_targets().next().is_some() {
            return Err("Morph targets on skinned glTF primitives are unsupported".into());
        }
        if prim
            .attributes()
            .any(|(s, _)| matches!(s, Semantic::Joints(i) | Semantic::Weights(i) if i != 0))
        {
            return Err("Only four joint influences per vertex are supported".into());
        }
        if !prim.get(&Semantic::Joints(0)).is_some_and(|a| {
            a.dimensions() == Dimensions::Vec4
                && !a.normalized()
                && matches!(a.data_type(), D::U8 | D::U16)
        }) {
            return Err("Expected glTF JOINTS_0 as unsigned byte or short VEC4".into());
        }
        let attr = prim
            .get(&Semantic::Weights(0))
            .ok_or("Missing glTF WEIGHTS_0")?;
        if attr.dimensions() != Dimensions::Vec4
            || !matches!(
                (attr.data_type(), attr.normalized()),
                (D::F32, false) | (D::U8 | D::U16, true)
            )
        {
            return Err("Expected glTF WEIGHTS_0 as float or normalized unsigned VEC4".into());
        }
        let reader = prim.reader(|b| Some(&buffers[b.index()]));
        let joints = reader
            .read_joints(0)
            .ok_or("Missing glTF JOINTS_0 data")?
            .into_u16();
        let weights = reader
            .read_weights(0)
            .ok_or("Missing glTF WEIGHTS_0 data")?
            .into_f32();
        // mesh::append has verified the attribute counts and triangle indices.
        let base = self.weights.len();
        self.weights.reserve(joints.len());
        for (joints, weights) in joints.zip(weights) {
            if joints.iter().any(|&i| i as usize >= self.rig.joint_count()) {
                return Err("glTF JOINTS_0 index outside skin palette".into());
            }
            let sum: f32 = weights.iter().sum();
            // Quantized sums must equal the full integer range. Allow only
            // float roundoff here, then normalize for stable affine blends.
            if weights.iter().any(|w| !(0.0..=1.0).contains(w))
                || sum <= 0.
                || (attr.normalized() && (sum - 1.).abs() > 1e-6)
            {
                return Err("Invalid glTF WEIGHTS_0 vector".into());
            }
            for i in 1..4 {
                if weights[i] > 0. && (0..i).any(|j| joints[i] == joints[j] && weights[j] > 0.) {
                    return Err("Duplicate non-zero glTF joint influence".into());
                }
            }
            self.weights.push(Influence {
                joints: joints.map(u32::from),
                weights: weights.map(|w| w / sum),
            });
        }
        if let Some(indices) = expand {
            let source = self.weights.split_off(base);
            self.weights
                .extend(indices.iter().map(|&i| source[i as usize]));
        }
        Ok(())
    }
}

pub(crate) mod footing;
mod machine;
pub use machine::{
    AnimationCondition, AnimationInputs, AnimationMachine, AnimationTransition, SpeedCondition,
};
mod playback;
use playback::{Frame, FromPose};
pub(crate) use playback::{Key, Playback, Pose};

#[derive(Clone, Copy)]
struct Local {
    t: Vec3,
    r: Quat,
    s: Vec3,
}

impl Local {
    fn sample(mut self, tracks: &mut &[Track], index: usize, time: f32) -> Self {
        while let Some(track) = tracks.first().filter(|a| a.node == index) {
            let value = track.value(time);
            match track.property {
                Property::Translation => self.t = value.truncate(),
                Property::Rotation => self.r = Quat::from_vec4(value).normalize(),
                Property::Scale => self.s = value.truncate(),
                Property::MorphTargetWeights => unreachable!(),
            }
            *tracks = &tracks[1..];
        }
        self
    }

    fn blend(self, other: Self, weight: f32) -> Self {
        if weight <= 0. {
            return self;
        }
        if weight >= 1. {
            return other;
        }
        Self {
            t: self.t.lerp(other.t, weight),
            r: self.r.slerp(other.r, weight).normalize(),
            s: self.s.lerp(other.s, weight),
        }
    }
}

pub struct Rig {
    // Parents precede children. Non-joint ancestors may also be animated.
    nodes: Vec<Node>,
    // In glTF joint order, independent of scene traversal order.
    joints: Vec<(usize, Mat4)>,
    clips: BTreeMap<String, Clip>,
}

struct Node {
    parent: Option<usize>,
    rest: Transform,
}

struct Clip {
    duration: f32,
    tracks: Vec<Track>,
}

struct Track {
    node: usize,
    property: Property,
    interpolation: Interpolation,
    times: Vec<f32>,
    values: Vec<Vec4>,
}

impl Rig {
    pub fn load(
        doc: &gltf::Document,
        scene: &gltf::Scene<'_>,
        skin: gltf::Skin<'_>,
        buffers: &[Vec<u8>],
    ) -> Result<Self, String> {
        let mut needed = vec![false; doc.nodes().len()];
        let count = skin.joints().len();
        if count == 0 || count > u16::MAX as usize + 1 {
            return Err("Invalid glTF joint count".into());
        }
        for joint in skin.joints() {
            if std::mem::replace(&mut needed[joint.index()], true) {
                return Err("Duplicate joint in glTF skin".into());
            }
        }

        // Walk the selected scene iteratively, then prune unrelated branches
        // once at load time. The optional skeleton node is not a transform reset.
        let mut seen = vec![false; needed.len()];
        let mut order = Vec::new();
        let mut pending: Vec<_> = scene.nodes().map(|n| (n, None)).collect();
        while let Some((node, parent)) = pending.pop() {
            let index = node.index();
            if std::mem::replace(&mut seen[index], true) {
                return Err("Repeated node in glTF scene graph".into());
            }
            pending.extend(node.children().map(|n| (n, Some(index))));
            order.push((node, parent));
        }
        for (node, parent) in order.iter().rev() {
            if let Some(parent) = parent {
                needed[*parent] |= needed[node.index()];
            }
        }
        let mut mapping = vec![None; needed.len()];
        let mut nodes = Vec::new();
        for (node, parent) in order {
            if needed[node.index()] {
                mapping[node.index()] = Some(nodes.len());
                let rest = node.transform();
                if let Transform::Decomposed { rotation, .. } = rest
                    && !Quat::from_array(rotation).is_normalized()
                {
                    return Err("Invalid glTF joint rotation".into());
                }
                nodes.push(Node {
                    parent: parent.and_then(|p| mapping[p]),
                    rest,
                });
            }
        }

        let mut binds = if let Some(a) = skin.inverse_bind_matrices() {
            if a.dimensions() != Dimensions::Mat4
                || a.data_type() != D::F32
                || a.normalized()
                || a.count() < count
            {
                return Err("Expected a glTF float MAT4 inverse bind per joint".into());
            }
            Some(
                skin.reader(|b| Some(&buffers[b.index()]))
                    .read_inverse_bind_matrices()
                    .ok_or("Missing glTF inverse bind matrices")?,
            )
        } else {
            None
        };
        let mut joints = Vec::with_capacity(count);
        for joint in skin.joints() {
            let index = mapping[joint.index()].ok_or("glTF joint outside selected scene")?;
            let inverse = if let Some(binds) = &mut binds {
                let m = Mat4::from_cols_array_2d(
                    &binds.next().ok_or("Truncated inverse bind matrices")?,
                );
                if !m.is_finite() || m.row(3) != Vec4::W {
                    return Err("Invalid glTF inverse bind matrix".into());
                }
                m
            } else {
                Mat4::IDENTITY
            };
            joints.push((index, inverse));
        }

        let mut clips = BTreeMap::new();
        for anim in doc.animations() {
            let name = anim
                .name()
                .filter(|name| !name.is_empty())
                .map_or_else(|| format!("Animation_{}", anim.index()), str::to_owned);
            let mut tracks = Vec::new();
            let mut duration = 0.0_f32;
            for channel in anim.channels() {
                // gltf 1.4 validates the sampler, but Target::node/property
                // would unwrap an invalid channel target without these checks.
                let target =
                    &doc.as_json().animations[anim.index()].channels[channel.index()].target;
                let gltf::json::validation::Checked::Valid(property) = target.path else {
                    return Err(format!("Unsupported target path in glTF clip {name}"));
                };
                let node = mapping
                    .get(target.node.value())
                    .ok_or("Invalid glTF animation target node")?;
                let mut track = Track::read(channel, property, buffers)?;
                // Keep all skins on the document's common clip clock, even
                // when the longest channel targets a different skeleton.
                duration = duration.max(*track.times.last().unwrap());
                if let Some(index) = *node {
                    if matches!(nodes[index].rest, Transform::Matrix { .. }) {
                        return Err(format!("Matrix node animated by glTF clip {name}"));
                    }
                    track.node = index;
                    tracks.push(track);
                }
            }
            tracks.sort_unstable_by_key(|t| (t.node, t.property as u8));
            if tracks
                .windows(2)
                .any(|t| t[0].node == t[1].node && t[0].property == t[1].property)
            {
                return Err(format!("Duplicate animation channel in glTF clip {name}"));
            }
            if clips
                .insert(name.clone(), Clip { duration, tracks })
                .is_some()
            {
                return Err(format!("Ambiguous glTF clip name {name}"));
            }
        }
        Ok(Self {
            nodes,
            joints,
            clips,
        })
    }

    pub fn joint_count(&self) -> usize {
        self.joints.len()
    }

    pub fn duration(&self, clip: &str) -> Option<f32> {
        self.clips.get(clip).map(|c| c.duration)
    }

    fn tracks(&self, frame: Frame<'_>) -> Result<&[Track], String> {
        if !frame.time.is_finite() {
            return Err("Non-finite glTF animation time".into());
        }
        match frame.clip {
            None => Ok(&[]),
            Some(name) => self
                .clips
                .get(name)
                .map(|clip| clip.tracks.as_slice())
                .ok_or_else(|| format!("Unknown glTF clip {name}")),
        }
    }

    // Blend in parent-local space before traversing the hierarchy. A missing
    // channel inherits its own bind component, never the other clip's value.
    fn locals<'a>(&'a self, pose: Pose<'a>) -> Result<impl Iterator<Item = Local> + 'a, String> {
        let mut target = self.tracks(pose.target)?;
        let mut source = match &pose.mix {
            Some((FromPose::Running(frame), _)) => self.tracks(*frame)?,
            _ => &[],
        };
        Ok(self.nodes.iter().enumerate().map(move |(index, node)| {
            let Transform::Decomposed {
                translation,
                rotation,
                scale,
            } = node.rest
            else {
                // Matrix nodes are never animated. Keep their original matrix
                // (including shear) in the hierarchy below.
                return Local {
                    t: Vec3::ZERO,
                    r: Quat::IDENTITY,
                    s: Vec3::ONE,
                };
            };
            let rest = Local {
                t: translation.into(),
                r: Quat::from_array(rotation),
                s: scale.into(),
            };
            let to = rest.sample(&mut target, index, pose.target.time);
            let Some((from, weight)) = &pose.mix else {
                return to;
            };
            let start = match from {
                FromPose::Running(frame) => rest.sample(&mut source, index, frame.time),
                FromPose::Interrupted(motion, drift) => motion[index].follow(*drift),
            };
            start.blend(to, *weight)
        }))
    }

    #[cfg(test)]
    pub fn sample(
        &self,
        clip: Option<&str>,
        time: f32,
        output: &mut Vec<Mat4>,
    ) -> Result<(), String> {
        self.evaluate(
            Pose {
                target: Frame { clip, time },
                mix: None,
            },
            output,
        )
    }

    pub fn evaluate(&self, pose: Pose<'_>, output: &mut Vec<Mat4>) -> Result<(), String> {
        let locals = self.locals(pose)?;
        // Reuse the tail of the caller's allocation for joint world matrices.
        let count = self.joints.len();
        output.resize(count, Mat4::IDENTITY);
        output.reserve(self.nodes.len());
        for (node, trs) in self.nodes.iter().zip(locals) {
            let local = match node.rest {
                Transform::Matrix { matrix } => Mat4::from_cols_array_2d(&matrix),
                Transform::Decomposed { .. } => {
                    Mat4::from_scale_rotation_translation(trs.s, trs.r, trs.t)
                }
            };
            let world = node
                .parent
                .map_or(local, |parent| output[count + parent] * local);
            output.push(world);
        }
        for (i, &(node, inverse)) in self.joints.iter().enumerate() {
            output[i] = output[count + node] * inverse;
        }
        output.truncate(count);
        if output.iter().any(|m| !m.is_finite()) {
            return Err("Non-finite glTF joint pose".into());
        }
        Ok(())
    }
}

impl Track {
    fn read(
        channel: gltf::animation::Channel<'_>,
        property: Property,
        buffers: &[Vec<u8>],
    ) -> Result<Self, String> {
        let sampler = channel.sampler();
        let interpolation = sampler.interpolation();
        let input = sampler.input();
        let output = sampler.output();
        if input.dimensions() != Dimensions::Scalar
            || input.data_type() != D::F32
            || input.normalized()
        {
            return Err("Expected glTF animation times as float SCALAR".into());
        }
        let cubic = interpolation == Interpolation::CubicSpline;
        if (cubic && input.count() < 2)
            || input.count().checked_mul(if cubic { 3 } else { 1 }) != Some(output.count())
        {
            return Err("Invalid glTF keyframe count".into());
        }
        let format = (output.dimensions(), output.data_type(), output.normalized());
        let valid = match property {
            Property::Translation | Property::Scale => format == (Dimensions::Vec3, D::F32, false),
            Property::Rotation => matches!(
                format,
                (Dimensions::Vec4, D::F32, false)
                    | (Dimensions::Vec4, D::I8 | D::U8 | D::I16 | D::U16, true)
            ),
            Property::MorphTargetWeights => {
                return Err("glTF morph animation is unsupported".into());
            }
        };
        if !valid {
            return Err(format!("Invalid glTF {property:?} keyframe format"));
        }
        let reader = channel.reader(|b| Some(&buffers[b.index()]));
        let times: Vec<_> = reader
            .read_inputs()
            .ok_or("Missing glTF animation times")?
            .collect();
        if times.is_empty()
            || times.iter().any(|t| !t.is_finite() || *t < 0.)
            || times.windows(2).any(|t| t[1] <= t[0])
        {
            return Err("Expected strictly increasing non-negative glTF key times".into());
        }
        let mut values: Vec<_> = match reader.read_outputs().ok_or("Missing glTF keyframes")? {
            ReadOutputs::Translations(v) | ReadOutputs::Scales(v) => {
                v.map(|v| Vec3::from(v).extend(0.)).collect()
            }
            ReadOutputs::Rotations(v) => v.into_f32().map(Vec4::from).collect(),
            ReadOutputs::MorphTargetWeights(_) => unreachable!(),
        };
        if values.iter().any(|v| !v.is_finite()) {
            return Err("Non-finite glTF keyframe".into());
        }
        if property == Property::Rotation {
            // In/out tangents are derivatives, not unit quaternions.
            for key in values
                .iter_mut()
                .skip(cubic as usize)
                .step_by(if cubic { 3 } else { 1 })
            {
                *key = key
                    .try_normalize()
                    .ok_or("Invalid glTF rotation keyframe")?;
            }
        }
        Ok(Self {
            node: 0,
            property,
            interpolation,
            times,
            values,
        })
    }

    fn value(&self, time: f32) -> Vec4 {
        let right = self.times.partition_point(|&t| t <= time);
        let left = right.saturating_sub(1);
        let cubic = self.interpolation == Interpolation::CubicSpline;
        let i = if cubic { left * 3 + 1 } else { left };
        let a = self.values[i];
        if right == 0
            || right == self.times.len()
            || self.times[left] == time
            || self.interpolation == Interpolation::Step
        {
            return a;
        }
        let dt = self.times[right] - self.times[left];
        let t = (time - self.times[left]) / dt;
        if cubic {
            // Hermite tangents are velocities per second. Convert to the
            // interval's parameter and normalize quaternion results afterwards.
            let t2 = t * t;
            let t3 = t2 * t;
            a * (2. * t3 - 3. * t2 + 1.)
                + self.values[i + 1] * ((t3 - 2. * t2 + t) * dt)
                + self.values[i + 3] * (3. * t2 - 2. * t3)
                + self.values[i + 2] * ((t3 - t2) * dt)
        } else if self.property == Property::Rotation {
            Quat::from_vec4(a)
                .slerp(Quat::from_vec4(self.values[right]), t)
                .into()
        } else {
            a.lerp(self.values[right], t)
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod transition_tests;

#[cfg(test)]
mod machine_tests;
