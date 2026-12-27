struct U {
    v: array<vec4<f32>, 4>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uExposure: f32 = 2.4f;
const uGlow: f32 = 1f;
const uCore: f32 = 0.6f;
const uPresence: f32 = 1f;
const uGrain: f32 = 0.03f;
const uFade: f32 = 0f;
const uOpacity: f32 = 1f;
const uLightMode: f32 = 0f;
const PI: f32 = 3.1415927f;
const TAU: f32 = 6.2831855f;
const HALF_PI: f32 = 1.5707963f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
@group(0) @binding(2) 
var uLight: texture_2d<f32>;
@group(0) @binding(3) 
var uBloom: texture_2d<f32>;
@group(0) @binding(1) 
var soft: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn hash(p: vec2<f32>) -> f32 {
    var p_1: vec2<f32>;

    p_1 = p;
    let _e20 = p_1;
    p_1 = fract((_e20 * vec2<f32>(123.34f, 456.21f)));
    let _e26 = p_1;
    let _e27 = p_1;
    let _e28 = p_1;
    p_1 = (_e26 + vec2(dot(_e27, (_e28 + vec2(45.32f)))));
    let _e35 = p_1;
    let _e37 = p_1;
    return fract((_e35.x * _e37.y));
}

fn smootherstep(edge: f32, x: f32) -> f32 {
    var edge_1: f32;
    var x_1: f32;
    var t: f32;

    edge_1 = edge;
    x_1 = x;
    let _e22 = x_1;
    let _e23 = edge_1;
    t = clamp((_e22 / max(_e23, 0.0001f)), 0f, 1f);
    let _e31 = t;
    let _e32 = t;
    let _e34 = t;
    let _e36 = t;
    let _e37 = t;
    return (((_e31 * _e32) * _e34) * ((_e36 * ((_e37 * 6f) - 15f)) + 10f));
}

fn run() {
    var uv: vec2<f32>;
    var offset: vec2<f32>;
    var lens: f32;
    var source: vec4<f32>;
    var hdr: vec3<f32>;
    var edge_2: f32 = 0f;
    var mask: f32;
    var grain: f32;
    var peak: f32;
    var hue: vec3<f32>;
    var tone: f32;
    var ink: vec3<f32>;
    var feather: f32;
    var body: f32;
    var color: vec3<f32>;
    var halo: f32;
    var alpha: f32;
    var mapped: vec3<f32>;
    var level: f32;

    let _e19 = gl_FragCoord_1;
    let _e24 = sceneU.v[1];
    uv = (_e19.xy / _e24.xy);
    let _e28 = gl_FragCoord_1;
    let _e33 = sceneU.v[3];
    offset = (_e28.xy - _e33.xy);
    let _e41 = sceneU.v[3];
    let _e44 = offset;
    let _e45 = offset;
    let _e51 = sceneU.v[1];
    let _e57 = sceneU.v[1];
    lens = (_e41.z * exp((-(dot(_e44, _e45)) / ((_e51.y * _e57.y) * 0.045f))));
    let _e67 = uv;
    let _e68 = textureSample(uLight, soft, _e67);
    source = _e68;
    let _e70 = source;
    let _e75 = lens;
    hdr = (((_e70.xyz * uExposure) * uPresence) * (1f + (_e75 * 0.35f)));
    let _e81 = hdr;
    let _e82 = uv;
    let _e83 = textureSample(uBloom, soft, _e82);
    let _e89 = lens;
    hdr = (_e81 + ((((_e83.xyz * uExposure) * uPresence) * uGlow) * (0.18f + (_e89 * 0.08f))));
    let _e99 = edge_2;
    let _e100 = uv;
    let _e102 = smootherstep(_e99, _e100.x);
    let _e103 = edge_2;
    let _e105 = uv;
    let _e108 = smootherstep(_e103, (1f - _e105.x));
    let _e110 = edge_2;
    let _e111 = uv;
    let _e113 = smootherstep(_e110, _e111.y);
    let _e115 = edge_2;
    let _e117 = uv;
    let _e120 = smootherstep(_e115, (1f - _e117.y));
    mask = (((_e102 * _e108) * _e113) * _e120);
    let _e123 = gl_FragCoord_1;
    let _e128 = sceneU.v[2];
    let _e137 = hash((_e123.xy + vec2((fract((_e128.x * 7.31f)) * 113f))));
    grain = ((_e137 - 0.5f) * uGrain);
    let _e142 = hdr;
    let _e144 = hdr;
    let _e146 = hdr;
    peak = max(_e142.x, max(_e144.y, _e146.z));
    if false {
        {
            let _e154 = hdr;
            let _e155 = peak;
            hue = (_e154 / vec3(max(_e155, 0.0001f)));
            let _e161 = hue;
            tone = dot(_e161, vec3<f32>(0.2126f, 0.7152f, 0.0722f));
            let _e168 = hue;
            let _e171 = tone;
            ink = pow(clamp((_e168 * min(1f, (0.6f / max(_e171, 0.001f)))), vec3(0f), vec3(1f)), vec3(0.45454544f));
            let _e188 = source;
            let _e190 = fwidth(_e188.w);
            feather = max((_e190 * 1.25f), 0.02f);
            let _e197 = feather;
            let _e200 = feather;
            let _e202 = source;
            body = (smoothstep((0.15f - _e197), (0.15f + _e200), _e202.w) * uPresence);
            let _e207 = ink;
            let _e212 = peak;
            color = mix(_e207, vec3(1f), vec3((smoothstep(12f, 26f, _e212) * uCore)));
            let _e219 = peak;
            halo = (((1f - exp((-(_e219) * 0.5f))) * 0.3f) * 1f);
            let _e232 = body;
            let _e236 = body;
            let _e238 = halo;
            let _e244 = mask;
            alpha = ((clamp(((_e232 * 0.92f) + ((1f - _e236) * _e238)), 0f, 1f) * _e244) * uOpacity);
            let _e248 = ink;
            let _e249 = color;
            let _e250 = body;
            color = mix(_e248, _e249, vec3(_e250));
            let _e253 = color;
            let _e254 = grain;
            let _e262 = alpha;
            let _e263 = (clamp((_e253 + vec3(_e254)), vec3(0f), vec3(1f)) * _e262);
            let _e264 = alpha;
            fragColor = vec4<f32>(_e263.x, _e263.y, _e263.z, _e264);
            return;
        }
    } else {
        {
            let _e270 = hdr;
            mapped = (vec3(1f) - exp(-(_e270)));
            let _e276 = mapped;
            let _e278 = mapped;
            let _e280 = mapped;
            level = max(_e276.x, max(_e278.y, _e280.z));
            let _e285 = mapped;
            let _e286 = grain;
            let _e287 = level;
            let _e296 = mask;
            mapped = ((clamp((_e285 + vec3((_e286 * _e287))), vec3(0f), vec3(1f)) * _e296) * uOpacity);
            let _e299 = mapped;
            let _e300 = mapped;
            let _e302 = mapped;
            let _e304 = mapped;
            fragColor = vec4<f32>(_e299.x, _e299.y, _e299.z, max(_e300.x, max(_e302.y, _e304.z)));
            return;
        }
    }
}

fn main_1() {
    var c: vec3<f32>;

    run();
    let _e19 = fragColor;
    let _e25 = sceneU.v[0];
    c = clamp((_e19.xyz * (1f + _e25.x)), vec3(0f), vec3(1f));
    let _e35 = c;
    c = (_e35 * vec3<f32>(0.48f, 0.42f, 0.6f));
    let _e41 = c;
    let _e42 = fragColor;
    fragColor = vec4<f32>(_e41.x, _e41.y, _e41.z, _e42.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e36 = fragColor;
    return FragmentOutput(_e36);
}
