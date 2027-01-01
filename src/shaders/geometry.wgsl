struct Instance {
    model: mat4x4<f32>,
    previous: mat4x4<f32>,
    tint: vec4f, // W is signed plant height. Zero selects rigid geometry.
    params: vec4f,
    wind: vec4f, // bend, phase and amplitude. Negative W selects rigid impact marks.
    previous_wind: vec4f,
};
struct Material {
    color: vec4f,
    emissive: vec4f,
    pbr: vec4f,
    coat:vec4f,
    optics:vec4f, // transmission, thickness, index of refraction, normal scale
    absorption:vec4f, // Beer coefficients, has optical texture

};
@group(0) @binding(1) var<storage,read> objects: array<Instance>;
@group(1) @binding(0) var<uniform> mat: Material;
@group(1) @binding(1) var textures: sampler;
@group(1) @binding(2) var base_tex: texture_2d<f32>;
@group(1) @binding(3) var mr_tex: texture_2d<f32>;
@group(1) @binding(4) var normal_tex: texture_2d<f32>;
@group(1) @binding(5) var emissive_tex: texture_2d<f32>;
@group(1) @binding(6) var ao_tex: texture_2d<f32>;
@group(1) @binding(7) var<storage,read> charts:array<u32>;

struct Vertex {
    @location(0) pos:vec3f, @location(1) normal:vec3f,
    @location(2) uv:vec2f, @location(3) tangent:vec4f,
    @location(4) color:vec4f,
};
struct Raster {
    @builtin(position) pos:vec4f,
    @location(0) world:vec3f, @location(1) normal:vec3f,
    @location(2) uv:vec2f, @location(3) tangent:vec4f,
    @location(4) prev:vec3f,
    @location(5) @interpolate(flat) instance:u32,
    @location(6) color:vec4f,
    @location(7) chart:vec2f,
};
// Height-dependent rotation about the shared root. Branch movement grows
// away from the trunk. Use rest coordinates so seams and masked tips agree
// in all views, including the position-only shadow stream.
fn plant_tilt(p:vec3f,height:f32,wind:vec4f)->vec2f {
    let q=p/abs(height);
    let h=saturate(q.y);
    let tree=height>0.;
    let bend=select(smoothstep(.02,.78,h),h,tree);
    let branch=saturate(length(q.xz)*7.)*smoothstep(.04,.32,h);
    let flex=select(bend,branch,tree);
    let f=select(1.,4.,tree);
    let phase=f*vec2f(dot(q,vec3f(5.,-3.,4.)),dot(q,vec3f(-3.,6.,5.)));
    return wind.xy*bend+wind.w*flex*sin(phase-wind.z);
}

// Small-angle rotation through second order also shortens the vertical
// projection as a stem bends, keeping the length of a blade nearly fixed.
fn tilt_vector(p:vec3f,a:vec2f)->vec3f {
    let d=dot(a,p.xz);
    let horizontal=p.xz+a*(p.y-.5*d);
    return vec3f(horizontal.x,p.y-d-.5*p.y*dot(a,a),horizontal.y);
}

fn wind_position(p:vec3f,height:f32,wind:vec4f)->vec3f {
    if height==0. {return p;}
    return tilt_vector(p,plant_tilt(p,height,wind));
}

