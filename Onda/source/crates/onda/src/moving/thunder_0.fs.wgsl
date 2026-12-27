struct U {
    v: array<vec4<f32>, 11>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uColor: vec3<f32> = vec3<f32>(0.41960785f, 0.49019608f, 1f);
const uIntensity: f32 = 1f;
const uSize: f32 = 1f;
const uThickness: f32 = 1f;
const uGlow: f32 = 1f;
const uFlicker: f32 = 0.6f;
const uBranches: f32 = 0.5f;
const uXOffset: f32 = 0f;
const uAngle: f32 = 0f;
const uSpread: f32 = 0.8f;
const uBolts: i32 = 2i;
const uFlash: f32 = 0f;
const uIntro: f32 = 1f;
const uLight: f32 = 0f;
const uFade: f32 = 0f;
const uOpacity: f32 = 1f;
const uPointer: vec4<f32> = vec4<f32>(9f, 9f, 0f, 1f);
const TAU: f32 = 6.2831855f;
const PERIOD: f32 = 8f;
const WARP: f32 = 2.1f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> gDrift: vec2<f32>;
var<private> gWidth: f32;
var<private> gCore: f32;
var<private> gPixel: f32;
var<private> gl_FragCoord_1: vec4<f32>;

fn square(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e22 = x_1;
    let _e23 = x_1;
    return (_e22 * _e23);
}

fn hash22_(p: vec2<f32>) -> vec2<f32> {
    var p_1: vec2<f32>;
    var p3_: vec3<f32>;

    p_1 = p;
    let _e26 = p_1;
    p3_ = fract((vec3<f32>(_e26.xyx) * vec3<f32>(0.1031f, 0.103f, 0.0973f)));
    let _e36 = p3_;
    let _e37 = p3_;
    let _e38 = p3_;
    p3_ = (_e36 + vec3(dot(_e37, (_e38.yzx + vec3(33.33f)))));
    let _e46 = p3_;
    let _e48 = p3_;
    let _e51 = p3_;
    return ((fract(((_e46.xx + _e48.yz) * _e51.zy)) * 2f) - vec2(1f));
}

fn hash11_(p_2: f32) -> f32 {
    var p_3: f32;

    p_3 = p_2;
    let _e26 = p_3;
    p_3 = fract((_e26 * 0.1031f));
    let _e30 = p_3;
    let _e31 = p_3;
    p_3 = (_e30 * (_e31 + 33.33f));
    let _e35 = p_3;
    let _e36 = p_3;
    let _e37 = p_3;
    p_3 = (_e35 * (_e36 + _e37));
    let _e40 = p_3;
    return fract(_e40);
}

fn gnoise(p_4: vec2<f32>, period: f32) -> f32 {
    var p_5: vec2<f32>;
    var period_1: f32;
    var i: vec2<f32>;
    var f: vec2<f32>;
    var u: vec2<f32>;
    var a: f32;
    var b: f32;
    var c: f32;
    var d: f32;

    p_5 = p_4;
    period_1 = period;
    let _e28 = p_5;
    i = floor(_e28);
    let _e31 = p_5;
    f = fract(_e31);
    let _e34 = f;
    let _e35 = f;
    let _e37 = f;
    let _e39 = f;
    let _e40 = f;
    u = (((_e34 * _e35) * _e37) * ((_e39 * ((_e40 * 6f) - vec2(15f))) + vec2(10f)));
    let _e52 = i;
    let _e53 = period_1;
    let _e54 = vec2(_e53);
    let _e59 = hash22_((_e52 - (floor((_e52 / _e54)) * _e54)));
    let _e60 = f;
    a = dot(_e59, _e60);
    let _e63 = i;
    let _e67 = (_e63 + vec2<f32>(1f, 0f));
    let _e68 = period_1;
    let _e69 = vec2(_e68);
    let _e74 = hash22_((_e67 - (floor((_e67 / _e69)) * _e69)));
    let _e75 = f;
    b = dot(_e74, (_e75 - vec2<f32>(1f, 0f)));
    let _e82 = i;
    let _e86 = (_e82 + vec2<f32>(0f, 1f));
    let _e87 = period_1;
    let _e88 = vec2(_e87);
    let _e93 = hash22_((_e86 - (floor((_e86 / _e88)) * _e88)));
    let _e94 = f;
    c = dot(_e93, (_e94 - vec2<f32>(0f, 1f)));
    let _e101 = i;
    let _e105 = (_e101 + vec2<f32>(1f, 1f));
    let _e106 = period_1;
    let _e107 = vec2(_e106);
    let _e112 = hash22_((_e105 - (floor((_e105 / _e107)) * _e107)));
    let _e113 = f;
    d = dot(_e112, (_e113 - vec2<f32>(1f, 1f)));
    let _e120 = a;
    let _e121 = b;
    let _e122 = u;
    let _e125 = c;
    let _e126 = d;
    let _e127 = u;
    let _e130 = u;
    return mix(mix(_e120, _e121, _e122.x), mix(_e125, _e126, _e127.x), _e130.y);
}

fn fbm(p_6: vec2<f32>, octaves: i32) -> f32 {
    var p_7: vec2<f32>;
    var octaves_1: i32;
    var value: f32 = 0f;
    var amplitude: f32 = 0.5f;
    var period_2: f32 = PERIOD;
    var i_1: i32 = 0i;

    p_7 = p_6;
    octaves_1 = octaves;
    loop {
        let _e35 = i_1;
        if !((_e35 < 8i)) {
            break;
        }
        {
            let _e42 = i_1;
            let _e43 = octaves_1;
            if (_e42 >= _e43) {
                break;
            }
            let _e45 = value;
            let _e46 = amplitude;
            let _e47 = p_7;
            let _e48 = period_2;
            let _e49 = gnoise(_e47, _e48);
            value = (_e45 + (_e46 * _e49));
            let _e52 = p_7;
            p_7 = ((_e52 * 2f) + vec2<f32>(17f, 31f));
            let _e59 = period_2;
            period_2 = (_e59 * 2f);
            let _e62 = amplitude;
            amplitude = (_e62 * 0.5f);
        }
        continuing {
            let _e39 = i_1;
            i_1 = (_e39 + 1i);
        }
    }
    let _e65 = value;
    return _e65;
}

fn warpField(q: vec2<f32>, base: f32, reach: f32, octaves_2: i32) -> f32 {
    var q_1: vec2<f32>;
    var base_1: f32;
    var reach_1: f32;
    var octaves_3: i32;
    var value_1: f32 = 0f;
    var amplitude_1: f32 = 0.5f;
    var period_3: f32 = PERIOD;
    var i_2: i32 = 0i;
    var weight: f32;
    var estimate: f32;

    q_1 = q;
    base_1 = base;
    reach_1 = reach;
    octaves_3 = octaves_2;
    loop {
        let _e39 = i_2;
        if !((_e39 < 8i)) {
            break;
        }
        {
            let _e46 = i_2;
            let _e47 = octaves_3;
            if (_e46 >= _e47) {
                break;
            }
            weight = 1f;
            let _e51 = i_2;
            if (_e51 >= 3i) {
                {
                    let _e54 = base_1;
                    let _e55 = value_1;
                    estimate = abs((_e54 + (_e55 * WARP)));
                    let _e61 = reach_1;
                    let _e64 = reach_1;
                    let _e65 = estimate;
                    weight = (1f - smoothstep((_e61 * 0.6f), _e64, _e65));
                    let _e68 = weight;
                    if (_e68 <= 0f) {
                        break;
                    }
                    let _e71 = reach_1;
                    reach_1 = (_e71 * 0.62f);
                }
            }
            let _e74 = value_1;
            let _e75 = amplitude_1;
            let _e76 = q_1;
            let _e77 = period_3;
            let _e78 = gnoise(_e76, _e77);
            let _e80 = weight;
            value_1 = (_e74 + ((_e75 * _e78) * _e80));
            let _e83 = q_1;
            q_1 = ((_e83 * 2f) + vec2<f32>(17f, 31f));
            let _e90 = period_3;
            period_3 = (_e90 * 2f);
            let _e93 = amplitude_1;
            amplitude_1 = (_e93 * 0.5f);
        }
        continuing {
            let _e43 = i_2;
            i_2 = (_e43 + 1i);
        }
    }
    let _e96 = value_1;
    return (_e96 * WARP);
}

fn flicker(seed: f32) -> f32 {
    var seed_1: f32;
    var steady: f32;
    var burst: f32 = 0f;
    var j: i32 = 0i;
    var at: f32;
    var since: f32;

    seed_1 = seed;
    let _e31 = sceneU.v[2];
    let _e35 = seed_1;
    let _e43 = sceneU.v[2];
    let _e47 = seed_1;
    steady = (0.82f + ((0.18f * sin((TAU * ((_e31.x * 13f) + _e35)))) * sin((TAU * ((_e43.x * 7f) + (_e47 * 1.7f))))));
    loop {
        let _e60 = j;
        if !((_e60 < 3i)) {
            break;
        }
        {
            let _e67 = seed_1;
            let _e70 = j;
            let _e75 = hash11_(((_e67 * 17f) + (f32(_e70) * 5.3f)));
            at = _e75;
            let _e80 = sceneU.v[2];
            let _e82 = at;
            since = (fract((_e80.x - _e82)) * 10f);
            let _e88 = burst;
            let _e89 = since;
            let _e96 = since;
            burst = (_e88 + (exp((-(_e89) * 7f)) * (0.75f + (0.45f * sin((_e96 * 70f))))));
        }
        continuing {
            let _e64 = j;
            j = (_e64 + 1i);
        }
    }
    let _e105 = steady;
    let _e106 = burst;
    return mix(1f, (_e105 + (_e106 * 0.9f)), uFlicker);
}

fn glow(d_1: f32, width: f32) -> f32 {
    var d_2: f32;
    var width_1: f32;
    var reach_2: f32;

    d_2 = d_1;
    width_1 = width;
    let _e28 = d_2;
    let _e29 = width_1;
    reach_2 = (_e28 / (_e29 * 3.5f));
    let _e34 = width_1;
    let _e35 = d_2;
    let _e36 = width_1;
    let _e42 = reach_2;
    let _e43 = reach_2;
    return ((_e34 / (_e35 + (_e36 * 0.08f))) / (1f + (_e42 * _e43)));
}

fn bolt(p_8: vec2<f32>, offset: vec2<f32>, seed_2: f32, pinned: f32, front: f32, strength: f32, branches: f32, blink: f32, branchGain: f32, range: vec2<f32>, heat: f32, octaves_4: i32) -> vec3<f32> {
    var p_9: vec2<f32>;
    var offset_1: vec2<f32>;
    var seed_3: f32;
    var pinned_1: f32;
    var front_1: f32;
    var strength_1: f32;
    var branches_1: f32;
    var blink_1: f32;
    var branchGain_1: f32;
    var range_1: vec2<f32>;
    var heat_1: f32;
    var octaves_5: i32;
    var q_2: vec2<f32>;
    var local: f32;
    var pin: f32;
    var warp: f32;
    var local_1: f32;
    var crackle: f32;
    var x_2: f32;
    var d_3: f32;
    var energy: f32;
    var core: f32;
    var line: f32;
    var k: i32 = 0i;
    var order: f32;
    var h: f32;
    var start: f32;
    var span: f32;
    var along: f32;
    var local_2: f32;
    var side: f32;
    var slope: f32;
    var offset_2: f32;
    var gain: f32;
    var window: f32;
    var shown: f32;
    var jq: vec2<f32>;
    var jag: f32;
    var bd: f32;
    var taper: f32;

    p_9 = p_8;
    offset_1 = offset;
    seed_3 = seed_2;
    pinned_1 = pinned;
    front_1 = front;
    strength_1 = strength;
    branches_1 = branches;
    blink_1 = blink;
    branchGain_1 = branchGain;
    range_1 = range;
    heat_1 = heat;
    octaves_5 = octaves_4;
    let _e52 = p_9;
    let _e54 = gDrift;
    let _e56 = offset_1;
    q_2 = (((_e52 * uSize) + _e54) + _e56);
    let _e59 = pinned_1;
    if (_e59 > 0.5f) {
        let _e62 = gDrift;
        let _e63 = offset_1;
        let _e65 = octaves_5;
        let _e66 = fbm((_e62 + _e63), _e65);
        local = (_e66 * WARP);
    } else {
        local = 0f;
    }
    let _e70 = local;
    pin = _e70;
    let _e72 = q_2;
    let _e73 = p_9;
    let _e75 = pin;
    let _e82 = octaves_5;
    let _e83 = warpField(_e72, (_e73.x - _e75), 1.3f, _e82);
    let _e84 = pin;
    warp = (_e83 - _e84);
    let _e87 = heat_1;
    if (_e87 > 0.001f) {
        let _e90 = heat_1;
        let _e93 = q_2;
        let _e103 = gnoise(((_e93 * 9f) + vec2<f32>(41f, 7f)), 72f);
        local_1 = ((_e90 * 0.012f) * _e103);
    } else {
        local_1 = 0f;
    }
    let _e107 = local_1;
    crackle = _e107;
    let _e109 = p_9;
    let _e111 = warp;
    let _e113 = crackle;
    x_2 = ((_e109.x + _e111) + _e113);
    let _e116 = x_2;
    let _e117 = front_1;
    let _e118 = p_9;
    d_3 = length(vec2<f32>(_e116, max((_e117 - _e118.y), 0f)));
    let _e126 = d_3;
    let _e127 = gWidth;
    let _e129 = heat_1;
    let _e134 = glow(_e126, (_e127 * (1f + (_e129 * 0.6f))));
    let _e135 = strength_1;
    energy = (_e134 * _e135);
    let _e139 = gCore;
    let _e140 = gPixel;
    let _e142 = gCore;
    let _e143 = gPixel;
    let _e145 = d_3;
    let _e148 = strength_1;
    core = ((1f - smoothstep((_e139 - _e140), (_e142 + _e143), _e145)) * min(_e148, 1.6f));
    let _e153 = d_3;
    let _e154 = gWidth;
    let _e157 = glow(_e153, (_e154 * 0.55f));
    let _e158 = strength_1;
    line = (_e157 * _e158);
    loop {
        let _e163 = k;
        if !((_e163 < 6i)) {
            break;
        }
        {
            let _e170 = k;
            order = (f32(_e170) + 0.5f);
            let _e175 = order;
            let _e176 = branches_1;
            let _e177 = heat_1;
            if (_e175 > (_e176 + (_e177 * 2f))) {
                break;
            }
            let _e182 = seed_3;
            let _e185 = k;
            h = ((_e182 * 31f) + (f32(_e185) * 13.7f));
            let _e191 = range_1;
            let _e193 = range_1;
            let _e195 = h;
            let _e196 = hash11_(_e195);
            start = mix(_e191.x, _e193.y, _e196);
            let _e201 = h;
            let _e204 = hash11_((_e201 + 3f));
            span = mix(0.22f, 0.7f, _e204);
            let _e207 = pinned_1;
            if (_e207 > 0.5f) {
                let _e210 = span;
                let _e211 = start;
                span = min(_e210, max((_e211 - 0.04f), 0.06f));
            }
            let _e217 = start;
            let _e218 = p_9;
            let _e221 = span;
            along = ((_e217 - _e218.y) / _e221);
            let _e224 = along;
            let _e227 = along;
            if ((_e224 <= 0f) || (_e227 >= 1f)) {
                continue;
            }
            let _e231 = h;
            let _e234 = hash11_((_e231 + 1f));
            if (_e234 > 0.5f) {
                local_2 = 1f;
            } else {
                local_2 = -1f;
            }
            let _e241 = local_2;
            side = _e241;
            let _e245 = h;
            let _e248 = hash11_((_e245 + 2f));
            slope = mix(0.35f, 1.15f, _e248);
            let _e251 = x_2;
            let _e252 = side;
            let _e253 = slope;
            let _e255 = start;
            let _e256 = p_9;
            offset_2 = (_e251 - ((_e252 * _e253) * (_e255 - _e256.y)));
            let _e262 = offset_2;
            let _e265 = along;
            let _e268 = gWidth;
            if ((abs(_e262) - (0.12f * _e265)) > (_e268 * 13f)) {
                continue;
            }
            let _e272 = branchGain_1;
            gain = _e272;
            let _e274 = blink_1;
            if (_e274 > 0.5f) {
                {
                    let _e280 = sceneU.v[2];
                    let _e284 = h;
                    let _e287 = hash11_((_e284 + 4f));
                    window = fract(((_e280.x * 3f) + _e287));
                    let _e293 = window;
                    let _e298 = window;
                    shown = (smoothstep(0f, 0.03f, _e293) * (1f - smoothstep(0.3f, 0.42f, _e298)));
                    let _e303 = gain;
                    let _e304 = shown;
                    let _e305 = heat_1;
                    gain = (_e303 * max(_e304, (_e305 * 0.8f)));
                    let _e310 = gain;
                    if (_e310 <= 0.001f) {
                        continue;
                    }
                    let _e313 = gain;
                    let _e314 = seed_3;
                    let _e315 = order;
                    let _e317 = flicker((_e314 + _e315));
                    gain = (_e313 * _e317);
                }
            }
            let _e319 = gain;
            if (_e319 <= 0.001f) {
                continue;
            }
            let _e322 = q_2;
            let _e325 = order;
            let _e328 = order;
            jq = ((_e322 * 3f) + vec2<f32>((_e325 * 11f), (_e328 * 5f)));
            let _e334 = jq;
            let _e338 = gnoise(_e334, 24f);
            let _e341 = jq;
            let _e351 = gnoise(((_e341 * 3f) + vec2<f32>(5f, 9f)), 72f);
            let _e355 = along;
            jag = (((_e338 * 0.12f) + (_e351 * 0.035f)) * _e355);
            let _e358 = offset_2;
            let _e359 = jag;
            bd = abs((_e358 - _e359));
            let _e364 = along;
            let _e370 = along;
            let _e373 = front_1;
            let _e374 = front_1;
            let _e377 = p_9;
            taper = ((pow((1f - _e364), 1.6f) * smoothstep(0f, 0.2f, _e370)) * smoothstep(_e373, (_e374 + 0.08f), _e377.y));
            let _e382 = energy;
            let _e383 = bd;
            let _e384 = gWidth;
            let _e387 = glow(_e383, (_e384 * 0.4f));
            let _e388 = taper;
            let _e390 = gain;
            energy = (_e382 + ((_e387 * _e388) * _e390));
            let _e393 = line;
            let _e394 = bd;
            let _e395 = gWidth;
            let _e398 = glow(_e394, (_e395 * 0.2f));
            let _e399 = taper;
            let _e401 = gain;
            line = (_e393 + ((_e398 * _e399) * _e401));
            let _e404 = core;
            let _e406 = gCore;
            let _e409 = gPixel;
            let _e411 = gCore;
            let _e414 = gPixel;
            let _e416 = bd;
            let _e419 = taper;
            let _e421 = gain;
            core = (_e404 + ((((1f - smoothstep(((_e406 * 0.6f) - _e409), ((_e411 * 0.6f) + _e414), _e416)) * _e419) * min(_e421, 1f)) * 0.8f));
        }
        continuing {
            let _e167 = k;
            k = (_e167 + 1i);
        }
    }
    let _e428 = energy;
    let _e429 = core;
    let _e430 = line;
    return vec3<f32>(_e428, _e429, _e430);
}

fn run() {
    var uv: vec2<f32>;
    var ca: f32 = 1f;
    var sa: f32 = 0f;
    var turn: mat2x2<f32>;
    var local_3: vec2<f32>;
    var pointer: vec2<f32>;
    var toPointer: vec2<f32>;
    var heat_2: f32;
    var local_4: i32;
    var octaves_6: i32;
    var energy_1: f32 = 0f;
    var core_1: f32 = 0f;
    var line_1: f32 = 0f;
    var b_1: i32 = 0i;
    var seed_4: f32;
    var lane: f32;
    var p_10: vec2<f32>;
    var near: f32;
    var lean: f32;
    var local_5: f32;
    var reveal: f32;
    var strength_2: f32;
    var hit: vec3<f32>;
    var j_1: i32 = 0i;
    var strike: vec4<f32>;
    var info: vec4<f32>;
    var p_11: vec2<f32>;
    var hit_1: vec3<f32>;
    var e: f32;
    var hot: f32;
    var edge: vec2<f32>;
    var local_6: f32;
    var fade: f32;
    var rgb: vec3<f32>;
    var alpha: f32;
    var stroke: f32;
    var halo: f32;
    var ink: vec3<f32> = vec3<f32>(0.34407842f, 0.4019608f, 0.82f);
    var lit: vec3<f32>;
    var keep: f32;

    let _e30 = gl_FragCoord_1;
    let _e36 = sceneU.v[1];
    let _e42 = sceneU.v[1];
    uv = (((2f * _e30.xy) - _e36.xy) / vec2(_e42.y));
    let _e52 = sceneU.v[1];
    gPixel = (2f / _e52.y);
    let _e61 = sceneU.v[2];
    gDrift = (vec2(8f) * _e61.x);
    gWidth = 0.07f;
    gCore = 0.0032f;
    let _e76 = ca;
    let _e77 = sa;
    let _e79 = sa;
    let _e80 = ca;
    turn = mat2x2<f32>(vec2<f32>(_e76, -(_e77)), vec2<f32>(_e79, _e80));
    let _e85 = turn;
    let _e86 = uv;
    local_3 = (_e85 * _e86);
    let _e89 = turn;
    pointer = (_e89 * vec2<f32>(9f, 9f));
    let _e98 = uv;
    toPointer = (_e98 - vec2<f32>(9f, 9f));
    let _e112 = toPointer;
    let _e113 = toPointer;
    heat_2 = (0f * exp((-(dot(_e112, _e113)) / 0.09f)));
    let _e124 = sceneU.v[1];
    if (_e124.y > 1400f) {
        local_4 = 8i;
    } else {
        local_4 = 7i;
    }
    let _e132 = local_4;
    octaves_6 = _e132;
    loop {
        let _e142 = b_1;
        if !((_e142 < 4i)) {
            break;
        }
        {
            let _e149 = b_1;
            if (_e149 >= uBolts) {
                break;
            }
            let _e151 = b_1;
            seed_4 = ((f32(_e151) * 7.13f) + 0.37f);
            let _e158 = b_1;
            lane = (uXOffset + ((f32(_e158) - 0.5f) * uSpread));
            let _e170 = local_3;
            let _e171 = lane;
            p_10 = (_e170 - vec2<f32>(_e171, 0f));
            let _e176 = pointer;
            let _e178 = lane;
            let _e180 = square((_e176.x - _e178));
            near = exp((-(_e180) / 0.5f));
            let _e197 = near;
            let _e199 = p_10;
            let _e201 = pointer;
            let _e204 = square((_e199.y - _e201.y));
            lean = ((0f * _e197) * exp((-(_e204) / 0.14f)));
            let _e212 = p_10;
            let _e214 = lean;
            let _e215 = pointer;
            let _e217 = lane;
            p_10.x = (_e212.x - ((_e214 * clamp((_e215.x - _e217), -0.45f, 0.45f)) * 0.55f));
            if true {
                local_5 = 1f;
            } else {
                let _e233 = uv;
                local_5 = smoothstep(0f, 0.08f, (_e233.y - -1.3000001f));
            }
            let _e243 = local_5;
            reveal = _e243;
            let _e245 = seed_4;
            let _e246 = flicker(_e245);
            let _e247 = reveal;
            let _e250 = heat_2;
            strength_2 = (((_e246 * _e247) * (1f + (_e250 * 1.4f))) * 1f);
            let _e260 = p_10;
            let _e261 = b_1;
            let _e265 = b_1;
            let _e270 = seed_4;
            let _e274 = strength_2;
            let _e279 = reveal;
            let _e284 = heat_2;
            let _e285 = octaves_6;
            let _e286 = bolt(_e260, vec2<f32>((f32(_e261) * 3f), (f32(_e265) * 5f)), _e270, 0f, -1000f, _e274, 3f, 1f, _e279, vec2<f32>(-0.75f, 0.9f), _e284, _e285);
            hit = _e286;
            let _e288 = energy_1;
            let _e289 = hit;
            energy_1 = (_e288 + _e289.x);
            let _e292 = core_1;
            let _e293 = hit;
            core_1 = (_e292 + _e293.y);
            let _e296 = line_1;
            let _e297 = hit;
            line_1 = (_e296 + _e297.z);
        }
        continuing {
            let _e146 = b_1;
            b_1 = (_e146 + 1i);
        }
    }
    loop {
        let _e302 = j_1;
        if !((_e302 < 4i)) {
            break;
        }
        {
            let _e310 = j_1;
            let _e315 = sceneU.v[(3i + i32(_e310))];
            strike = _e315;
            let _e317 = strike;
            if (_e317.w <= 0.001f) {
                continue;
            }
            let _e322 = j_1;
            let _e327 = sceneU.v[(7i + i32(_e322))];
            info = _e327;
            let _e329 = local_3;
            let _e330 = turn;
            let _e331 = strike;
            p_11 = (_e329 - (_e330 * _e331.xy));
            let _e336 = p_11;
            let _e338 = strike;
            if (_e336.y < (_e338.z - 1.6f)) {
                continue;
            }
            let _e343 = p_11;
            let _e344 = info;
            let _e348 = info;
            let _e353 = info;
            let _e356 = strike;
            let _e358 = strike;
            let _e364 = strike;
            let _e367 = info;
            let _e370 = heat_2;
            let _e371 = octaves_6;
            let _e372 = bolt(_e343, vec2<f32>((_e344.x * 0.731f), (_e348.x * 1.377f)), _e353.x, 1f, _e356.z, _e358.w, 3f, 0f, _e364.w, vec2<f32>(0.12f, _e367.y), _e370, _e371);
            hit_1 = _e372;
            let _e374 = energy_1;
            let _e375 = hit_1;
            let _e377 = info;
            let _e379 = strike;
            let _e382 = p_11;
            let _e384 = gWidth;
            let _e387 = glow(length(_e382), (_e384 * 0.5f));
            energy_1 = (_e374 + (_e375.x + (((_e377.z * _e379.w) * _e387) * 0.12f)));
            let _e393 = core_1;
            let _e394 = hit_1;
            core_1 = (_e393 + _e394.y);
            let _e397 = line_1;
            let _e398 = hit_1;
            line_1 = (_e397 + _e398.z);
        }
        continuing {
            let _e306 = j_1;
            j_1 = (_e306 + 1i);
        }
    }
    let _e401 = energy_1;
    e = ((_e401 * uIntensity) * 0.6f);
    let _e406 = core_1;
    let _e409 = e;
    hot = clamp((_e406 + (smoothstep(6f, 20f, _e409) * 0.55f)), 0f, 1f);
    let _e418 = gl_FragCoord_1;
    let _e423 = sceneU.v[1];
    let _e425 = gl_FragCoord_1;
    let _e432 = sceneU.v[1];
    edge = (min(_e418.xy, (_e423.xy - _e425.xy)) / vec2(((_e432.y * 0.0001f) * 0.5f)));
    if false {
        let _e449 = edge;
        let _e454 = edge;
        local_6 = (smoothstep(0f, 1f, _e449.x) * smoothstep(0f, 1f, _e454.y));
    } else {
        local_6 = 1f;
    }
    let _e460 = local_6;
    fade = _e460;
    if false {
        {
            let _e469 = line_1;
            stroke = smoothstep(1f, 3.6f, (_e469 * uIntensity));
            let _e474 = e;
            halo = (1f - exp((-(_e474) * 0.35f)));
            let _e492 = stroke;
            let _e493 = halo;
            alpha = clamp((_e492 + (_e493 * 0.15f)), 0f, 1f);
            let _e500 = ink;
            let _e503 = hot;
            let _e508 = alpha;
            rgb = (mix(_e500, vec3(1f), vec3((_e503 * 0.85f))) * _e508);
        }
    } else {
        {
            let _e520 = e;
            lit = (vec3(1f) - exp(((vec3<f32>(-0.41960785f, -0.49019608f, -1f) * _e520) * 0.9f)));
            let _e528 = lit;
            let _e531 = hot;
            rgb = mix(_e528, vec3(1f), vec3(_e531));
            let _e534 = rgb;
            let _e536 = rgb;
            let _e538 = rgb;
            alpha = clamp(max(_e534.x, max(_e536.y, _e538.z)), 0f, 1f);
        }
    }
    let _e545 = fade;
    keep = (_e545 * uOpacity);
    let _e548 = rgb;
    let _e549 = keep;
    let _e550 = (_e548 * _e549);
    let _e551 = alpha;
    let _e552 = keep;
    fragColor = vec4<f32>(_e550.x, _e550.y, _e550.z, (_e551 * _e552));
    return;
}

fn main_1() {
    var c_1: vec3<f32>;

    run();
    let _e29 = fragColor;
    let _e35 = sceneU.v[0];
    c_1 = clamp((_e29.xyz * (1f + _e35.x)), vec3(0f), vec3(1f));
    let _e45 = c_1;
    let _e46 = fragColor;
    fragColor = vec4<f32>(_e45.x, _e45.y, _e45.z, _e46.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e56 = fragColor;
    return FragmentOutput(_e56);
}
