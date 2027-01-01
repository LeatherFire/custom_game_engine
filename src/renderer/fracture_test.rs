//! R10 · Read back the same local surface functions used in the draw passes.
use wgpu::*;

const CHECK: &str = concat!(
    include_str!("../shaders/frame.wgsl"),
    include_str!("../shaders/swell.wgsl"),
    include_str!("../shaders/coast.wgsl"),
    include_str!("../shaders/dents.wgsl"),
    include_str!("../shaders/fracture.wgsl"),
    include_str!("../shaders/geometry.wgsl"),
    r#"
@group(0) @binding(4) var<storage,read_write> samples:array<vec4f>;

// R09 packed presses on a 2 m wide chassis. The low bits select the
// inward axis (+Z for the nose, -Z for the tail, +X for the left door).
fn test_mark(p:vec3f,axis:f32,strength:f32)->vec4f {
    let cm=round(200.*(.23+.53*strength));
    return vec4f(p,-(cm*8.+axis+.875*strength));
}
@compute @workgroup_size(64)
fn inspect(@builtin(global_invocation_id) id:vec3u) {
    let nose=vec3f(0.,0.,-2.);
    let hit=test_mark(nose,4.,1.);
    if id.x==0u {
        var obj:Instance;
        obj.previous[0][3]=2.;
        obj.wind=test_mark(vec3f(-.82,0.,-2.),4.,1.);
        let left=failed_lamp(obj,vec3f(-.82,.08,-1.95));
        let right=failed_lamp(obj,vec3f(.82,.08,-1.95));
        let side=loose_lip(nose+vec3f(0.,-.2,0.),test_mark(nose,0.,1.));
        let top=loose_lip(nose+vec3f(0.,.4,0.),hit);
        samples[0]=vec4f(select(-1.,left,damaged_lamp(obj)),right,length(side.offset),length(top.offset));
        let front=loose_lip(nose+vec3f(0.,-.2,.05),hit);
        let rear=loose_lip(-nose+vec3f(0.,-.2,-.05),test_mark(-nose,5.,1.));
        samples[1]=vec4f(front.offset.yz,rear.offset.yz);
        // Rotate the same wheel a quarter turn. A fixed dent follows
        // spokes, contact flattening always faces the road.
        let metal=vec3f(.6,0.,.22);
        let a=wheel_shape(vec3f(.09,-.4,0.),vec2f(-.082,0.),.4,metal);
        let b=wheel_shape(vec3f(.09,0.,-.4),vec2f(0.,-.082),.4,metal);
        let edge=vec3f(.10,.255,0.);
        let bent=wheel_shape(edge,vec2f(0.,-.082),.4,metal);
        let loose=wheel_shape(edge,vec2f(0.),.4,metal);
        samples[1026]=vec4f(-a.point.y,-b.point.z,a.point.x,bent.point.y);
        samples[1027]=vec4f(distance(loose.point,bent.point),determinant(a.jacobian),determinant(b.jacobian),determinant(bent.jacobian));
        // Same optical radius (1 m) and impulse, distinct contact widths.
        let pole=vec4f(-1.,0.,0.,-(350.*8.+.875*.75));
        let wall=vec4f(-1.,0.,0.,-(450.*8.+.875*.75));
        let edge_p=pole.xyz+vec3f(0.,0.,.75);
        samples[4113]=vec4f(crease(pole.xyz,pole).offset.x,crease(wall.xyz,wall).offset.x,
            crease(edge_p,pole).offset.x,crease(edge_p,wall).offset.x);
        let rising=vec4f(-1.,0.,0.,-(4096.+16384.+100.*8.+.875));
        let slant=vec3f(-1.,.1625,.65);
        let away=vec3f(-1.,-.1625,.65);
        samples[4114]=vec4f(crease(slant,rising).offset.x,crease(away,rising).offset.x,
            scuff(away,rising).x,lamp_blow(slant,rising));
        // Compare the analytic slopes driving normals with position samples.
        let dz=vec3f(0.,0.,.0002);
        let q=pole.xyz+vec3f(0.,.04,.18);
        let t=slant+vec3f(0.,.043,0.);
        samples[4115]=vec4f(crease(q,pole).gradient.z,
            (crease(q+dz,pole).offset.x-crease(q-dz,pole).offset.x)/.0004,
            crease(t,rising).gradient.z,
            (crease(t+dz,rising).offset.x-crease(t-dz,rising).offset.x)/.0004);
    }
    // The extra row is deliberately not the first storage row. Each
    // strike lies beyond the footprint of all the others.
    let many=objects[2];
    if id.x<12u {
        let mark=mark_at(many,id.x);
        let point=vec3f(-1.,0.,f32(id.x)*2.);
        let surface=metal_shape(point,many);
        let shadow=crushed_position(point,many);
        samples[3077u+id.x]=vec4f(mark.z,surface.point.x-point.x,
            distance(surface.point,shadow),failed_lamp(many,point));
    }
    // Sample matching grids on the windscreen and rear window. A single
    // pixel could land between cracks even when the surrounding pane broke.
    let uv=(vec2f(vec2u(id.x%32u,id.x/32u))+.5)/32.-.5;
    let p=vec3f(1.5*uv.x,.65+.65*uv.y,-.5+.4*uv.y);
    let door=test_mark(vec3f(-1.,.10,0.),0.,1.);
    let side_p=vec3f(-.91,.53+.5*uv.y,.78*uv.x);
    let opposite=vec3f(.91,side_p.yz);
    let roof=vec4f(0.,.77,-.46,-(8192.+152.*8.+3.+.875));
    if id.x==0u {
        let dash=roof.xyz-vec3f(.39,.44,.03);
        let top=crease(roof.xyz,roof);
        samples[3076]=vec4f(top.offset.y,length(crease(dash,roof).offset),scuff(dash,roof));
    }
    let scrape=vec4f(-1.,.1,0.,-(4096.+150.*8.+.875));
    let rib=vec3f(-1.,.1+.20*uv.y,4.*uv.x);
    samples[1028u+id.x]=vec4f(pane_damage(side_p,door,.003).missing,
        pane_damage(opposite,door,.003).missing,pane_damage(p,roof,.003).missing,
        pane_damage(side_p,scrape,.003).line);
    let swatch=scuff(rib,scrape);
    samples[3089u+id.x]=vec4f(swatch,abrasions(many,side_p+vec3f(0.,-.5,22.)));
    samples[2052u+id.x]=vec4f(scuff(rib,scrape).x,scuff(rib+vec3f(2.,0.,0.),scrape).x,
        crease(rib,scrape).offset.x,lamp_blow(rib,scrape));
    let strong=pane_damage(p,hit,.003);
    let mild=pane_damage(p,test_mark(nose,4.,.6),.003);
    let back=pane_damage(vec3f(p.xy,1.5),hit,.003);
    samples[2u+id.x]=vec4f(strong.missing,mild.missing,mild.line,back.line+back.frost+back.missing);
}
"#
);

