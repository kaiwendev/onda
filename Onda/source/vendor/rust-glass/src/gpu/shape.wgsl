// Everything that is not glass: fills, strokes, shadows, text, icons, images.

struct Shape {
    rect: vec4f,
    uv: vec4f,          // texture coords, or gradient direction in xy
    color: vec4f,
    color2: vec4f,
    radius: vec2f,
    stroke: f32,
    soft: f32,
    clip: vec4f,
    kind: u32,
    mask: u32,
    power: f32,
    pad: f32,
};

@group(0) @binding(3) var<storage, read> shapes: array<Shape>;
@group(1) @binding(0) var glyphs: texture_2d<f32>;
@group(1) @binding(1) var sprites: texture_2d<f32>;
@group(2) @binding(0) var image: texture_2d<f32>;

const RRECT: u32 = 0u;
const GLYPH: u32 = 1u;
const SPRITE: u32 = 2u;
const IMAGE: u32 = 3u;
const ARC: u32 = 4u;
const LINE: u32 = 5u;
// The inside of glass drawn at half resolution: premultiplied, scaled up.
const HALF: u32 = 6u;
const NV12: u32 = 7u;
const WAVES: u32 = 8u;
// A picture that is turned by its pad and stands in space: color2 is tilt, tilt, shine and melt.
const POSED: u32 = 9u;

fn noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    let h = fract(sin(vec4f(dot(i, vec2f(12.7, 31.1)), dot(i + vec2f(1.0, 0.0), vec2f(12.7, 31.1)),
        dot(i + vec2f(0.0, 1.0), vec2f(12.7, 31.1)), dot(i + 1.0, vec2f(12.7, 31.1)))) * 437.58);
    return mix(mix(h.x, h.y, u.x), mix(h.z, h.w, u.x), u.y);
}

// Same palette and resting curves as the software wallpaper. Only the
// wave geometry and the position of the highlights change over time.
fn waves(uv: vec2f, dark: f32, m: vec4f, pixel: vec2f) -> vec3f {
    let a = mix(vec3f(228,246,255), vec3f(11,22,51), dark);
    let b = mix(vec3f(202,192,255), vec3f(33,24,88), dark);
    let c = mix(vec3f(100,155,255), vec3f(24,77,157), dark);
    let d = mix(vec3f(236,255,255), vec3f(113,217,255), dark);
    let e = mix(vec3f(131,117,248), vec3f(117,93,250), dark);
    let f = mix(vec3f(190,234,255), vec3f(8,15,40), dark);
    let x = uv.x - 0.5;
    let t = vec4f(0,1,2,3);
    let glow = (uv - vec2f(0.12 + 0.065*m.y, 0.52 + 0.045*m.w)) * vec2f(3., 2.44949);
    var col = mix(mix(a, b, dot(uv,vec2f(0.68,0.32))), c, exp(-dot(glow,glow))*0.9);
    let bend = sin(x*4.6 + t*1.6 + m*0.25);
    let v = uv.y - (0.34 + 0.15*t + bend*(0.13 + 0.012*m.wxyz)
        - x*(0.16 + t*0.04) + 0.013*m.zwxy);
    let light = 0.5 + 0.5*cos(x*6.0 + t*2.0 + m.yzwx*0.56);
    let shine = light*light;
    let edge = array<vec3f,4>(d,d,e,d);
    let base = array<vec3f,4>(c,e,f,c);
    let rim = exp(-abs(v)*45.) * (0.08 + 0.32*shine);
    let silk = exp(-max(v,vec4f(0.))*9.) * (0.12 + 0.5*shine);
    let cover = clamp(v*G.size.y + 0.5, vec4f(0.), vec4f(1.)) * (0.26 + 0.15*t);
    for (var i = 0; i < 4; i++) {
        col = mix(col, mix(base[i], edge[i], silk[i]), cover[i]);
        col = mix(col, edge[i], rim[i]);
    }
    // Screen-space dither keeps long gradients smooth without temporal noise.
    let noise = fract(52.982 * fract(dot(pixel, vec2f(0.06711056, 0.00583715)))) - 0.5;
    return (col + noise) / 255.;
}

struct VOut {
    @builtin(position) pos: vec4f,
    @location(0) p: vec2f,
    @location(1) t: vec2f,
    @location(2) @interpolate(flat) i: u32,
    // Where it is on the screen, times its depth, and the depth.
    @location(3) q: vec3f,
};