// The lake uses the exact same pose, but needs no motion history.
fn surface_vertex(v:Vertex,index:u32,obj:Instance) -> Raster {
    var position=v.pos;
    var normal=v.normal;
    var tangent=v.tangent.xyz;
    if USE_DENTS && obj.wind.w<0. {
        let bent=crushed_frame(v,obj);
        position=bent.point;
        normal=bent.normal;
        tangent=bent.tangent;
    } else if obj.tint.w!=0. {
        let tilt=plant_tilt(v.pos,obj.tint.w,obj.wind);
        position=tilt_vector(v.pos,tilt);
        normal=tilt_vector(normal,tilt);
        tangent=tilt_vector(tangent,tilt);
    }
    let world=obj.model*vec4f(position,1.);
    let m=mat3x3f(obj.model[0].xyz,obj.model[1].xyz,obj.model[2].xyz);
    let inv_scale=1./max(vec3f(dot(m[0],m[0]),dot(m[1],m[1]),dot(m[2],m[2])),vec3f(.000001));
    var o:Raster;
    o.pos=frame.clip*world;
    o.world=world.xyz;
    o.prev=position;
    o.normal=normalize(m*(normal*inv_scale));
    o.uv=v.uv;
    o.tangent=vec4f(normalize(m*tangent),v.tangent.w);
    o.instance=index;
    o.color=v.color;
    return o;
}
fn rigid_vertex(v:Vertex,index:u32,obj:Instance,id:u32)->Raster {
    var o=surface_vertex(v,index,obj);
    if obj.params.w==2. {o.chart=unpack2x16unorm(charts[id]);}
    return o;
}
@vertex fn vertex(v:Vertex,@builtin(instance_index) index:u32,@builtin(vertex_index) id:u32) -> Raster {
    let obj=objects[index];
    var o=rigid_vertex(v,index,obj,id);
    var previous=o.prev;
    if obj.tint.w!=0. { previous=wind_position(v.pos,obj.tint.w,obj.previous_wind); }
    // First impact: the previous mesh was still straight. Later its folds
    // follow the part even while spinning. Restore the implicit affine W.
    if USE_DENTS && obj.wind.w<0. {
        if obj.previous[3].w<=0. { previous=v.pos; }
        else if obj.wind.w==-1. {
            let contact_vec=vec2f(obj.previous[1].w,obj.previous[2].w);
            if any(contact_vec!=obj.wind.xy) {
                let scale=axis_scale(obj.model);
                previous=wheel_shape(v.pos*scale,contact_vec,obj.wind.z,obj.previous_wind.xyz).point/scale;
            }
        }
        else if obj.previous[1].w!=obj.previous[2].w {
            let scale=axis_scale(obj.model);
            previous+=lip_motion(v.pos*scale,obj).offset*(obj.previous[2].w-obj.previous[1].w)/scale;
        }
    }
    let old_world=obj.previous*vec4f(previous,1.);
    o.prev=(frame.previous_clip*vec4f(old_world.xyz,1.)).xyw;
    return o;
}
@vertex fn posed_vertex(v:Vertex, @location(5) last:vec3f, @builtin(instance_index) index:u32) -> Raster {
    let obj=objects[index];
    var o=surface_vertex(v,index,obj);
    var prior=last;
    if USE_DENTS && obj.wind.w<0. && obj.previous[3].w>0. {
        prior=crushed_position(last,obj);
    }
    // The last row may contain a mark-block index even on a skinned GLB.
    let old_world=obj.previous*vec4f(prior,1.);
    o.prev=(frame.previous_clip*vec4f(old_world.xyz,1.)).xyw;
    return o;
}
fn shadow_position(pos:vec3f,index:u32)->vec4f {
    let obj=objects[index];
    if USE_DENTS && obj.wind.w<0. {
        return frame.clip*obj.model*vec4f(crushed_position(pos,obj),1.);
    }
    return frame.clip*obj.model*vec4f(wind_position(pos,obj.tint.w,obj.wind),1.);
}
@vertex fn depth_vertex(@location(0) pos:vec3f,@builtin(instance_index) index:u32) -> @builtin(position) vec4f {
    return shadow_position(pos,index);
}
struct ShadowVertex {
    @builtin(position) pos:vec4f,
    @location(0) uv:vec2f,
    @location(1) alpha:f32,
};
@vertex fn shadow_vertex(@location(0) pos:vec3f, @location(2) uv:vec2f,
                          @location(4) color:vec4f, @builtin(instance_index) index:u32) -> ShadowVertex {
    var o:ShadowVertex;
    o.pos=shadow_position(pos,index);
    o.uv=uv;
    o.alpha=color.a;
    return o;
}
@fragment fn shadow_mask(v:ShadowVertex) {
    if textureSample(base_tex,textures,v.uv).a*mat.color.a*v.alpha < mat.pbr.z {discard;}
}

