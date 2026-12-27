struct U {
    v: array<vec4<f32>, 9>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uColor: vec3<f32> = vec3<f32>(1f, 1f, 1f);
const uMouse: vec2<f32> = vec2<f32>(0.5f, 0.5f);
const uAmplitude: f32 = 0.1f;
const uScale: f32 = 1f;
const uRotation: f32 = 0f;
const uDetail: i32 = 8i;
const uWarp: f32 = 1f;
const uHue: f32 = 0f;
const uSaturation: f32 = 1.2f;
const uBrightness: f32 = 0.75f;
const uContrast: f32 = 1.2f;
const uGrain: f32 = 0f;
const uSeed: f32 = 0f;
const uFade: f32 = 0f;
const uOpacity: f32 = 1f;
const uStir: f32 = 0.5f;
const uPointer: vec3<f32> = vec3<f32>(0.5f, 0.5f, 0f);
const uSheen: f32 = 0.3f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
@group(0) @binding(2) 
var uField: texture_2d<f32>;
@group(0) @binding(1) 
var soft: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn hueRotate(c: vec3<f32>, angle: f32) -> vec3<f32> {
    var c_1: vec3<f32>;
    var angle_1: f32;
    var k: vec3<f32> = vec3(0.57735026f);
    var ca: f32;

    c_1 = c;
    angle_1 = angle;
    let _e31 = angle_1;
    ca = cos(_e31);
    let _e34 = c_1;
    let _e35 = ca;
    let _e37 = k;
    let _e38 = c_1;
    let _e40 = angle_1;
    let _e44 = k;
    let _e45 = k;
    let _e46 = c_1;
    let _e50 = ca;
    return (((_e34 * _e35) + (cross(_e37, _e38) * sin(_e40))) + ((_e44 * dot(_e45, _e46)) * (1f - _e50)));
}

fn smootherstep(edge: f32, x: f32) -> f32 {
    var edge_1: f32;
    var x_1: f32;
    var t: f32;

    edge_1 = edge;
    x_1 = x;
    let _e28 = x_1;
    let _e29 = edge_1;
    t = clamp((_e28 / _e29), 0f, 1f);
    let _e35 = t;
    let _e36 = t;
    let _e38 = t;
    let _e40 = t;
    let _e41 = t;
    return (((_e35 * _e36) * _e38) * ((_e40 * ((_e41 * 6f) - 15f)) + 10f));
}

fn hash(p: vec2<f32>) -> f32 {
    var p_1: vec2<f32>;

    p_1 = p;
    let _e26 = p_1;
    p_1 = fract((_e26 * vec2<f32>(443.897f, 441.423f)));
    let _e32 = p_1;
    let _e33 = p_1;
    let _e34 = p_1;
    p_1 = (_e32 + vec2(dot(_e33, (_e34.yx + vec2(19.19f)))));
    let _e42 = p_1;
    let _e44 = p_1;
    let _e47 = p_1;
    return fract(((_e42.x + _e44.y) * _e47.x));
}

fn run() {
    var mr: f32;
    var aspect: vec2<f32>;
    var st: vec2<f32>;
    var k_1: i32 = 0i;
    var swirl: vec4<f32>;
    var delta: vec2<f32>;
    var angle_2: f32;
    var ca_1: f32;
    var sa: f32;
    var uv: vec2<f32>;
    var c_2: f32 = 1f;
    var s: f32 = 0f;
    var d: f32;
    var a: f32 = 0f;
    var i: i32 = 0i;
    var fi: f32;
    var col: vec3<f32>;
    var toPointer: vec2<f32>;
    var luma: f32;
    var alpha: f32 = uOpacity;
    var px: vec2<f32>;
    var edge_2: f32;

    let _e27 = sceneU.v[1];
    let _e33 = sceneU.v[1];
    mr = min(_e27.x, _e33.y);
    let _e41 = sceneU.v[1];
    let _e43 = mr;
    aspect = (_e41.xy / vec2(_e43));
    let _e48 = gl_FragCoord_1;
    let _e53 = sceneU.v[1];
    let _e56 = gl_FragCoord_1;
    let _e61 = sceneU.v[1];
    let _e64 = textureSample(uField, soft, (_e56.xy / _e61.xy));
    st = ((_e48.xy / _e53.xy) - (_e64.xy * uStir));
    loop {
        let _e71 = k_1;
        if !((_e71 < 6i)) {
            break;
        }
        {
            let _e79 = k_1;
            let _e84 = sceneU.v[(3i + i32(_e79))];
            swirl = _e84;
            let _e86 = swirl;
            if (_e86.w == 0f) {
                continue;
            }
            let _e90 = st;
            let _e91 = swirl;
            let _e94 = aspect;
            delta = ((_e90 - _e91.xy) * _e94);
            let _e97 = swirl;
            let _e99 = delta;
            let _e100 = delta;
            let _e103 = swirl;
            let _e105 = swirl;
            angle_2 = (_e97.w * exp((-(dot(_e99, _e100)) / (_e103.z * _e105.z))));
            let _e112 = angle_2;
            ca_1 = cos(_e112);
            let _e115 = angle_2;
            sa = sin(_e115);
            let _e118 = swirl;
            let _e120 = ca_1;
            let _e121 = delta;
            let _e124 = sa;
            let _e125 = delta;
            let _e129 = sa;
            let _e130 = delta;
            let _e133 = ca_1;
            let _e134 = delta;
            let _e139 = aspect;
            st = (_e118.xy + (vec2<f32>(((_e120 * _e121.x) - (_e124 * _e125.y)), ((_e129 * _e130.x) + (_e133 * _e134.y))) / _e139));
        }
        continuing {
            let _e75 = k_1;
            k_1 = (_e75 + 1i);
        }
    }
    let _e142 = st;
    let _e148 = aspect;
    uv = (((_e142 * 2f) - vec2(1f)) * _e148);
    let _e157 = c_2;
    let _e158 = s;
    let _e160 = s;
    let _e161 = c_2;
    let _e165 = uv;
    uv = ((mat2x2<f32>(vec2<f32>(_e157, -(_e158)), vec2<f32>(_e160, _e161)) * _e165) / vec2(1f));
    let _e170 = uv;
    uv = (_e170 + vec2<f32>(0f, 0f));
    let _e190 = sceneU.v[2];
    d = (-(_e190.x) * 0.5f);
    loop {
        let _e200 = i;
        if !((_e200 < 24i)) {
            break;
        }
        {
            let _e207 = i;
            if (_e207 >= uDetail) {
                break;
            }
            let _e209 = i;
            fi = f32(_e209);
            let _e212 = a;
            let _e213 = fi;
            let _e214 = d;
            let _e216 = a;
            let _e217 = uv;
            a = (_e212 + cos(((_e213 - _e214) - ((_e216 * _e217.x) * uWarp))));
            let _e224 = d;
            let _e225 = uv;
            let _e227 = fi;
            let _e229 = a;
            d = (_e224 + sin(((_e225.y * _e227) + _e229)));
        }
        continuing {
            let _e204 = i;
            i = (_e204 + 1i);
        }
    }
    let _e233 = d;
    let _e237 = sceneU.v[2];
    d = (_e233 + (_e237.x * 0.5f));
    let _e242 = uv;
    let _e243 = d;
    let _e244 = a;
    let _e252 = ((cos((_e242 * vec2<f32>(_e243, _e244))) * 0.6f) + vec2(0.4f));
    let _e253 = a;
    let _e254 = d;
    col = vec3<f32>(_e252.x, _e252.y, ((cos((_e253 + _e254)) * 0.5f) + 0.5f));
    let _e265 = col;
    let _e266 = d;
    let _e267 = a;
    col = (cos((((_e265 * cos(vec3<f32>(_e266, _e267, 2.5f))) * 0.5f) + vec3(0.5f))) * uColor);
    let _e279 = gl_FragCoord_1;
    let _e284 = sceneU.v[1];
    let _e293 = aspect;
    toPointer = (((_e279.xy / _e284.xy) - vec2<f32>(0.5f, 0.5f)) * _e293);
    let _e296 = col;
    let _e297 = col;
    let _e306 = toPointer;
    let _e307 = toPointer;
    col = (_e296 + ((((_e297 * 0f) * uSheen) * 0.8f) * exp((-(dot(_e306, _e307)) / 0.09f))));
    let _e315 = col;
    let _e316 = hueRotate(_e315, uHue);
    col = _e316;
    let _e317 = col;
    luma = dot(_e317, vec3<f32>(0.2126f, 0.7152f, 0.0722f));
    let _e324 = luma;
    let _e326 = col;
    col = mix(vec3(_e324), _e326, vec3(1.2f));
    let _e330 = col;
    col = (((_e330 - vec3(0.5f)) * uContrast) + vec3(0.5f));
    let _e338 = col;
    col = (_e338 * uBrightness);
    let _e340 = col;
    let _e341 = gl_FragCoord_1;
    let _e346 = hash((_e341.xy + vec2(0f)));
    col = (_e340 + vec3((((_e346 - 0.5f) * uGrain) * 0.12f)));
    let _e354 = col;
    col = clamp(_e354, vec3(0f), vec3(1f));
    if false {
        {
            let _e364 = gl_FragCoord_1;
            let _e369 = sceneU.v[1];
            let _e375 = sceneU.v[1];
            px = ((_e364.xy / _e369.xy) * _e375.xy);
            let _e379 = mr;
            edge_2 = ((uFade * _e379) * 0.5f);
            let _e384 = alpha;
            let _e385 = edge_2;
            let _e386 = px;
            let _e388 = smootherstep(_e385, _e386.x);
            let _e389 = edge_2;
            let _e393 = sceneU.v[1];
            let _e396 = px;
            let _e399 = smootherstep(_e389, (_e393.x - _e396.x));
            alpha = (_e384 * (_e388 * _e399));
            let _e402 = alpha;
            let _e403 = edge_2;
            let _e404 = px;
            let _e406 = smootherstep(_e403, _e404.y);
            let _e407 = edge_2;
            let _e411 = sceneU.v[1];
            let _e414 = px;
            let _e417 = smootherstep(_e407, (_e411.y - _e414.y));
            alpha = (_e402 * (_e406 * _e417));
        }
    }
    let _e420 = col;
    let _e421 = alpha;
    let _e422 = (_e420 * _e421);
    let _e423 = alpha;
    fragColor = vec4<f32>(_e422.x, _e422.y, _e422.z, _e423);
    return;
}

fn main_1() {
    var c_3: vec3<f32>;
    var l: f32;

    run();
    let _e25 = fragColor;
    let _e31 = sceneU.v[0];
    c_3 = clamp((_e25.xyz * (1f + _e31.x)), vec3(0f), vec3(1f));
    let _e41 = c_3;
    l = dot(_e41, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e48 = c_3;
    let _e49 = l;
    let _e50 = l;
    let _e58 = l;
    c_3 = (_e48 * ((_e49 - (max((_e50 - 0.42f), 0f) * 0.62f)) / max(_e58, 0.001f)));
    let _e63 = c_3;
    let _e64 = fragColor;
    fragColor = vec4<f32>(_e63.x, _e63.y, _e63.z, _e64.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e48 = fragColor;
    return FragmentOutput(_e48);
}