#[test]
#[ignore = "requires Metal"]
fn fracture_gpu() -> Result<(), Box<dyn std::error::Error>> {
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::METAL,
        ..Default::default()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))?;
    let pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
        label: Some("Vehicle fracture samples"),
        module: &device.create_shader_module(ShaderModuleDescriptor {
            label: None,
            source: ShaderSource::Wgsl(CHECK.into()),
        }),
        layout: None,
        entry_point: Some("inspect"),
        compilation_options: Default::default(),
        cache: None,
    });
    const SIZE: u64 = (20 + 4 * 32 * 32) * 16;
    let buffer = |usage| {
        device.create_buffer(&BufferDescriptor {
            label: None,
            size: SIZE,
            usage,
            mapped_at_creation: false,
        })
    };
    let output = buffer(BufferUsages::STORAGE | BufferUsages::COPY_SRC);
    let copy = buffer(BufferUsages::MAP_READ | BufferUsages::COPY_DST);
    use super::{InstanceData, Mat4, Vec4, Zeroable};
    use wgpu::util::DeviceExt;
    let mut marks = [Vec4::ZERO; crate::vehicle::MAX_BODY_MARKS];
    for (i, m) in marks.iter_mut().enumerate() {
        *m = Vec4::new(-1., 0., i as f32 * 2., -800.875);
    }
    let mut records = vec![InstanceData::zeroed()];
    let mut obj = InstanceData::zeroed();
    obj.model = Mat4::IDENTITY;
    obj.set_marks(marks, true, &mut records);
    records.push(obj);
    let objects = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Twelve panel impacts"),
        contents: bytemuck::cast_slice(&records),
        usage: BufferUsages::STORAGE,
    });
    let group = device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            BindGroupEntry {
                binding: 1,
                resource: objects.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 4,
                resource: output.as_entire_binding(),
            },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(16, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output, 0, &copy, 0, SIZE);
    queue.submit([encoder.finish()]);
    copy.slice(..).map_async(MapMode::Read, |r| r.unwrap());
    device.poll(PollType::Wait)?;
    let bytes = copy.slice(..).get_mapped_range();
    let rows = bytemuck::cast_slice::<u8, [f32; 4]>(&bytes);
    assert!(rows.iter().flatten().all(|v| v.is_finite()));
    let [left, right, side, top] = rows[0];
    let [fy, fz, ry, rz] = rows[1];
    let count = |i: usize| rows[2..1026].iter().filter(|v| v[i] > 0.).count();
    println!("lamp failure {left}/{right}, lip YZ {:?} m", rows[1]);
    println!(
        "glass /1024 strong holes {}, mild cracks {}, rear {}",
        count(0),
        count(2),
        count(3)
    );
    let [a, b, x, bent] = rows[1026];
    println!("wheel contacts {a}/{b}, side {x}, rim {bent} m");
    assert!((a - b).abs() < 1e-6 && (a - 0.318).abs() < 0.002);
    assert!(x > 0.09 && bent < 0.24);
    assert!(rows[1027][0] < 1e-6 && rows[1027][1..].iter().all(|v| *v > 0.));
    let holes = |i: usize| rows[1028..2052].iter().filter(|r| r[i] > 0.).count();
    for (i, &[z, dent, shadow_error, failed]) in rows[3077..3089].iter().enumerate() {
        assert_eq!(z, i as f32 * 2.);
        assert!(dent > 0.12 && dent < 0.42 && shadow_error < 1e-6 && failed > 0.99);
    }
    let [pole, wall, pole_edge, wall_edge] = rows[4113];
    let [score, opposite, paint, lamp] = rows[4114];
    let [dp, dp_sample, ds, ds_sample] = rows[4115];
    println!(
        "R14 pole/wall depth {pole}/{wall}, at 75 cm {pole_edge}/{wall_edge}, tilted score {score}, slopes {dp}/{dp_sample} and {ds}/{ds_sample}"
    );
    assert!(pole > wall * 1.5 && wall > 0.10 && pole_edge == 0. && wall_edge > 0.03);
    assert!(score > 0.007 && [opposite, paint, lamp] == [0.; 3]);
    assert!((dp - dp_sample).abs() < 0.005 && (ds - ds_sample).abs() < 0.005);
    let paint_grid = &rows[3089..4113];
    let primer = paint_grid
        .iter()
        .filter(|v| v[0] > 0.55 && v[1] < 0.20)
        .count();
    let steel = paint_grid.iter().filter(|v| v[1] > 0.55).count();
    let last = paint_grid.iter().filter(|v| v[2] > 0.55).count();
    println!(
        "12/12 folds and shadow positions, primer {primer}, exposed steel {steel}, last mark wear {last}"
    );
    assert!(primer > 10 && steel > 5 && last > 1);
    assert!(paint_grid.iter().all(|v| v[0] >= v[1] && v[2] >= v[3]));
    let [roof, dash, paint, streak] = rows[3076];
    assert!((-0.18..-0.08).contains(&roof));
    assert_eq!([dash, paint, streak], [0.; 3]);
    let scratched = rows[2052..3076].iter().filter(|r| r[0] > 0.35).count();
    println!(
        "door holes {}, opposite {}, roof holes {}, scraped {scratched}",
        holes(0),
        holes(1),
        holes(2)
    );
    assert!(holes(0) > 20 && holes(2) > 0 && holes(1) == 0 && holes(3) == 0);
    assert!((10..800).contains(&scratched));
    assert!(
        rows[2052..3076]
            .iter()
            .all(|r| r[1] == 0. && r[3] == 0. && (0. ..=0.035).contains(&r[2]))
    );
    assert!(rows[2052..3076].iter().any(|r| r[2] > 0.03));
    assert!(left > 0.99 && right == 0.);
    assert!(side == 0. && top == 0.);
    assert!(fy < -0.05 && ry < -0.05 && fz < 0. && rz > 0.);
    assert!((1..1024).contains(&count(0)));
    assert!(count(1) == 0 && count(2) > 0 && count(3) == 0);
    Ok(())
}