// White vertex colors, unit material opacity. Binding 2 is the exact
// filtered alpha chain in R8Unorm. No vertex color interpolation needed.
struct LeafShadow {
    @builtin(position) pos:vec4f,
    @location(0) uv:vec2f,
};
@vertex fn leaf_shadow_vertex(@location(0) pos:vec3f,@location(2) uv:vec2f,
                              @builtin(instance_index) index:u32) -> LeafShadow {
    return LeafShadow(shadow_position(pos,index),uv);
}
@fragment fn leaf_shadow_mask(v:LeafShadow) {
    if textureSample(base_tex,textures,v.uv).r < mat.pbr.z {discard;}
}

fn base_color(uv:vec2f, color:vec4f)->vec4f {
    return textureSample(base_tex,textures,uv)*mat.color*color;
}

fn hash(p:vec2f) -> f32 {
    var a=fract(p.xyx*.1031);
    a+=dot(a,a.yzx+33.33);
    return fract((a.x+a.y)*a.z);
}
fn noise(p:vec2f) -> f32 {
    let i=floor(p);
    let f=fract(p);
    let w=f*f*(3.-2.*f);
    return mix(mix(hash(i),hash(i+vec2f(1.,0.)),w.x),
        mix(hash(i+vec2f(0.,1.)),hash(i+1.),w.x),w.y);
}
struct GBuffer {
    @location(0) base:vec4f,
    @location(1) normal:vec4f,
    @location(2) emissive:vec4f,
    @location(3) velocity:vec2f,
    @location(4) coat:vec2f,
};
// Approximate unresolved normal variation over the pixel footprint.
// Evaluate derivatives before any alpha or back-face discard.
fn gradient_variance(x:vec3f,y:vec3f) -> f32 {
    return (dot(x,x)+dot(y,y))/12.;
}
fn normal_variance(n:vec3f) -> f32 {
    return gradient_variance(dpdx(n),dpdy(n));
}
fn filtered_roughness(r:f32,variance:f32) -> f32 {
    // In this GGX model the squared width is perceptual roughness^4.
    let a=r*r;
    return min(1.,sqrt(sqrt(a*a+min(variance,.008))));
}
// Negative mat.emissive.w selects KHR_materials_diffuse_transmission.
// RGB and alpha have already been combined without mixing their transfers.
struct DiffuseLayer {
    front:vec3f,
    back:vec3f,
    path:f32,
    fraction:f32,
};
fn diffuse_layer(uv:vec2f,dx:vec2f,dy:vec2f,instance:u32,n:vec3f,
                 thickness:f32,base:vec3f,metal:f32) -> DiffuseLayer {
    let image=textureSampleGrad(emissive_tex,textures,uv,dx,dy);
    let amount=saturate(-mat.emissive.w*image.a);
    let color=mat.emissive.rgb*image.rgb*amount;
    // glTF node scale is baked at import. Convert the remaining instance
    // scale along the geometric normal, independent of normal mapping.
    let m=objects[instance].model;
    let scale=length(transpose(mat3x3f(m[0].xyz,m[1].xyz,m[2].xyz))*n);
    let path=mat.optics.y*thickness*scale;
    let tau=mat.absorption.rgb*path;
    let a=mat.coat.y;
    if a>0. && path>0. && metal==0. && mat.optics.x==0. {
        // Lab feature only. Two counter-propagating fluxes in a homogeneous
        // dielectric slab. Use decaying exponentials even at large depth.
        let q=sqrt(1.-a);
        let e=exp(-q*tau);
        let delta=1.-e*e;
        let denom=q*(1.+e*e)+(1.-.5*a)*delta;
        let transmitted=2.*q*e/denom;
        let bounce=(.5*a)*delta/denom;
        return DiffuseLayer(base*(1.-amount)+color*bounce,color*transmitted,path,0.);
    }
    return DiffuseLayer(base,color*exp(-tau),path,amount);
}