@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> VOut {
    let s = shapes[ii];
    let c = quad_corner(vi);
    var lo = s.rect.xy;
    var hi = s.rect.zw;
    if (s.kind == LINE) {
        let r = s.stroke + 1.0;
        lo = min(s.rect.xy, s.rect.zw) - r;
        hi = max(s.rect.xy, s.rect.zw) + r;
    } else if (s.kind == RRECT || s.kind == ARC) {
        let e = s.soft * 2.5 + 1.0;
        lo -= e;
        hi += e;
    } else if (s.kind == POSED) {
        // Room for a smooth edge, which is no longer on the pixels.
        lo -= 1.5;
        hi += 1.5;
    }
    var o: VOut;
    o.p = mix(lo, hi, c);
    // A glyph leans by its power and is turned by its pad, both around its middle.
    if ((s.kind == GLYPH || s.kind == SPRITE) && (s.pad != 0.0 || s.power != 0.0)) {
        let mid = (lo + hi) * 0.5;
        var d = o.p - mid;
        d.x -= s.power * d.y;
        o.p = mid + vec2f(d.x * cos(s.pad) - d.y * sin(s.pad), d.x * sin(s.pad) + d.y * cos(s.pad));
    }
    o.t = mix(s.uv.xy, s.uv.zw, c);
    o.pos = to_ndc(o.p);
    o.q = vec3f(o.p, 1.0);
    o.i = ii;
    if (s.kind == POSED) {
        o.t = mix(s.uv.xy, s.uv.zw, (o.p - s.rect.xy) / max(s.rect.zw - s.rect.xy, vec2f(1.0)));
        let mid = (lo + hi) * 0.5;
        let d = o.p - mid;
        let flat_ = vec2f(d.x * cos(s.pad) - d.y * sin(s.pad), d.x * sin(s.pad) + d.y * cos(s.pad));
        let a = s.color2.x;
        let b = s.color2.y;
        let away = flat_.x * sin(a);
        let at = vec2f(flat_.x * cos(a), flat_.y * cos(b) - away * sin(b));
        let depth = flat_.y * sin(b) + away * cos(b);
        let w = 1.0 + depth / (max(hi.x - lo.x, hi.y - lo.y) * 2.6);
        let on = mid + at / w;
        o.pos = to_ndc(on) * w;
        o.q = vec3f(on * w, w);
    }
    return o;
}

