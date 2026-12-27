struct U {
    v: array<vec4<f32>, 6>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uOffset: vec2<f32> = vec2<f32>(0f, 0f);
const uRotation: f32 = 0f;
const uFocalLength: f32 = 1.25f;
const uSpeed1_: f32 = 0.05f;
const uSpeed2_: f32 = 0.05f;
const uDir2_: f32 = 1f;
const uBend1_: f32 = 1f;
const uBend2_: f32 = 0.5f;
const uThickness: f32 = 0.3f;
const uHeat: vec3<f32> = vec3<f32>(0f, 0f, 1.4f);
const uColor1_: vec3<f32> = vec3<f32>(0.3992933f, 0.08919351f, 0.93227684f);
const uColor2_: vec3<f32> = vec3<f32>(0.00026154376f, 0.47617728f, 0.66611695f);
const uCore: f32 = 0.6f;
const uRange: f32 = 1f;
const PI: f32 = 3.1415927f;
const TAU: f32 = 6.2831855f;
const HALF_PI: f32 = 1.5707963f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
@group(0) @binding(2) 
var uCoarse: texture_2d<f32>;
@group(0) @binding(1) 
var soft_1: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn square(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e22 = x_1;
    let _e23 = x_1;
    return (_e22 * _e23);
}

fn traceLight(pixel: vec2<f32>) -> vec4<f32> {
    var pixel_1: vec2<f32>;
    var coord: vec2<f32>;
    var c: f32 = 1f;
    var sn: f32 = 0f;
    var u: vec3<f32>;
    var o: vec3<f32> = vec3<f32>(0f, 0f, -7f);
    var t: f32;
    var t1_: f32;
    var t2_: f32;
    var tSpeed1_: f32;
    var tSpeed2_: f32;
    var s: f32 = 1f;
    var d: f32 = 0f;
    var k: vec2<f32> = vec2(0f);
    var i: i32 = 0i;
    var p: vec3<f32>;
    var px: f32;
    var swell: f32;
    var wob1_: f32;
    var wob2_: f32;
    var a: vec2<f32>;
    var b: vec2<f32>;
    var cut: f32;
    var raw: vec3<f32>;
    var field: f32;
    var lum: f32;
    var w1_: f32;
    var w2_: f32;
    var base: vec3<f32>;
    var soft: f32;
    var hot: f32;
    var light: vec3<f32>;

    pixel_1 = pixel;
    let _e25 = pixel_1;
    let _e31 = sceneU.v[1];
    coord = ((_e25 + uOffset) - (0.5f * _e31.xy));
    let _e42 = c;
    let _e43 = sn;
    let _e45 = sn;
    let _e46 = c;
    let _e50 = coord;
    coord = (mat2x2<f32>(vec2<f32>(_e42, -(_e43)), vec2<f32>(_e45, _e46)) * _e50);
    let _e52 = coord;
    let _e56 = sceneU.v[1];
    let _e60 = (_e52 / vec2(_e56.y));
    u = normalize(vec3<f32>(_e60.x, _e60.y, uFocalLength));
    let _e75 = sceneU.v[2];
    t = (_e75.x * PI);
    let _e79 = t;
    t1_ = (_e79 * 0.7f);
    let _e83 = t;
    t2_ = (_e83 * 0.9f);
    let _e87 = t;
    tSpeed1_ = (_e87 * uSpeed1_);
    let _e90 = t;
    tSpeed2_ = ((_e90 * uSpeed2_) * uDir2_);
    loop {
        let _e103 = i;
        if !((_e103 < 14i)) {
            break;
        }
        {
            let _e110 = o;
            let _e111 = u;
            let _e112 = d;
            p = (_e110 + (_e111 * _e112));
            let _e117 = p;
            p.x = (_e117.x - 15f);
            let _e121 = p;
            px = _e121.x;
            let _e128 = px;
            let _e139 = square(((_e128 - 0f) / 1.4f));
            swell = (0f * exp(-(_e139)));
            let _e144 = swell;
            let _e152 = t1_;
            let _e153 = px;
            wob1_ = ((uBend1_ + (_e144 * 0.36f)) + (sin((_e152 + (_e153 * 0.8f))) * 0.1f));
            let _e162 = swell;
            let _e170 = t2_;
            let _e171 = px;
            wob2_ = ((uBend2_ + (_e162 * 0.26f)) + (cos((_e170 + (_e171 * 1.1f))) * 0.1f));
            let _e180 = px;
            let _e181 = px;
            let _e184 = tSpeed1_;
            let _e188 = wob1_;
            a = (sin((vec2<f32>(_e180, (_e181 + HALF_PI)) + vec2(_e184))) * _e188);
            let _e191 = px;
            let _e192 = px;
            let _e195 = tSpeed2_;
            let _e199 = wob2_;
            b = (cos((vec2<f32>(_e191, (_e192 + HALF_PI)) + vec2(_e195))) * _e199);
            let _e202 = px;
            cut = (_e202 + uThickness);
            let _e206 = cut;
            let _e207 = p;
            let _e209 = a;
            k.x = max(_e206, (length((_e207.yz - _e209)) - uThickness));
            let _e215 = cut;
            let _e216 = p;
            let _e218 = b;
            k.y = max(_e215, (length((_e216.yz - _e218)) - uThickness));
            let _e223 = s;
            let _e224 = k;
            let _e226 = k;
            s = min(_e223, min(_e224.x, _e226.y));
            let _e230 = s;
            let _e233 = d;
            if ((_e230 < 0.001f) || (_e233 > 300f)) {
                break;
            }
            let _e237 = d;
            let _e238 = s;
            d = (_e237 + (_e238 * 0.7f));
        }
        continuing {
            let _e107 = i;
            i = (_e107 + 1i);
        }
    }
    let _e242 = d;
    let _e245 = s;
    let _e246 = d;
    let _e250 = k;
    raw = max((vec3((cos((_e242 * TAU)) - (_e245 * sqrt(_e246)))) - vec3<f32>(_e250.x, _e250.y, 0f)), vec3(0f));
    let _e261 = raw;
    let _e263 = raw;
    let _e265 = raw;
    field = max(_e261.x, max(_e263.y, _e265.z));
    let _e270 = raw;
    let _e272 = raw;
    let _e276 = (_e272.yz + vec2(0.1f));
    raw.y = _e276.x;
    raw.z = _e276.y;
    let _e281 = raw;
    let _e284 = raw;
    let _e289 = raw;
    let _e290 = raw;
    raw = (((_e281 * 0.4f) + (_e284.zxy * 0.6f)) + (_e289 * _e290));
    let _e293 = raw;
    lum = dot(_e293, vec3<f32>(0.299f, 0.587f, 0.114f));
    let _e302 = k;
    w1_ = (max(0f, (1f - (_e302.x * 2f))) + 0.0001f);
    let _e313 = k;
    w2_ = (max(0f, (1f - (_e313.y * 2f))) + 0.0001f);
    let _e322 = w1_;
    let _e324 = w2_;
    let _e327 = w1_;
    let _e328 = w2_;
    base = (((uColor1_ * _e322) + (uColor2_ * _e324)) / vec3((_e327 + _e328)));
    let _e335 = field;
    soft = smoothstep(0.03f, 0.36f, _e335);
    let _e340 = field;
    hot = smoothstep(0.32f, 0.8f, _e340);
    let _e343 = base;
    let _e344 = lum;
    let _e348 = soft;
    let _e350 = base;
    let _e356 = hot;
    light = ((((_e343 * _e344) * 2.6f) * _e348) + (((mix(_e350, vec3(1f), vec3(0.55f)) * _e356) * uCore) * 2f));
    let _e363 = light;
    let _e364 = (_e363 * uRange);
    let _e365 = field;
    return vec4<f32>(_e364.x, _e364.y, _e364.z, _e365);
}

fn main_1() {
    var uv: vec2<f32>;
    var pos: vec2<f32>;
    var cell: vec2<i32>;
    var last: vec2<i32>;
    var a_1: f32;
    var b_1: f32;
    var c_1: f32;
    var d_1: f32;
    var high: f32;
    var low: f32;

    let _e24 = gl_FragCoord_1;
    let _e29 = sceneU.v[5];
    uv = (_e24.xy / _e29.xy);
    let _e33 = uv;
    let _e37 = sceneU.v[4];
    pos = ((_e33 * _e37.xy) - vec2(0.5f));
    let _e44 = pos;
    cell = vec2<i32>(floor(_e44));
    let _e51 = sceneU.v[4];
    last = (vec2<i32>(_e51.xy) - vec2(1i));
    let _e58 = cell;
    let _e61 = last;
    let _e64 = textureLoad(uCoarse, clamp(_e58, vec2(0i), _e61), 0i);
    a_1 = _e64.w;
    let _e67 = cell;
    let _e74 = last;
    let _e77 = textureLoad(uCoarse, clamp((_e67 + vec2<i32>(1i, 0i)), vec2(0i), _e74), 0i);
    b_1 = _e77.w;
    let _e80 = cell;
    let _e87 = last;
    let _e90 = textureLoad(uCoarse, clamp((_e80 + vec2<i32>(0i, 1i)), vec2(0i), _e87), 0i);
    c_1 = _e90.w;
    let _e93 = cell;
    let _e100 = last;
    let _e103 = textureLoad(uCoarse, clamp((_e93 + vec2<i32>(1i, 1i)), vec2(0i), _e100), 0i);
    d_1 = _e103.w;
    let _e106 = a_1;
    let _e107 = b_1;
    let _e109 = c_1;
    let _e110 = d_1;
    high = max(max(_e106, _e107), max(_e109, _e110));
    let _e114 = a_1;
    let _e115 = b_1;
    let _e117 = c_1;
    let _e118 = d_1;
    low = min(min(_e114, _e115), min(_e117, _e118));
    let _e122 = high;
    let _e125 = low;
    if ((_e122 > 0.02f) && (_e125 < 0.4f)) {
        let _e129 = gl_FragCoord_1;
        let _e134 = sceneU.v[3];
        let _e137 = traceLight((_e129.xy * _e134.xy));
        fragColor = _e137;
        return;
    } else {
        let _e138 = uv;
        let _e139 = textureSample(uCoarse, soft_1, _e138);
        fragColor = _e139;
        return;
    }
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e46 = fragColor;
    return FragmentOutput(_e46);
}