fn material(v:Raster,front:bool,base:vec4f,dx:vec2f,dy:vec2f,curvature:f32) -> GBuffer {
    let mr=textureSampleGrad(mr_tex,textures,v.uv,dx,dy);
    var emissive=mat.emissive.rgb;
    if mat.emissive.w==1. {emissive*=textureSampleGrad(emissive_tex,textures,v.uv,dx,dy).rgb;}
    var aux=vec4f(1.);
    if mat.coat.w>0. {aux=textureSampleGrad(ao_tex,textures,v.uv,dx,dy);}
    let ao=select(aux.r,mr.r,mat.coat.z>0.);
    let n=normalize(v.normal);
    var normal=n;
    var variance=curvature;
    if mat.optics.w!=0. {
        let nt=textureSampleGrad(normal_tex,textures,v.uv,dx,dy).xyz*2.-1.;
        // Linear normal-map mips shorten the mean vector. Ignore small
        // length errors due to the 8-bit representation of a unit vector.
        variance+=.12*max(0.,.985-dot(nt,nt))*mat.optics.w*mat.optics.w;
        let t=normalize(v.tangent.xyz-n*dot(v.tangent.xyz,n));
        normal=normalize(mat3x3f(t,cross(n,t)*v.tangent.w,n)*vec3f(nt.xy*mat.optics.w,nt.z));
    }
    if !front && mat.pbr.w>0. {normal=-normal;}
    let params=objects[v.instance].params;
    // Chassis lamps scale the authored linear emission, including its map.
    if params.z<=-2. {emissive *= -params.z-2.;}
    var metal=mr.b*mat.pbr.x*params.x;
    var rough=mr.g*mat.pbr.y*params.y;
    var albedo=base.rgb*objects[v.instance].tint.rgb;
    var finish=1.;
    if USE_DENTS && objects[v.instance].wind.w<0. {
        let obj=objects[v.instance];
        let local=impact_local(obj,v.world);
        let painted=obj.wind.w != -1. && mat.optics.x<=0.
                    && !damaged_lamp(obj) && !damaged_pane(obj);
        let sheet=smoothstep(.09,.46,max(metal,mat.coat.x*mr.a));
        var wear=vec2f(0.);
        if !painted || sheet>0. {wear=abrasions(obj,local);}
        if wear.x>0. && painted {
            // A deep scratch first removes the clear coat and colour,
            // then cuts the porous undercoat to reveal reflective steel.
            // Use the imported PBR masks to spare fabric and rubber.
            let stripped=wear.x*sheet;
            let steel=wear.y*sheet;
            let primer=stripped-steel;
            finish=1.-stripped;
            albedo=albedo*finish+vec3f(.063,.068,.075)*primer
                   +vec3f(.53,.55,.58)*steel;
            metal=metal*finish+.035*primer+.96*steel;
            rough=rough*finish+.78*primer+.295*steel;
            emissive*=finish;
        } else if wear.x>0. {
            // The mounted rim and optics use their own abrasion masks.
            finish=1.-wear.x;
            rough=mix(rough,.79,wear.x);
            if mat.optics.x>0. {
                albedo=mix(albedo,vec3f(.46,.53,.57),wear.y*.75);
            } else {
                let primer=albedo*.04+vec3f(.036,.033,.029);
                let shine=wear.y*smoothstep(.055,.35,metal+dot(albedo,vec3f(.33)));
                albedo=mix(mix(albedo,primer,wear.x),vec3f(.28,.26,.23),shine);
                metal=mix(metal,.14,wear.x);
                metal=mix(metal,.82,shine);
                rough=mix(rough,.41,shine);
                emissive*=finish;
            }
        }
        if damaged_lamp(obj) {
            let loss=failed_lamp(obj,local);
            var shard=Fracture();
            if mat.optics.x<=0. {shard=lens_damage(obj,local,loss,.001);}
            emissive*=1.-loss;
            finish*=1.-loss;
            albedo=mix(albedo,vec3f(.022,.025,.031),loss*.96);
            albedo+=vec3f(.28,.34,.38)*(shard.line+.12*shard.frost);
            metal=mix(metal,.21,loss);
            rough=mix(rough,.68,loss);
        }
    }
    var edge_haze=0.;
    if params.z>0.5 {
        // Ground UVs span one unit across the plane. Convert their existing
        // gradients to metres, including foreshortening at grazing angles.
        let m=objects[v.instance].model;
        let p=v.world.xz-m[3].xz;
        let axes=mat2x2f(m[0].xz,m[2].xz);
        let footprint=max(length(axes*dx),length(axes*dy));
        // Attenuate each band as the pixel spans multiple noise cells.
        // Thresholded flecks have sharper edges than the underlying noise.
        let span=max(vec4f(0.),footprint*vec4f(105.,86.,60.,24.)-.7);
        let weight=inverseSqrt(1.+.55*span*span);
        let grain=noise(p*105.)-.5;
        let mottle=(noise(p*1.6)-.5)*.5+(noise(p*6.)-.5)*.28+(noise(p*24.)-.5)*.22*weight.w;
        let speckle=noise(p*43.);
        let aggregate=mix(.075,smoothstep(.72,.93,speckle),weight.z);
        albedo*=1.+.44*mottle+grain*.41*weight.x-.27*aggregate;
        normal=normalize(n+vec3f(grain*weight.x,0.,(noise(p*86.)-.5)*weight.y)*.235);
        rough+=.14*mottle;

        // On broad, finite ground planes round the transition across both
        // axes. The shape of the band follows a rotated or scaled plane.
        let extent=vec2f(length(axes[0]),length(axes[1]));
        let margin=(.5-abs(v.uv-.5))*extent;
        let inside=smoothstep(vec2f(2.),vec2f(72.),margin);
        edge_haze=smoothstep(90.,180.,min(extent.x,extent.y))*(1.-inside.x*inside.y);
    }
    // Damp mineral surfaces just above the actual water line. Leave plants
    // and distant, unrelated ground at the same elevation untouched.
    if frame.sea.z>0. && mat.pbr.z<0. && metal<.1 && v.world.y-frame.lake.y<1.2 {
        let coast=shore_at(v.world.xz);
        let cover=coast.x+frame.lake.y-v.world.y;
        let wash=coast.y*(1.-smoothstep(.018,.17,abs(cover)));
        // The film drains quickly, while damp sand stays dark for longer.
        let wet=smoothstep(.12,1.,wash);
        let film=smoothstep(.76,1.,wash);
        albedo*=1.-.42*wet;
        rough=mix(rough,min(.19,rough),.47*wet+.53*film);
        normal=normalize(mix(normal,n,film*.6));
    } else if any(frame.lake_axes!=vec4f(0.)) && mat.pbr.z<0. && metal<.1 {
        let height=v.world.y-water_level(v.world.xz);
        if height>-.06 && height<.24 && inside_lake(v.world) {
            let rim=.065+.135*noise((v.world.xz+frame.phase.xz)*5.3+(v.world.y+frame.phase.y));
            let wet=(1.-smoothstep(.008,rim,height))*smoothstep(-.06,-.003,height);
            albedo*=1.-.38*wet;
            rough=mix(rough,min(.25,rough),wet*.88);
        }
    }
    var g:GBuffer;
    g.base=vec4f(albedo,metal);
    g.normal=vec4f(normal,filtered_roughness(clamp(rough,.048,1.),variance));
    // Alpha in the two linear maps carries the glTF clearcoat masks.
    let coat=mat.coat.xy*vec2f(mr.a*finish,aux.a);
    g.coat=select(vec2f(0.),vec2f(coat.x,filtered_roughness(coat.y,variance)),coat.x>0.);
    // The high end of the coat roughness channel is unused if factor=0.
    // Reserve that combination for thin, alpha-tested foliage.
    if mat.emissive.w>=0. && mat.optics.x==0. && mat.pbr.z>=0. && mat.pbr.w>0. && mat.coat.x==0. && metal<.02 {
        g.coat.y=1.;
        // Thin alpha-tested leaves have unresolved normal variation.
        g.normal.w=max(g.normal.w,.62);
    }
    // Procedural stone always has unit material occlusion. The unused
    // [1,2] range of its half-float alpha carries the horizon weight.
    g.emissive=vec4f(emissive,ao+edge_haze);
    if mat.emissive.w>1. && params.w==2. {
        // Linear irradiance divided by pi. With an unscaled sRGB read
        // on mip zero, charts cannot bleed across UV islands at distance.
        let field=textureSampleLevel(emissive_tex,textures,v.chart,0.);
        // The optional linear alpha channel is a divisor for HDR texels.
        // RGB-only maps sample alpha one and preserve their original scale.
        let incoming=field.rgb*((mat.emissive.w-1.)/max(field.a,1./255.));
        g.emissive=vec4f(incoming,3.+ao);
    }
    if mat.emissive.w<0. {
        let layer=diffuse_layer(v.uv,dx,dy,v.instance,n,aux.b,albedo,metal);
        g.base=vec4f(layer.front,metal);
        // Preserve a strictly negative tag for zero thickness in RGBA16F.
        // Coat RG holds the diffuse split and occlusion for this variant.
        g.emissive=vec4f(layer.back,-(.0009765625+min(layer.path,65504.)));
        g.coat=vec2f(layer.fraction,ao);
    }
    let previous_uv=v.prev.xy/max(v.prev.z,.001)*vec2f(.5,-.5)+.5;
    g.velocity=v.pos.xy*frame.viewport.xy-previous_uv;
    return g;
}
@fragment fn geometry(v:Raster,@builtin(front_facing) front:bool) -> GBuffer {
    let base=base_color(v.uv,v.color);
    return material(v,front,base,dpdx(v.uv),dpdy(v.uv),normal_variance(v.normal));
}
@fragment fn masked_geometry(v:Raster,@builtin(front_facing) front:bool) -> GBuffer {
    let dx=dpdx(v.uv);
    let dy=dpdy(v.uv);
    let curvature=normal_variance(v.normal);
    let base=base_color(v.uv,v.color);
    if base.a<mat.pbr.z {discard;}
    return material(v,front,base,dx,dy,curvature);
}

