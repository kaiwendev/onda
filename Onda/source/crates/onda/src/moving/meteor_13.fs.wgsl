struct U {
    v: array<vec4<f32>, 2>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uDecode: f32 = 1f;
const uGlow: f32 = 1f;
const uBloom: f32 = 0.35f;
const uPresence: f32 = 1f;
const uOpacity: f32 = 1f;
const uFade: f32 = 0f;
const uLightMode: f32 = 0f;
const uTopColor: vec3<f32> = vec3<f32>(0.0003844675f, 0.0018608228f, 0.014778932f);
const uTopGlow: f32 = 0.1f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
@group(0) @binding(2) 
var uScene: texture_2d<f32>;
@group(0) @binding(3) 
var uBloom0_: texture_2d<f32>;
@group(0) @binding(4) 
var uBloom1_: texture_2d<f32>;
@group(0) @binding(5) 
var uBloom2_: texture_2d<f32>;
@group(0) @binding(6) 
var uBloom3_: texture_2d<f32>;
@group(0) @binding(1) 
var soft: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn smootherstep01_(t: f32) -> f32 {
    var t_1: f32;

    t_1 = t;
    let _e21 = t_1;
    t_1 = clamp(_e21, 0f, 1f);
    let _e25 = t_1;
    let _e26 = t_1;
    let _e28 = t_1;
    let _e30 = t_1;
    let _e31 = t_1;
    return (((_e25 * _e26) * _e28) * ((_e30 * ((_e31 * 6f) - 15f)) + 10f));
}

fn run() {
    var uv: vec2<f32>;
    var light: vec3<f32>;
    var halo: vec3<f32>;
    var local: f32;
    var aspect: f32;
    var q: vec2<f32>;
    var spread: f32;
    var core: f32;
    var halo_1: f32;
    var lit: vec3<f32>;
    var mapped: vec3<f32>;
    var peak: f32;
    var mask: f32 = uOpacity;
    var edge: f32 = 0f;
    var grain: f32;
    var coverage: f32;
    var chroma: vec3<f32>;
    var saturation: f32;
    var color: vec3<f32>;

    let _e20 = gl_FragCoord_1;
    let _e25 = sceneU.v[1];
    uv = (_e20.xy / _e25.xy);
    let _e29 = gl_FragCoord_1;
    let _e33 = textureLoad(uScene, vec2<i32>(_e29.xy), 0i);
    light = _e33.xyz;
    if true {
        {
            let _e39 = uv;
            let _e40 = textureSample(uBloom0_, soft, _e39);
            halo = (_e40.xyz * 0.42f);
            let _e45 = halo;
            let _e46 = uv;
            let _e47 = textureSample(uBloom1_, soft, _e46);
            halo = (_e45 + (_e47.xyz * 0.3f));
            let _e52 = halo;
            let _e53 = uv;
            let _e54 = textureSample(uBloom2_, soft, _e53);
            halo = (_e52 + (_e54.xyz * 0.18f));
            let _e59 = halo;
            let _e60 = uv;
            let _e61 = textureSample(uBloom3_, soft, _e60);
            halo = (_e59 + (_e61.xyz * 0.1f));
            let _e66 = light;
            let _e67 = halo;
            if false {
                local = 0.2f;
            } else {
                local = 1f;
            }
            let _e75 = local;
            light = (_e66 + ((_e67 * uBloom) * _e75));
        }
    }
    let _e78 = light;
    light = (_e78 * 1f);
    if true {
        {
            let _e95 = sceneU.v[1];
            let _e101 = sceneU.v[1];
            aspect = (_e95.x / _e101.y);
            let _e106 = uv;
            let _e110 = aspect;
            let _e113 = uv;
            q = vec2<f32>(((_e106.x - 0.5f) * _e110), (1.04f - _e113.y));
            let _e119 = aspect;
            spread = (0.34f * max(_e119, 0.75f));
            let _e124 = q;
            let _e127 = q;
            let _e130 = spread;
            let _e131 = spread;
            let _e134 = q;
            let _e136 = q;
            core = exp((((-(_e124.x) * _e127.x) / (_e130 * _e131)) - ((_e134.y * _e136.y) / 0.06f)));
            let _e144 = q;
            let _e147 = q;
            let _e151 = spread;
            let _e153 = spread;
            let _e156 = q;
            let _e158 = q;
            halo_1 = exp((((-(_e144.x) * _e147.x) / ((3.6f * _e151) * _e153)) - ((_e156.y * _e158.y) / 0.18f)));
            let _e166 = light;
            let _e177 = core;
            let _e180 = halo_1;
            light = (_e166 + ((vec3<f32>(0.000038446753f, 0.00018608228f, 0.0014778932f) * ((_e177 * 0.85f) + (_e180 * 0.3f))) * uPresence));
        }
    }
    let _e187 = light;
    lit = max(_e187, vec3(0f));
    let _e195 = lit;
    let _e197 = lit;
    let _e199 = lit;
    mapped = sqrt((vec3(1f) - exp((((-1.3f * _e195) * _e197) / (_e199 + vec3(0.025f))))));
    let _e209 = mapped;
    let _e211 = mapped;
    let _e213 = mapped;
    peak = max(_e209.x, max(_e211.y, _e213.z));
    let _e223 = edge;
    if (_e223 > 0f) {
        {
            let _e226 = mask;
            let _e227 = uv;
            let _e229 = edge;
            let _e231 = smootherstep01_((_e227.x / _e229));
            let _e233 = uv;
            let _e236 = edge;
            let _e238 = smootherstep01_(((1f - _e233.x) / _e236));
            mask = (_e226 * (_e231 * _e238));
            let _e241 = mask;
            let _e242 = uv;
            let _e244 = edge;
            let _e246 = smootherstep01_((_e242.y / _e244));
            let _e248 = uv;
            let _e251 = edge;
            let _e253 = smootherstep01_(((1f - _e248.y) / _e251));
            mask = (_e241 * (_e246 * _e253));
        }
    }
    let _e257 = gl_FragCoord_1;
    grain = ((fract((52.982918f * fract(dot(_e257.xy, vec2<f32>(0.06711056f, 0.00583715f))))) - 0.5f) / 255f);
    if false {
        {
            let _e276 = peak;
            let _e278 = mask;
            let _e282 = grain;
            coverage = clamp((((smoothstep(0f, 0.5f, _e276) * _e278) * 0.94f) + _e282), 0f, 1f);
            let _e288 = lit;
            let _e289 = lit;
            let _e291 = lit;
            let _e293 = lit;
            chroma = sqrt(clamp((_e288 / vec3(max(max(_e289.x, max(_e291.y, _e293.z)), 0.000001f))), vec3(0f), vec3(1f)));
            let _e308 = chroma;
            chroma = pow(_e308, vec3(1.35f));
            let _e312 = chroma;
            let _e313 = chroma;
            let _e315 = chroma;
            let _e317 = chroma;
            chroma = (_e312 / vec3(max(max(_e313.x, max(_e315.y, _e317.z)), 0.0001f)));
            let _e326 = chroma;
            let _e328 = chroma;
            let _e330 = chroma;
            saturation = (1f - min(_e326.x, min(_e328.y, _e330.z)));
            let _e338 = chroma;
            let _e341 = saturation;
            chroma = mix(vec3(0.3f), _e338, vec3(smoothstep(0.08f, 0.35f, _e341)));
            let _e345 = chroma;
            let _e346 = coverage;
            let _e347 = (_e345 * _e346);
            let _e348 = coverage;
            fragColor = vec4<f32>(_e347.x, _e347.y, _e347.z, _e348);
            return;
        }
    } else {
        {
            let _e353 = mapped;
            let _e354 = grain;
            let _e362 = mask;
            color = (clamp((_e353 + vec3(_e354)), vec3(0f), vec3(1f)) * _e362);
            let _e365 = color;
            let _e366 = color;
            let _e368 = color;
            let _e370 = color;
            fragColor = vec4<f32>(_e365.x, _e365.y, _e365.z, max(_e366.x, max(_e368.y, _e370.z)));
            return;
        }
    }
}

fn main_1() {
    var c: vec3<f32>;

    run();
    let _e20 = fragColor;
    let _e26 = sceneU.v[0];
    c = clamp((_e20.xyz * (1f + _e26.x)), vec3(0f), vec3(1f));
    let _e36 = c;
    let _e37 = fragColor;
    fragColor = vec4<f32>(_e36.x, _e36.y, _e36.z, _e37.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e38 = fragColor;
    return FragmentOutput(_e38);
}
