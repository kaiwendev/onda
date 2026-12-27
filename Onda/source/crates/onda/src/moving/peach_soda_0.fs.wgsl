struct U {
    v: array<vec4<f32>, 16>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uColorCount: f32 = 5f;
const uBackground: vec4<f32> = vec4<f32>(0f, 0f, 0f, 0f);
const uOrigin: vec2<f32> = vec2<f32>(0.5f, 0.08f);
const uScale: f32 = 1f;
const uAngle: f32 = 0f;
const uSpacing: f32 = 1f;
const uSpread: f32 = 1f;
const uStretch: f32 = 0.68f;
const uSharpness: f32 = 1f;
const uHeat: f32 = 1f;
const uFill: f32 = 0.3f;
const uHaze: f32 = 0.025f;
const uGrain: f32 = 0.15f;
const uShimmer: f32 = 0f;
const uCursor: vec4<f32> = vec4<f32>(0f, 0.42f, 0f, 0f);
const uDrag: vec2<f32> = vec2<f32>(0f, 0f);
const uIntro: vec2<f32> = vec2<f32>(1000f, 0f);
const uFade: f32 = 0f;
const uOpacity: f32 = 1f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn square(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e25 = x_1;
    let _e26 = x_1;
    return (_e25 * _e26);
}

fn hashu(x_2: u32) -> u32 {
    var x_3: u32;

    x_3 = x_2;
    let _e25 = x_3;
    let _e26 = x_3;
    x_3 = (_e25 ^ (_e26 >> 16u));
    let _e30 = x_3;
    x_3 = (_e30 * 2146121005u);
    let _e33 = x_3;
    let _e34 = x_3;
    x_3 = (_e33 ^ (_e34 >> 15u));
    let _e38 = x_3;
    x_3 = (_e38 * 2221713035u);
    let _e41 = x_3;
    let _e42 = x_3;
    x_3 = (_e41 ^ (_e42 >> 16u));
    let _e46 = x_3;
    return _e46;
}

fn hash12_(p: vec2<f32>) -> f32 {
    var p_1: vec2<f32>;
    var c: vec2<i32>;
    var h: u32;

    p_1 = p;
    let _e25 = p_1;
    c = vec2<i32>(floor(_e25));
    let _e29 = c;
    let _e34 = c;
    let _e39 = hashu((u32(_e34.y) + 2135587861u));
    let _e41 = hashu(((u32(_e29.x) * 2654435769u) ^ _e39));
    h = _e41;
    let _e43 = h;
    return (f32(_e43) / 4294967300f);
}

fn speckle(p_2: vec2<f32>) -> f32 {
    var p_3: vec2<f32>;
    var c_1: vec2<i32>;
    var h_1: u32;

    p_3 = p_2;
    let _e25 = p_3;
    c_1 = vec2<i32>(floor(_e25));
    let _e29 = c_1;
    let _e34 = c_1;
    let _e42 = sceneU.v[11];
    let _e48 = hashu(((u32(_e34.y) + 2135587861u) + (u32(_e42.x) * 1663821227u)));
    let _e50 = hashu(((u32(_e29.x) * 2654435769u) ^ _e48));
    h_1 = _e50;
    let _e52 = h_1;
    return (f32(_e52) / 4294967300f);
}

fn noise(p_4: vec2<f32>) -> f32 {
    var p_5: vec2<f32>;
    var i: vec2<f32>;
    var f: vec2<f32>;
    var a: f32;
    var b: f32;
    var c_2: f32;
    var d: f32;

    p_5 = p_4;
    let _e25 = p_5;
    i = floor(_e25);
    let _e28 = p_5;
    f = fract(_e28);
    let _e31 = f;
    let _e32 = f;
    let _e36 = f;
    f = ((_e31 * _e32) * (vec2(3f) - (2f * _e36)));
    let _e41 = i;
    let _e42 = hash12_(_e41);
    a = _e42;
    let _e44 = i;
    let _e49 = hash12_((_e44 + vec2<f32>(1f, 0f)));
    b = _e49;
    let _e51 = i;
    let _e56 = hash12_((_e51 + vec2<f32>(0f, 1f)));
    c_2 = _e56;
    let _e58 = i;
    let _e63 = hash12_((_e58 + vec2<f32>(1f, 1f)));
    d = _e63;
    let _e65 = a;
    let _e66 = b;
    let _e67 = f;
    let _e70 = c_2;
    let _e71 = d;
    let _e72 = f;
    let _e75 = f;
    return mix(mix(_e65, _e66, _e67.x), mix(_e70, _e71, _e72.x), _e75.y);
}

fn ramp(v: f32) -> vec4<f32> {
    var v_1: f32;
    var x_4: f32;
    var c_3: vec3<f32> = vec3(0f);
    var keep: f32 = 1f;
    var i_1: i32 = 0i;
    var w: f32;

    v_1 = v;
    let _e25 = v_1;
    x_4 = (clamp(_e25, 0f, 1f) * uColorCount);
    loop {
        let _e38 = i_1;
        if !((_e38 < 8i)) {
            break;
        }
        {
            let _e45 = i_1;
            if (f32(_e45) >= uColorCount) {
                break;
            }
            let _e48 = i_1;
            let _e50 = i_1;
            let _e54 = x_4;
            w = smoothstep(f32(_e48), (f32(_e50) + 1f), _e54);
            let _e57 = c_3;
            let _e59 = i_1;
            let _e64 = sceneU.v[(3i + i32(_e59))];
            let _e66 = w;
            c_3 = mix(_e57, _e64.xyz, vec3(_e66));
            let _e69 = keep;
            let _e71 = w;
            keep = (_e69 * (1f - _e71));
        }
        continuing {
            let _e42 = i_1;
            i_1 = (_e42 + 1i);
        }
    }
    let _e74 = c_3;
    let _e76 = keep;
    return vec4<f32>(_e74.x, _e74.y, _e74.z, (1f - _e76));
}

fn feather(x_5: f32, w_1: f32) -> f32 {
    var x_6: f32;
    var w_2: f32;
    var t: f32;

    x_6 = x_5;
    w_2 = w_1;
    let _e27 = w_2;
    if (_e27 <= 0f) {
        return 1f;
    }
    let _e31 = x_6;
    let _e33 = x_6;
    let _e36 = w_2;
    t = clamp((min(_e31, (1f - _e33)) / _e36), 0f, 1f);
    let _e42 = t;
    let _e43 = t;
    let _e45 = t;
    let _e47 = t;
    let _e48 = t;
    return (((_e42 * _e43) * _e45) * ((_e47 * ((_e48 * 6f) - 15f)) + 10f));
}

fn run() {
    var R: vec2<f32>;
    var uv: vec2<f32>;
    var t_1: f32;
    var P: vec2<f32>;
    var toCursor: vec2<f32>;
    var spot: f32;
    var near: f32;
    var drift: vec2<f32>;
    var n1_: f32;
    var n2_: f32;
    var ca: f32 = 1f;
    var sa: f32 = 0f;
    var Q: vec2<f32>;
    var r: f32;
    var th: f32;
    var rise: f32;
    var u: f32;
    var f_1: f32;
    var local: f32;
    var sp: f32;
    var ang: f32;
    var wave: f32;
    var amp: f32;
    var core: f32;
    var floorv: f32;
    var v_2: f32;
    var k: i32 = 0i;
    var pulse: vec2<f32>;
    var band: f32;
    var ink: vec4<f32>;
    var speck: f32;
    var col: vec3<f32>;
    var col_1: vec3<f32>;

    let _e26 = sceneU.v[1];
    R = max(_e26.xy, vec2(1f));
    let _e33 = gl_FragCoord_1;
    let _e35 = R;
    uv = (_e33.xy / _e35);
    let _e41 = sceneU.v[2];
    t_1 = _e41.x;
    let _e44 = uv;
    let _e46 = R;
    let _e48 = R;
    P = (((_e44 - uOrigin) * vec2<f32>((_e46.x / _e48.y), 1f)) * uScale);
    let _e56 = P;
    toCursor = (_e56 - vec2<f32>(0f, 0.42f));
    let _e65 = toCursor;
    let _e66 = toCursor;
    spot = dot(_e65, _e66);
    let _e69 = spot;
    near = exp((-(_e69) / 0.035f));
    let _e75 = P;
    let _e76 = toCursor;
    let _e83 = near;
    let _e85 = spot;
    P = (_e75 - (((_e76 * 0f) * _e83) + (uDrag * exp((-(_e85) / 0.07f)))));
    if false {
        {
            let _e100 = sceneU.v[12];
            drift = vec2<f32>(0f, -(_e100.x));
            let _e105 = P;
            let _e110 = drift;
            let _e112 = noise(((_e105 * vec2<f32>(6f, 4f)) + _e110));
            let _e114 = P;
            let _e119 = drift;
            let _e126 = noise((((_e114 * vec2<f32>(13f, 9f)) + (_e119 * 1.7f)) + vec2(17f)));
            n1_ = (_e112 + (0.5f * _e126));
            let _e130 = P;
            let _e135 = drift;
            let _e142 = noise((((_e130 * vec2<f32>(5f, 7f)) + (_e135 * 1.3f)) + vec2(31f)));
            n2_ = _e142;
            let _e144 = P;
            let _e146 = n1_;
            let _e151 = n2_;
            P = (_e144 + (uShimmer * vec2<f32>((0.02f * (_e146 - 0.75f)), (0.01f * (_e151 - 0.5f)))));
        }
    }
    let _e164 = ca;
    let _e165 = P;
    let _e168 = sa;
    let _e169 = P;
    let _e173 = sa;
    let _e174 = P;
    let _e177 = ca;
    let _e178 = P;
    P = vec2<f32>(((_e164 * _e165.x) - (_e168 * _e169.y)), ((_e173 * _e174.x) + (_e177 * _e178.y)));
    let _e183 = P;
    Q = (_e183 * vec2<f32>(0.68f, 1f));
    let _e189 = Q;
    r = length(_e189);
    let _e192 = Q;
    let _e194 = Q;
    th = atan2(_e192.x, _e194.y);
    let _e198 = r;
    rise = (pow(max(_e198, 0.0001f), 0.65f) * 6.5f);
    let _e206 = rise;
    let _e208 = t_1;
    u = ((_e206 / uSpacing) - (_e208 * 0.15f));
    let _e213 = u;
    f_1 = fract(_e213);
    let _e216 = f_1;
    if (_e216 < 0.6f) {
        let _e220 = f_1;
        local = ((0.5f * _e220) / 0.6f);
    } else {
        let _e226 = f_1;
        local = (0.5f + ((0.5f * (_e226 - 0.6f)) / 0.4f));
    }
    let _e234 = local;
    sp = _e234;
    let _e236 = th;
    ang = exp(-(pow((abs(_e236) / 0.68f), 2.4f)));
    let _e248 = sp;
    let _e254 = ang;
    wave = pow(sin((3.1415927f * _e248)), ((1.6f + (2.6f * (1f - _e254))) * uSharpness));
    let _e265 = r;
    let _e272 = r;
    let _e279 = r;
    let _e286 = r;
    amp = ((((0.55f + (0.1f * smoothstep(0.14f, 0.28f, _e265))) + (0.1f * smoothstep(0.28f, 0.43f, _e272))) + (0.13f * smoothstep(0.43f, 0.63f, _e279))) + (0.12f * smoothstep(0.63f, 0.85f, _e286)));
    let _e293 = r;
    core = smoothstep(0.02f, 0.12f, _e293);
    let _e296 = amp;
    let _e297 = core;
    amp = (_e296 * _e297);
    let _e301 = r;
    floorv = (uFill * smoothstep(0.45f, 0.85f, _e301));
    let _e305 = amp;
    let _e306 = ang;
    let _e308 = wave;
    let _e310 = floorv;
    v_2 = ((_e305 * _e306) * mix(_e308, 1f, _e310));
    let _e314 = v_2;
    let _e315 = th;
    let _e317 = square((_e315 / uSpread));
    let _e323 = r;
    v_2 = (_e314 + ((uHaze * exp(-(_e317))) * smoothstep(0.03f, 0.3f, _e323)));
    let _e327 = v_2;
    v_2 = (_e327 * uHeat);
    loop {
        let _e331 = k;
        if !((_e331 < 3i)) {
            break;
        }
        {
            let _e339 = k;
            let _e344 = sceneU.v[(13i + i32(_e339))];
            pulse = _e344.xy;
            let _e347 = pulse;
            if (_e347.y <= 0f) {
                continue;
            }
            let _e351 = rise;
            let _e352 = pulse;
            band = (_e351 - _e352.x);
            let _e356 = v_2;
            let _e357 = pulse;
            let _e359 = band;
            let _e361 = band;
            let _e367 = ang;
            let _e369 = core;
            let _e373 = wave;
            v_2 = (_e356 + ((((_e357.y * exp(((-(_e359) * _e361) / 0.2f))) * _e367) * _e369) * mix(0.35f, 1f, _e373)));
        }
        continuing {
            let _e335 = k;
            k = (_e335 + 1i);
        }
    }
    let _e377 = v_2;
    let _e384 = near;
    v_2 = (_e377 * (1f + (0f * _e384)));
    let _e388 = v_2;
    let _e394 = near;
    let _e398 = ang;
    v_2 = (_e388 + (((0f * _e394) * 0.05f) * _e398));
    let _e401 = v_2;
    let _e411 = rise;
    v_2 = (_e401 * (1f - smoothstep(998.9f, 1000f, _e411)));
    let _e415 = v_2;
    let _e419 = rise;
    let _e428 = square((((_e419 - 1000f) + 0.45f) / 0.4f));
    let _e432 = ang;
    let _e434 = core;
    let _e438 = wave;
    v_2 = (_e415 + (((((0f * exp(-(_e428))) * _e432) * _e434) * mix(0.3f, 1f, _e438)) * 0.5f));
    let _e444 = v_2;
    let _e445 = ramp(_e444);
    ink = _e445;
    let _e447 = ink;
    let _e448 = uv;
    let _e453 = feather(_e448.x, 0f);
    let _e454 = uv;
    let _e459 = feather(_e454.y, 0f);
    ink = (_e447 * (_e453 * _e459));
    let _e462 = gl_FragCoord_1;
    let _e464 = speckle(_e462.xy);
    let _e468 = gl_FragCoord_1;
    let _e470 = hash12_(_e468.xy);
    speck = (((_e464 - 0.5f) * uGrain) + ((_e470 - 0.5f) / 255f));
    if false {
        {
            let _e484 = ink;
            let _e493 = ink;
            let _e498 = speck;
            col = ((_e484.xyz + (vec3<f32>(0f, 0f, 0f) * (1f - _e493.w))) + vec3(_e498));
            let _e502 = col;
            let _e507 = clamp(_e502, vec3(0f), vec3(1f));
            fragColor = (vec4<f32>(_e507.x, _e507.y, _e507.z, 1f) * uOpacity);
            return;
        }
    }
    let _e514 = ink;
    let _e516 = speck;
    let _e517 = ink;
    col_1 = (_e514.xyz + vec3((_e516 * _e517.w)));
    let _e523 = col_1;
    let _e525 = ink;
    let _e529 = clamp(_e523, vec3(0f), vec3(_e525.w));
    let _e530 = ink;
    fragColor = (vec4<f32>(_e529.x, _e529.y, _e529.z, _e530.w) * uOpacity);
    return;
}

fn main_1() {
    var c_4: vec3<f32>;
    var l: f32;

    run();
    let _e24 = fragColor;
    let _e30 = sceneU.v[0];
    c_4 = clamp((_e24.xyz * (1f + _e30.x)), vec3(0f), vec3(1f));
    let _e40 = c_4;
    l = dot(_e40, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e47 = c_4;
    let _e48 = l;
    let _e49 = l;
    let _e57 = l;
    c_4 = (_e47 * ((_e48 - (max((_e49 - 0.42f), 0f) * 0.62f)) / max(_e57, 0.001f)));
    let _e62 = c_4;
    let _e63 = fragColor;
    fragColor = vec4<f32>(_e62.x, _e62.y, _e62.z, _e63.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e46 = fragColor;
    return FragmentOutput(_e46);
}
