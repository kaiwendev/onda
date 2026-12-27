struct U {
    v: array<vec4<f32>, 4>,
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
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn square(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e20 = x_1;
    let _e21 = x_1;
    return (_e20 * _e21);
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
    let _e23 = pixel_1;
    let _e29 = sceneU.v[1];
    coord = ((_e23 + uOffset) - (0.5f * _e29.xy));
    let _e40 = c;
    let _e41 = sn;
    let _e43 = sn;
    let _e44 = c;
    let _e48 = coord;
    coord = (mat2x2<f32>(vec2<f32>(_e40, -(_e41)), vec2<f32>(_e43, _e44)) * _e48);
    let _e50 = coord;
    let _e54 = sceneU.v[1];
    let _e58 = (_e50 / vec2(_e54.y));
    u = normalize(vec3<f32>(_e58.x, _e58.y, uFocalLength));
    let _e73 = sceneU.v[2];
    t = (_e73.x * PI);
    let _e77 = t;
    t1_ = (_e77 * 0.7f);
    let _e81 = t;
    t2_ = (_e81 * 0.9f);
    let _e85 = t;
    tSpeed1_ = (_e85 * uSpeed1_);
    let _e88 = t;
    tSpeed2_ = ((_e88 * uSpeed2_) * uDir2_);
    loop {
        let _e101 = i;
        if !((_e101 < 14i)) {
            break;
        }
        {
            let _e108 = o;
            let _e109 = u;
            let _e110 = d;
            p = (_e108 + (_e109 * _e110));
            let _e115 = p;
            p.x = (_e115.x - 15f);
            let _e119 = p;
            px = _e119.x;
            let _e126 = px;
            let _e137 = square(((_e126 - 0f) / 1.4f));
            swell = (0f * exp(-(_e137)));
            let _e142 = swell;
            let _e150 = t1_;
            let _e151 = px;
            wob1_ = ((uBend1_ + (_e142 * 0.36f)) + (sin((_e150 + (_e151 * 0.8f))) * 0.1f));
            let _e160 = swell;
            let _e168 = t2_;
            let _e169 = px;
            wob2_ = ((uBend2_ + (_e160 * 0.26f)) + (cos((_e168 + (_e169 * 1.1f))) * 0.1f));
            let _e178 = px;
            let _e179 = px;
            let _e182 = tSpeed1_;
            let _e186 = wob1_;
            a = (sin((vec2<f32>(_e178, (_e179 + HALF_PI)) + vec2(_e182))) * _e186);
            let _e189 = px;
            let _e190 = px;
            let _e193 = tSpeed2_;
            let _e197 = wob2_;
            b = (cos((vec2<f32>(_e189, (_e190 + HALF_PI)) + vec2(_e193))) * _e197);
            let _e200 = px;
            cut = (_e200 + uThickness);
            let _e204 = cut;
            let _e205 = p;
            let _e207 = a;
            k.x = max(_e204, (length((_e205.yz - _e207)) - uThickness));
            let _e213 = cut;
            let _e214 = p;
            let _e216 = b;
            k.y = max(_e213, (length((_e214.yz - _e216)) - uThickness));
            let _e221 = s;
            let _e222 = k;
            let _e224 = k;
            s = min(_e221, min(_e222.x, _e224.y));
            let _e228 = s;
            let _e231 = d;
            if ((_e228 < 0.001f) || (_e231 > 300f)) {
                break;
            }
            let _e235 = d;
            let _e236 = s;
            d = (_e235 + (_e236 * 0.7f));
        }
        continuing {
            let _e105 = i;
            i = (_e105 + 1i);
        }
    }
    let _e240 = d;
    let _e243 = s;
    let _e244 = d;
    let _e248 = k;
    raw = max((vec3((cos((_e240 * TAU)) - (_e243 * sqrt(_e244)))) - vec3<f32>(_e248.x, _e248.y, 0f)), vec3(0f));
    let _e259 = raw;
    let _e261 = raw;
    let _e263 = raw;
    field = max(_e259.x, max(_e261.y, _e263.z));
    let _e268 = raw;
    let _e270 = raw;
    let _e274 = (_e270.yz + vec2(0.1f));
    raw.y = _e274.x;
    raw.z = _e274.y;
    let _e279 = raw;
    let _e282 = raw;
    let _e287 = raw;
    let _e288 = raw;
    raw = (((_e279 * 0.4f) + (_e282.zxy * 0.6f)) + (_e287 * _e288));
    let _e291 = raw;
    lum = dot(_e291, vec3<f32>(0.299f, 0.587f, 0.114f));
    let _e300 = k;
    w1_ = (max(0f, (1f - (_e300.x * 2f))) + 0.0001f);
    let _e311 = k;
    w2_ = (max(0f, (1f - (_e311.y * 2f))) + 0.0001f);
    let _e320 = w1_;
    let _e322 = w2_;
    let _e325 = w1_;
    let _e326 = w2_;
    base = (((uColor1_ * _e320) + (uColor2_ * _e322)) / vec3((_e325 + _e326)));
    let _e333 = field;
    soft = smoothstep(0.03f, 0.36f, _e333);
    let _e338 = field;
    hot = smoothstep(0.32f, 0.8f, _e338);
    let _e341 = base;
    let _e342 = lum;
    let _e346 = soft;
    let _e348 = base;
    let _e354 = hot;
    light = ((((_e341 * _e342) * 2.6f) * _e346) + (((mix(_e348, vec3(1f), vec3(0.55f)) * _e354) * uCore) * 2f));
    let _e361 = light;
    let _e362 = (_e361 * uRange);
    let _e363 = field;
    return vec4<f32>(_e362.x, _e362.y, _e362.z, _e363);
}

fn main_1() {
    let _e22 = gl_FragCoord_1;
    let _e27 = sceneU.v[3];
    let _e30 = traceLight((_e22.xy * _e27.xy));
    fragColor = _e30;
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e42 = fragColor;
    return FragmentOutput(_e42);
}
