// SPDX-License-Identifier: MPL-2.0
@group(0) @binding(0) var atlas: texture_2d<f32>;

struct Quad {
    @builtin(position) pos: vec4f,
    @location(0) rect: vec4f,
    @location(1) clip: vec4f,
    @location(2) color: vec4f,
    @location(3) params: vec4f,
    @location(4) screen: vec2f,
}

@vertex fn vertex(@builtin(vertex_index) i:u32, @location(0) rect:vec4f,
    @location(1) clip:vec4f, @location(2) color:vec4f,
    @location(3) params:vec4f, @location(4) screen:vec2f) -> Quad {
    let corners = array(vec2f(0,0),vec2f(1,0),vec2f(0,1),vec2f(0,1),vec2f(1,0),vec2f(1,1));
    let pad = select(0., 1. + 3.*params.y, params.w == 0.);
    let p = rect.xy - pad + corners[i]*(rect.zw + 2.*pad);
    return Quad(vec4f(p/screen*vec2f(2,-2)+vec2f(-1,1),0,1), rect,clip,color,params,screen);
}

fn hash(p:vec2f)->f32 {
    let v=fract(vec3f(p.xyx)*vec3f(0.1031,0.1030,0.0973));
    let k=v+dot(v,v.yzx+33.33);
    return fract((k.x+k.y)*k.z);
}
fn noise(p:vec2f)->f32 {
    let i=floor(p);
    let f=smoothstep(vec2f(0.),vec2f(1.),fract(p));
    return mix(mix(hash(i),hash(i+vec2f(1,0)),f.x),
               mix(hash(i+vec2f(0,1)),hash(i+vec2f(1,1)),f.x),f.y)-0.5;
}

// A shallow crease between neighbouring leather grains, lit from the upper left.
fn leather(xy:vec2f, uv:vec2f, scale:f32)->f32 {
    let warp = vec2f(noise(xy*0.095), noise(xy*0.12+5.7));
    let cell = xy*vec2f(0.235,0.29) + warp*0.48;
    let base = floor(cell);
    let pos = fract(cell);
    var first = 8.;
    var second = 8.;
    var slope = 0.;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let offset = vec2f(f32(i),f32(j));
            let id = base+offset;
            let seed = vec2f(hash(id),hash(id+vec2f(41.8,3.9)));
            let delta = offset+0.1+seed*0.8-pos;
            let d = dot(delta,delta);
            if d < first {
                second = first;
                first = d;
                slope = dot(delta,vec2f(0.55,0.83));
            } else {
                second = min(second,d);
            }
        }
    }
    let seam = 1.-smoothstep(0.,0.12+0.13/scale,second-first);
    let grain = 0.044*slope - 0.036*seam + 0.024*noise(xy*0.77);
    let light = uv-vec2f(0.32,0.22);
    return grain + 0.020*noise(xy*0.025) + 0.026*noise(xy*0.006)
        + 0.033 - 0.085*dot(light,light);
}

@fragment fn fragment(q:Quad) -> @location(0) vec4f {
    let p = q.pos.xy;
    if any(p < q.clip.xy) || any(p >= q.clip.zw) { discard; }
    let local = p - q.rect.xy;
    var rgb = q.color.rgb;
    var a = q.color.a;
    if q.params.w == 1. {
        a *= textureLoad(atlas, vec2i(floor(local)+q.params.xy),0).r;
    } else if q.params.w == 2. {
        // Grain is anchored to logical coordinates, independent of the window size.
        let xy=p/q.params.x;
        let v=xy.y+13.*noise(xy*vec2f(0.003,0.008))+1.7*noise(xy*vec2f(0.016,0.03));
        let g=vec2f(xy.x,v);
        let oak=0.055*noise(g*vec2f(0.004,0.08))+0.082*noise(g*vec2f(0.015,0.48))
            +0.045*noise(g*vec2f(0.044,0.91))+0.024*(hash(p)-0.5);
        rgb+=oak*vec3f(0.64,0.8,0.88)+0.035*(0.7-p.y/q.screen.y);
    } else if q.params.w == 4. {
        rgb+=leather(p/q.params.x,p/q.screen,q.params.x);
    } else if q.params.w == 0. {
        let h = q.rect.zw*0.5;
        let d = abs(local-h) - h + q.params.x;
        let dist = length(max(d,vec2f(0))) + min(max(d.x,d.y),0.) - q.params.x;
        let blur = q.params.y;
        if blur > 0. {
            a *= 1.-smoothstep(-2.*blur,2.*blur,dist);
        } else {
            a *= clamp(0.5-dist,0.,1.);
        }
    }
    if SRGB_TARGET { rgb = pow((rgb+0.055)/1.055,vec3f(2.4)); }
    return vec4f(rgb*a,a);
}