// Only for white vertex colors and a unit material alpha. Keep gradients
// uniform across the quad, but delay tint and variance until after the test.
fn leaf_material(v:Raster,front:bool,clip_underwater:bool) -> GBuffer {
    let dx=dpdx(v.uv);
    let dy=dpdy(v.uv);
    let nx=dpdx(v.normal);
    let ny=dpdy(v.normal);
    let texel=textureSample(base_tex,textures,v.uv);
    if texel.a<mat.pbr.z || (clip_underwater && v.world.y<frame.lake.y) {discard;}
    let curvature=gradient_variance(nx,ny);
    return material(v,front,texel*mat.color,dx,dy,curvature);
}
@fragment fn leaf_geometry(v:Raster,@builtin(front_facing) front:bool) -> GBuffer {
    return leaf_material(v,front,false);
}

// Only the far boundary of a closed medium can be an exit surface.
@fragment fn exit_surface(v:Raster,@builtin(front_facing) front:bool)->@location(0) vec4f {
    let alpha=base_color(v.uv,v.color).a;
    if front || mat.optics.y<=0. || mat.optics.x<=0. || alpha<mat.pbr.z {discard;}
    let obj=objects[v.instance];
    if damaged_pane(obj) && broken_pane(obj,v.world,.001).missing>0. {discard;}
    return vec4f(normalize(v.normal),1./v.pos.w);
}