@fragment
fn fs(in: VOut) -> @location(0) vec4f {
    let s = shapes[in.i];
    let p = in.p;
    let on = in.q.xy / in.q.z;
    var cov = 1.0;
    var color = s.color;
    let center = (s.rect.xy + s.rect.zw) * 0.5;
    let half = (s.rect.zw - s.rect.xy) * 0.5;

    if (s.kind == WAVES) {
        let rgb = waves(in.t, s.color.r, s.color2, p);
        return vec4f(rgb, 1.) * s.color.a * clip_coverage(s.clip, p) * mask_coverage(s.mask, p);
    }
    if (s.kind == NV12) {
        // The aligned Y plane is followed by interleaved CbCr at half resolution.
        // Clamp to visible texel centres so the driver padding cannot bleed in.
        let dims = textureDimensions(image);
        let xy = clamp(in.t, vec2f(0.5), s.uv.zw - 0.5);
        // Full-range BT.709, matching the native video processor.
        let y = textureSampleLevel(image, samp, xy / vec2f(dims), 0.0).r;
        let uv = vec2i(i32(xy.x * 0.5)*2, i32(dims.y / 3u * 2u) + i32(xy.y * 0.5));
        let u = textureLoad(image, uv, 0).r - 128.0/255.0;
        let v = textureLoad(image, uv + vec2i(1,0), 0).r - 128.0/255.0;
        let rgb = clamp(vec3f(y + 1.5748*v, y - 0.187324*u - 0.468124*v, y + 1.8556*u), vec3f(0.), vec3f(1.));
        return vec4f(rgb, 1.) * s.color.a * clip_coverage(s.clip, p) * mask_coverage(s.mask, p);
    }
    if (s.kind == HALF) {
        let t = textureSampleLevel(image, samp, in.t, 0.0);
        return t * clip_coverage(s.clip, p) * mask_coverage(s.mask, p);
    }
    if (s.kind == GLYPH) {
        cov = textureSampleLevel(glyphs, samp, in.t, 0.0).r;
        if (s.radius.y > 0.0) {
            let edge = s.radius.x;
            let amount = smoothstep(edge - s.radius.y, edge + s.radius.y, p.x);
            color = mix(s.color2, s.color, amount);
        }
    } else if (s.kind == SPRITE) {
        let t = textureSampleLevel(sprites, samp, in.t, 0.0);
        color = vec4f(t.rgb / max(t.a, 1e-4), t.a * s.color.a);
    } else if (s.kind == LINE) {
        let a = s.rect.xy;
        let ab = s.rect.zw - a;
        let h = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-5), 0.0, 1.0);
        let d = length(p - a - ab * h) - s.stroke;
        cov = edge_aa(d);
    } else if (s.kind == ARC) {
        // radius.x = start angle, radius.y = sweep, round caps
        let q = p - center;
        let rr = min(half.x, half.y) - s.stroke;
        var ang = atan2(q.y, q.x) - s.radius.x;
        ang = ang - floor(ang / 6.2831853) * 6.2831853;
        var d: f32;
        if (ang <= s.radius.y) {
            d = abs(length(q) - rr) - s.stroke;
        } else {
            let e0 = vec2f(cos(s.radius.x), sin(s.radius.x)) * rr;
            let e = s.radius.x + s.radius.y;
            let e1 = vec2f(cos(e), sin(e)) * rr;
            d = min(length(q - e0), length(q - e1)) - s.stroke;
        }
        cov = edge_aa(d);
        // The round cap before the start keeps the start color.
        var at = clamp(ang / max(s.radius.y, 1e-3), 0.0, 1.0);
        if (ang > s.radius.y && 6.2831853 - ang < ang - s.radius.y) {
            at = 0.0;
        }
        color = mix(s.color, s.color2, at);
    } else {
        let d = sd_squircle(p - center, half, s.radius, s.power).x;
        if (s.stroke > 0.0) {
            cov = edge_aa(abs(d + s.stroke * 0.5) - s.stroke * 0.5);
        } else if (s.soft > 0.0) {
            cov = 1.0 / (1.0 + exp(d / (s.soft * 0.42)));
        } else {
            cov = edge_aa(d);
        }
        if (s.kind == POSED) {
            let melt = s.color2.w;
            var at = in.t;
            var drip = 1.0;
            if (melt > 0.0) {
                let cloud = noise(in.t * 5.0) * 0.6 + noise(in.t * 13.0 + 7.0) * 0.4;
                at += (vec2f(noise(in.t * 6.0 + melt * 2.0), noise(in.t * 6.0 + 40.0 - melt * 2.0)) - 0.5) * melt * 0.35;
                let edge = melt * 1.5 - 0.25;
                drip = smoothstep(edge - 0.16, edge + 0.16, cloud);
            }
            let ratio = abs(s.uv.zw - s.uv.xy) * vec2f(textureDimensions(image)) / max(half * 2.0, vec2f(1.0));
            let lod = max(log2(max(max(ratio.x, ratio.y), 0.001)), 0.0);
            let t = textureSampleLevel(image, samp, clamp(at, vec2f(0.002), vec2f(0.998)), max(lod - 0.5, 0.0) + melt * 2.0);
            // A soft band of light, slanted, that moves against the tilt.
            let band = (in.t.x + in.t.y * 0.6) - 0.8 + (s.color2.x + s.color2.y) * 1.6;
            let shine = s.color2.z * exp(-band * band * 9.0);
            color = vec4f(min(t.rgb * s.color.rgb + shine, vec3f(1.0)), t.a * s.color.a * drip);
        } else if (s.kind == IMAGE) {
            let texels = abs(s.uv.zw - s.uv.xy) * vec2f(textureDimensions(image));
            let ratio = texels / max(half * 2.0, vec2f(1.0));
            let lod = max(log2(max(max(ratio.x, ratio.y), 0.001)), 0.0);
            var t = textureSampleLevel(image, samp, in.t, 0.0);
            if (lod > 0.0) {
                // The mipmap closest in size is a blurred one. Four samples of a finer one, spread
                // over the pixel, keep more detail and flicker less while the image moves.
                let fine = max(lod - 1.25, 0.0);
                let q = (s.uv.zw - s.uv.xy) / max(half * 2.0, vec2f(1.0)) * 0.2 * min(lod, 1.0);
                let r = vec2f(q.x, -q.y);
                t = (textureSampleLevel(image, samp, in.t + q, fine) + textureSampleLevel(image, samp, in.t - q, fine)
                    + textureSampleLevel(image, samp, in.t + r, fine) + textureSampleLevel(image, samp, in.t - r, fine)) * 0.25;
            }
            color = vec4f(t.rgb * s.color.rgb, t.a * s.color.a);
        } else {
            let t = clamp(dot((p - s.rect.xy) / max(half * 2.0, vec2f(1.0)), s.uv.xy), 0.0, 1.0);
            color = mix(s.color, s.color2, t);
        }
    }

    let a = color.a * cov * clip_coverage(s.clip, on) * mask_coverage(s.mask, on);
    return vec4f(color.rgb * a, a);
}
