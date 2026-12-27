struct U {
    v: array<vec4<f32>, 2>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uColor: vec3<f32> = vec3<f32>(0.7445302f, 0.79691654f, 1f);
const uInk: vec3<f32> = vec3<f32>(0.44380602f, 0.45773715f, 0.5074912f);
const uGain: f32 = 1.6f;
const uGlow: f32 = 0.6f;
const uPresence: f32 = 1f;
const uGrain: f32 = 0.6125f;
const uFade: f32 = 0f;
const uOpacity: f32 = 1f;
const uLightMode: f32 = 0f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
@group(0) @binding(2) 
var uField: texture_2d<f32>;
@group(0) @binding(1) 
var soft: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn random(st: vec2<f32>) -> f32 {
    var st_1: vec2<f32>;

    st_1 = st;
    let _e17 = st_1;
    return fract((sin(dot(_e17, vec2<f32>(12.9898f, 78.233f))) * 43758.547f));
}

fn grainNoise(st_2: vec2<f32>) -> f32 {
    var st_3: vec2<f32>;
    var i: vec2<f32>;
    var f: vec2<f32>;
    var a: f32;
    var b: f32;
    var c: f32;
    var d: f32;
    var u: vec2<f32>;

    st_3 = st_2;
    let _e17 = st_3;
    i = floor(_e17);
    let _e20 = st_3;
    f = fract(_e20);
    let _e23 = i;
    let _e24 = random(_e23);
    a = _e24;
    let _e26 = i;
    let _e31 = random((_e26 + vec2<f32>(1f, 0f)));
    b = _e31;
    let _e33 = i;
    let _e38 = random((_e33 + vec2<f32>(0f, 1f)));
    c = _e38;
    let _e40 = i;
    let _e45 = random((_e40 + vec2<f32>(1f, 1f)));
    d = _e45;
    let _e47 = f;
    let _e48 = f;
    let _e52 = f;
    u = ((_e47 * _e48) * (vec2(3f) - (2f * _e52)));
    let _e58 = a;
    let _e59 = b;
    let _e60 = u;
    let _e63 = c;
    let _e64 = a;
    let _e66 = u;
    let _e70 = u;
    let _e75 = d;
    let _e76 = b;
    let _e78 = u;
    let _e81 = u;
    return ((mix(_e58, _e59, _e60.x) + (((_e63 - _e64) * _e66.y) * (1f - _e70.x))) + (((_e75 - _e76) * _e78.x) * _e81.y));
}

fn acesFilmic(color: vec3<f32>) -> vec3<f32> {
    var color_1: vec3<f32>;
    var inputMatrix: mat3x3<f32> = mat3x3<f32>(vec3<f32>(0.59719f, 0.076f, 0.0284f), vec3<f32>(0.35458f, 0.90834f, 0.13383f), vec3<f32>(0.04823f, 0.01566f, 0.83777f));
    var outputMatrix: mat3x3<f32> = mat3x3<f32>(vec3<f32>(1.60475f, -0.10208f, -0.00327f), vec3<f32>(-0.53108f, 1.10813f, -0.07276f), vec3<f32>(-0.07367f, -0.00605f, 1.07602f));
    var a_1: vec3<f32>;
    var b_1: vec3<f32>;

    color_1 = color;
    let _e57 = inputMatrix;
    let _e58 = color_1;
    color_1 = (_e57 * (_e58 / vec3(0.6f)));
    let _e63 = color_1;
    let _e64 = color_1;
    a_1 = ((_e63 * (_e64 + vec3(0.0245786f))) - vec3(0.000090537f));
    let _e73 = color_1;
    let _e75 = color_1;
    b_1 = ((_e73 * ((0.983729f * _e75) + vec3(0.432951f))) + vec3(0.238081f));
    let _e85 = outputMatrix;
    let _e86 = a_1;
    let _e87 = b_1;
    color_1 = (_e85 * (_e86 / _e87));
    let _e90 = color_1;
    return clamp(_e90, vec3(0f), vec3(1f));
}

fn toSrgb(color_2: vec3<f32>) -> vec3<f32> {
    var color_3: vec3<f32>;

    color_3 = color_2;
    let _e17 = color_3;
    let _e21 = color_3;
    let _e33 = color_3;
    return mix((_e17 * 12.92f), ((1.055f * pow(_e21, vec3(0.41666666f))) - vec3(0.055f)), step(vec3(0.0031308f), _e33));
}

fn feather(x: f32, edge: f32) -> f32 {
    var x_1: f32;
    var edge_1: f32;
    var t: f32;

    x_1 = x;
    edge_1 = edge;
    let _e19 = x_1;
    let _e20 = edge_1;
    t = clamp((_e19 / max(_e20, 0.0001f)), 0f, 1f);
    let _e28 = t;
    let _e29 = t;
    let _e31 = t;
    let _e33 = t;
    let _e34 = t;
    return (((_e28 * _e29) * _e31) * ((_e33 * ((_e34 * 6f) - 15f)) + 10f));
}

fn run() {
    var uv: vec2<f32>;
    var radiance: f32;
    var bloom: f32 = 0f;
    var hot: f32;
    var light: vec3<f32>;
    var color_4: vec3<f32>;
    var edge_2: f32 = 0f;
    var mask: f32;
    var dither: f32;
    var peak: f32;
    var alpha: f32;

    let _e16 = gl_FragCoord_1;
    let _e21 = sceneU.v[1];
    uv = (_e16.xy / _e21.xy);
    let _e25 = uv;
    let _e27 = textureSampleLevel(uField, soft, _e25, 0f);
    radiance = _e27.x;
    let _e32 = bloom;
    let _e33 = uv;
    let _e35 = textureSampleLevel(uField, soft, _e33, 2f);
    bloom = (_e32 + (_e35.z * 0.3f));
    let _e40 = bloom;
    let _e41 = uv;
    let _e43 = textureSampleLevel(uField, soft, _e41, 3f);
    bloom = (_e40 + (_e43.z * 0.3f));
    let _e48 = bloom;
    let _e49 = uv;
    let _e51 = textureSampleLevel(uField, soft, _e49, 4f);
    bloom = (_e48 + (_e51.z * 0.22f));
    let _e56 = bloom;
    let _e57 = uv;
    let _e59 = textureSampleLevel(uField, soft, _e57, 5f);
    bloom = (_e56 + (_e59.z * 0.18f));
    let _e64 = uv;
    let _e66 = textureSampleLevel(uField, soft, _e64, 0f);
    hot = _e66.y;
    let _e69 = radiance;
    let _e70 = bloom;
    light = ((uColor * (_e69 + (_e70 * uGlow))) * uGain);
    let _e76 = light;
    let _e86 = hot;
    let _e88 = hot;
    light = (_e76 + ((((mix(uColor, vec3(1f), vec3(0.7f)) * _e86) * _e88) * 0.12f) * uGain));
    let _e94 = light;
    light = (_e94 * uPresence);
    let _e96 = light;
    let _e97 = acesFilmic(_e96);
    let _e98 = toSrgb(_e97);
    color_4 = _e98;
    let _e100 = color_4;
    let _e101 = gl_FragCoord_1;
    let _e103 = grainNoise(_e101.xy);
    color_4 = (_e100 - vec3(((_e103 / 15f) * uGrain)));
    let _e109 = color_4;
    color_4 = max(_e109, vec3(0f));
    let _e117 = uv;
    let _e119 = edge_2;
    let _e120 = feather(_e117.x, _e119);
    let _e122 = uv;
    let _e125 = edge_2;
    let _e126 = feather((1f - _e122.x), _e125);
    let _e128 = uv;
    let _e130 = edge_2;
    let _e131 = feather(_e128.y, _e130);
    let _e134 = uv;
    let _e137 = edge_2;
    let _e138 = feather((1f - _e134.y), _e137);
    mask = (((_e120 * _e126) * _e131) * _e138);
    let _e141 = mask;
    mask = (_e141 * uOpacity);
    let _e143 = gl_FragCoord_1;
    let _e148 = random((_e143.yx + vec2(31.7f)));
    dither = ((_e148 - 0.5f) / 255f);
    let _e154 = color_4;
    let _e156 = color_4;
    let _e158 = color_4;
    peak = max(_e154.x, max(_e156.y, _e158.z));
    if false {
        {
            let _e166 = peak;
            let _e169 = dither;
            let _e174 = mask;
            alpha = (clamp(((_e166 * 0.9f) + _e169), 0f, 1f) * _e174);
            let _e177 = alpha;
            let _e178 = (uInk * _e177);
            let _e179 = alpha;
            fragColor = vec4<f32>(_e178.x, _e178.y, _e178.z, _e179);
            return;
        }
    } else {
        {
            let _e184 = color_4;
            let _e185 = dither;
            let _e193 = mask;
            color_4 = (clamp((_e184 + vec3(_e185)), vec3(0f), vec3(1f)) * _e193);
            let _e195 = color_4;
            let _e196 = color_4;
            let _e198 = color_4;
            let _e200 = color_4;
            fragColor = vec4<f32>(_e195.x, _e195.y, _e195.z, max(_e196.x, max(_e198.y, _e200.z)));
            return;
        }
    }
}

fn main_1() {
    var c_1: vec3<f32>;
    var l: f32;

    run();
    let _e16 = fragColor;
    let _e22 = sceneU.v[0];
    c_1 = clamp((_e16.xyz * (1f + _e22.x)), vec3(0f), vec3(1f));
    let _e32 = c_1;
    l = dot(_e32, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e39 = c_1;
    let _e40 = l;
    let _e41 = l;
    let _e49 = l;
    c_1 = (_e39 * ((_e40 - (max((_e41 - 0.42f), 0f) * 0.62f)) / max(_e49, 0.001f)));
    let _e54 = c_1;
    let _e55 = fragColor;
    fragColor = vec4<f32>(_e54.x, _e54.y, _e54.z, _e55.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e30 = fragColor;
    return FragmentOutput(_e30);
}
