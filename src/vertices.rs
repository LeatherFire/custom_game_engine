//! One allocation and one set of indices. Depth-only draws fetch positions,
//! cutouts add UV and color, and shaded passes add normals and tangents.
use crate::mesh::Vertex;
use bytemuck::{Pod, Zeroable};
use wgpu::*;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Coverage {
    uv: [f32; 2],
    color: [u8; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Basis {
    normal: [f32; 3],
    tangent: [f32; 4],
}

const fn stream<T>(attributes: &'static [VertexAttribute]) -> VertexBufferLayout<'static> {
    VertexBufferLayout {
        array_stride: size_of::<T>() as u64,
        step_mode: VertexStepMode::Vertex,
        attributes,
    }
}

// Shader locations are shared with geometry.wgsl and the GI projection pass.
const LAYOUTS: [VertexBufferLayout<'static>; 3] = [
    stream::<[f32; 3]>(&vertex_attr_array![0=>Float32x3]),
    stream::<Coverage>(&vertex_attr_array![2=>Float32x2, 4=>Unorm8x4]),
    stream::<Basis>(&vertex_attr_array![1=>Float32x3, 3=>Float32x4]),
];

const MOTION: [VertexBufferLayout<'static>; 4] = {
    let [pos, coverage, basis] = LAYOUTS;
    [
        pos,
        coverage,
        basis,
        stream::<[f32; 3]>(&vertex_attr_array![5=>Float32x3]),
    ]
};

// The resident terrain keeps positions and coverage identical to the
// original. The normal's fourth lane is ignored by the vec3f shader input.
const TERRAIN_LAYOUTS: [VertexBufferLayout<'static>; 3] = {
    let [positions, coverage, _] = LAYOUTS;
    [
        positions,
        coverage,
        stream::<[u16; 8]>(&vertex_attr_array![1=>Float16x4, 3=>Float16x4]),
    ]
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Inputs {
    Position,
    Mask,
    Surface,
    Motion,
}

impl Inputs {
    pub fn terrain_layouts() -> &'static [VertexBufferLayout<'static>] {
        &TERRAIN_LAYOUTS
    }

    pub fn layouts(self) -> &'static [VertexBufferLayout<'static>] {
        match self {
            Self::Position => &LAYOUTS[..1],
            Self::Mask => &LAYOUTS[..2],
            Self::Surface => &LAYOUTS,
            Self::Motion => &MOTION,
        }
    }
}

#[derive(Clone)]
pub struct Streams {
    pub(crate) storage: Buffer,
    // Positions, normal/tangent and previous positions. UV/color stay shared.
    pub(crate) pose: Option<Buffer>,
    pub(crate) history: bool,
    count: u64,
}

fn pack(vertices: &[Vertex], bytes: &mut [u8]) {
    let n = vertices.len();
    let (positions, rest) = bytes.split_at_mut(n * size_of::<[f32; 3]>());
    let (coverage, basis) = rest.split_at_mut(n * size_of::<Coverage>());
    let positions = bytemuck::cast_slice_mut(positions);
    let coverage = bytemuck::cast_slice_mut(coverage);
    let basis = bytemuck::cast_slice_mut(basis);
    for (i, v) in vertices.iter().enumerate() {
        positions[i] = v.position;
        coverage[i] = Coverage {
            uv: v.uv,
            color: v.color,
        };
        basis[i] = Basis {
            normal: v.normal,
            tangent: v.tangent,
        };
    }
}

impl Streams {
    pub(crate) fn packed(storage: Buffer, count: u64) -> Self {
        Self {
            storage,
            count,
            pose: None,
            history: false,
        }
    }
    pub fn upload(device: &Device, vertices: &[Vertex]) -> Self {
        Self::source(device, vertices, false)
    }
    pub fn source(device: &Device, vertices: &[Vertex], skinned: bool) -> Self {
        let storage = device.create_buffer(&BufferDescriptor {
            label: Some("Mesh vertex streams"),
            size: size_of_val(vertices) as u64,
            usage: BufferUsages::VERTEX
                | if skinned {
                    BufferUsages::STORAGE
                } else {
                    BufferUsages::empty()
                },
            mapped_at_creation: true,
        });
        pack(vertices, &mut storage.slice(..).get_mapped_range_mut());
        storage.unmap();
        Self::packed(storage, vertices.len() as u64)
    }

    pub fn bind(&self, pass: &mut RenderPass, inputs: Inputs) {
        if let Some(pose) = &self.pose {
            let n = self.count;
            pass.set_vertex_buffer(0, pose.slice(..12 * n));
            if inputs != Inputs::Position {
                pass.set_vertex_buffer(1, self.storage.slice(12 * n..24 * n));
            }
            if matches!(inputs, Inputs::Surface | Inputs::Motion) {
                pass.set_vertex_buffer(2, pose.slice(12 * n..40 * n));
            }
            if inputs == Inputs::Motion {
                let offset = if self.history { 40 * n } else { 0 };
                pass.set_vertex_buffer(3, pose.slice(offset..offset + 12 * n));
            }
            return;
        }
        let mut offset = 0;
        for (slot, layout) in inputs.layouts().iter().enumerate() {
            let end = offset + self.count * layout.array_stride;
            pass.set_vertex_buffer(slot as u32, self.storage.slice(offset..end));
            offset = end;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_only_packs_the_shading_basis() {
        let terrain = Inputs::terrain_layouts();
        assert_eq!(&terrain[..2], Inputs::Mask.layouts());
        assert_eq!(terrain[2].array_stride, 16);
        for (attribute, (location, offset)) in terrain[2].attributes.iter().zip([(1, 0), (3, 8)]) {
            assert_eq!(attribute.shader_location, location);
            assert_eq!(attribute.offset, offset);
            assert_eq!(attribute.format, VertexFormat::Float16x4);
        }
    }

    #[test]
    fn split_streams_preserve_vertex_order_precision_and_cutout_alpha() {
        let strides = |inputs: Inputs| inputs.layouts().iter().map(|l| l.array_stride).sum::<u64>();
        assert_eq!(strides(Inputs::Position), 12);
        assert_eq!(strides(Inputs::Mask), 24);
        assert_eq!(strides(Inputs::Surface), size_of::<Vertex>() as u64);
        let vertices = [0u8, 127, 255].map(|alpha| Vertex {
            position: [alpha as f32, 0.5, -10.25],
            uv: [-0.00001, 1.3 + alpha as f32],
            color: [254, 21, 66, alpha],
            normal: [0., 1., 0.],
            tangent: [1., 0., 0., -1.],
        });
        let mut packed = [Vertex::zeroed(); 3];
        let bytes = bytemuck::cast_slice_mut(&mut packed);
        pack(&vertices, bytes);
        for (i, v) in vertices.iter().enumerate() {
            let at = 12 * i;
            assert_eq!(&bytes[at..at + 12], bytemuck::bytes_of(&v.position));
            let at = 36 + 12 * i;
            assert_eq!(&bytes[at..at + 8], bytemuck::bytes_of(&v.uv));
            assert_eq!(&bytes[at + 8..at + 12], &v.color);
            let at = 72 + 28 * i;
            assert_eq!(&bytes[at..at + 12], bytemuck::bytes_of(&v.normal));
            assert_eq!(&bytes[at + 12..at + 28], bytemuck::bytes_of(&v.tangent));
        }
    }
}
