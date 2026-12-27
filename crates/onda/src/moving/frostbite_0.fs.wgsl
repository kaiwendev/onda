struct U {
    v: array<vec4<f32>, 8>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uStopCount: i32 = 3i;
const uAmplitude: f32 = 1.2f;
const uBlend: f32 = 0.5f;
const uHeight: f32 = 0.5f;
const uScale: f32 = 1f;
const uGlow: f32 = 0.6f;
const uBrightness: f32 = 1f;
const uLayers: i32 = 3i;
const uFlip: f32 = 0f;
const uPointer: vec3<f32> = vec3<f32>(0f, 0.5f, 0f);
const uReveal: f32 = 1f;
const uOpacity: f32 = 1f;
const uLightMode: f32 = 0f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn square(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e19 = x_1;
    let _e20 = x_1;
    return (_e19 * _e20);
}

fn permute(x_2: vec3<f32>) -> vec3<f32> {
    var x_3: vec3<f32>;

    x_3 = x_2;
    let _e19 = x_3;
    let _e25 = x_3;
    let _e26 = (((_e19 * 34f) + vec3(1f)) * _e25);
    let _e28 = vec3(289f);
    return (_e26 - (floor((_e26 / _e28)) * _e28));
}

fn snoise(v: vec2<f32>) -> f32 {
    var v_1: vec2<f32>;
    var C: vec4<f32> = vec4<f32>(0.21132487f, 0.36602542f, -0.57735026f, 0.024390243f);
    var i: vec2<f32>;
    var x0_: vec2<f32>;
    var local: vec2<f32>;
    var i1_: vec2<f32>;
    var x12_: vec4<f32>;
    var p: vec3<f32>;
    var m: vec3<f32>;
    var x_4: vec3<f32>;
    var h: vec3<f32>;
    var ox: vec3<f32>;
    var a0_: vec3<f32>;
    var g: vec3<f32>;

    v_1 = v;
    let _e26 = v_1;
    let _e27 = v_1;
    let _e28 = C;
    i = floor((_e26 + vec2(dot(_e27, _e28.yy))));
    let _e35 = v_1;
    let _e36 = i;
    let _e38 = i;
    let _e39 = C;
    x0_ = ((_e35 - _e36) + vec2(dot(_e38, _e39.xx)));
    let _e45 = x0_;
    let _e47 = x0_;
    if (_e45.x > _e47.y) {
        local = vec2<f32>(1f, 0f);
    } else {
        local = vec2<f32>(0f, 1f);
    }
    let _e57 = local;
    i1_ = _e57;
    let _e59 = x0_;
    let _e61 = C;
    x12_ = (_e59.xyxy + _e61.xxzz);
    let _e65 = x12_;
    let _e67 = x12_;
    let _e69 = i1_;
    let _e70 = (_e67.xy - _e69);
    x12_.x = _e70.x;
    x12_.y = _e70.y;
    let _e75 = i;
    let _e77 = vec2(289f);
    i = (_e75 - (floor((_e75 / _e77)) * _e77));
    let _e82 = i;
    let _e85 = i1_;
    let _e91 = permute((vec3(_e82.y) + vec3<f32>(0f, _e85.y, 1f)));
    let _e92 = i;
    let _e97 = i1_;
    let _e102 = permute(((_e91 + vec3(_e92.x)) + vec3<f32>(0f, _e97.x, 1f)));
    p = _e102;
    let _e105 = x0_;
    let _e106 = x0_;
    let _e108 = x12_;
    let _e110 = x12_;
    let _e113 = x12_;
    let _e115 = x12_;
    m = max((vec3(0.5f) - vec3<f32>(dot(_e105, _e106), dot(_e108.xy, _e110.xy), dot(_e113.zw, _e115.zw))), vec3(0f));
    let _e125 = m;
    let _e126 = m;
    m = (_e125 * _e126);
    let _e128 = m;
    let _e129 = m;
    m = (_e128 * _e129);
    let _e132 = p;
    let _e133 = C;
    x_4 = ((2f * fract((_e132 * _e133.www))) - vec3(1f));
    let _e142 = x_4;
    h = (abs(_e142) - vec3(0.5f));
    let _e148 = x_4;
    ox = floor((_e148 + vec3(0.5f)));
    let _e154 = x_4;
    let _e155 = ox;
    a0_ = (_e154 - _e155);
    let _e158 = m;
    let _e161 = a0_;
    let _e162 = a0_;
    let _e164 = h;
    let _e165 = h;
    m = (_e158 * (vec3(1.7928429f) - (0.85373473f * ((_e161 * _e162) + (_e164 * _e165)))));
    let _e174 = a0_;
    let _e176 = x0_;
    let _e179 = h;
    let _e181 = x0_;
    g.x = ((_e174.x * _e176.x) + (_e179.x * _e181.y));
    let _e185 = g;
    let _e187 = a0_;
    let _e189 = x12_;
    let _e192 = h;
    let _e194 = x12_;
    let _e197 = ((_e187.yz * _e189.xz) + (_e192.yz * _e194.yw));
    g.y = _e197.x;
    g.z = _e197.y;
    let _e203 = m;
    let _e204 = g;
    return (130f * dot(_e203, _e204));
}

fn smootherstep(edge0_: f32, edge1_: f32, x_5: f32) -> f32 {
    var edge0_1: f32;
    var edge1_1: f32;
    var x_6: f32;
    var t: f32;

    edge0_1 = edge0_;
    edge1_1 = edge1_;
    x_6 = x_5;
    let _e23 = x_6;
    let _e24 = edge0_1;
    let _e26 = edge1_1;
    let _e27 = edge0_1;
    t = clamp(((_e23 - _e24) / (_e26 - _e27)), 0f, 1f);
    let _e34 = t;
    let _e35 = t;
    let _e37 = t;
    let _e39 = t;
    let _e40 = t;
    return (((_e34 * _e35) * _e37) * ((_e39 * ((_e40 * 6f) - 15f)) + 10f));
}

fn oklabToLinear(c: vec3<f32>) -> vec3<f32> {
    var c_1: vec3<f32>;
    var l: f32;
    var m_1: f32;
    var s: f32;

    c_1 = c;
    let _e19 = c_1;
    let _e22 = c_1;
    let _e27 = c_1;
    l = ((_e19.x + (0.39633778f * _e22.y)) + (0.21580376f * _e27.z));
    let _e32 = c_1;
    let _e35 = c_1;
    let _e40 = c_1;
    m_1 = ((_e32.x - (0.105561346f * _e35.y)) - (0.06385417f * _e40.z));
    let _e45 = c_1;
    let _e48 = c_1;
    let _e53 = c_1;
    s = ((_e45.x - (0.08948418f * _e48.y)) - (1.2914855f * _e53.z));
    let _e58 = l;
    let _e59 = l;
    let _e61 = l;
    l = ((_e58 * _e59) * _e61);
    let _e63 = m_1;
    let _e64 = m_1;
    let _e66 = m_1;
    m_1 = ((_e63 * _e64) * _e66);
    let _e68 = s;
    let _e69 = s;
    let _e71 = s;
    s = ((_e68 * _e69) * _e71);
    let _e74 = l;
    let _e77 = m_1;
    let _e81 = s;
    let _e86 = l;
    let _e89 = m_1;
    let _e93 = s;
    let _e98 = l;
    let _e101 = m_1;
    let _e105 = s;
    return vec3<f32>((((4.0767417f * _e74) - (3.3077116f * _e77)) + (0.23096994f * _e81)), (((-1.268438f * _e86) + (2.6097574f * _e89)) - (0.34131938f * _e93)), (((-0.0041960864f * _e98) - (0.7034186f * _e101)) + (1.7076147f * _e105)));
}

fn toSrgb(c_2: vec3<f32>) -> vec3<f32> {
    var c_3: vec3<f32>;

    c_3 = c_2;
    let _e19 = c_3;
    c_3 = clamp(_e19, vec3(0f), vec3(1f));
    let _e25 = c_3;
    let _e29 = c_3;
    let _e40 = c_3;
    return mix((_e25 * 12.92f), ((1.055f * pow(_e29, vec3(0.41666666f))) - vec3(0.055f)), step(vec3(0.0031308f), _e40));
}

fn ramp(t_1: f32) -> vec3<f32> {
    var t_2: f32;
    var x_7: f32;
    var i_1: i32;
    var f: f32;
    var lch: vec3<f32>;

    t_2 = t_1;
    let _e19 = t_2;
    x_7 = (clamp(_e19, 0f, 1f) * 2f);
    let _e29 = x_7;
    i_1 = i32(min(floor(_e29), 1f));
    let _e38 = x_7;
    let _e39 = i_1;
    f = (_e38 - f32(_e39));
    let _e43 = f;
    let _e44 = f;
    let _e48 = f;
    f = ((_e43 * _e44) * (3f - (2f * _e48)));
    let _e53 = i_1;
    let _e58 = sceneU.v[(3i + i32(_e53))];
    let _e61 = i_1;
    let _e68 = sceneU.v[(3i + i32((_e61 + 1i)))];
    let _e70 = f;
    lch = mix(_e58.xyz, _e68.xyz, vec3(_e70));
    let _e75 = lch;
    let _e77 = lch;
    lch.x = mix(_e75.x, min(_e77.x, 0.7f), uLightMode);
    let _e82 = lch;
    let _e84 = lch;
    let _e86 = lch;
    let _e90 = lch;
    let _e92 = lch;
    let _e97 = oklabToLinear(vec3<f32>(_e82.x, (_e84.y * cos(_e86.z)), (_e90.y * sin(_e92.z))));
    let _e98 = toSrgb(_e97);
    return _e98;
}

fn hash(p_1: vec2<f32>) -> f32 {
    var p_2: vec2<f32>;

    p_2 = p_1;
    let _e19 = p_2;
    p_2 = fract((_e19 * vec2<f32>(123.34f, 456.21f)));
    let _e25 = p_2;
    let _e26 = p_2;
    let _e27 = p_2;
    p_2 = (_e25 + vec2(dot(_e26, (_e27 + vec2(45.32f)))));
    let _e34 = p_2;
    let _e36 = p_2;
    return fract((_e34.x * _e36.y));
}

fn run() {
    var frag: vec2<f32>;
    var y: f32;
    var u: f32;
    var X: f32;
    var t_3: f32;
    var reach: f32;
    var glow: vec3<f32> = vec3(0f);
    var cover: f32 = 0f;
    var k: i32 = 0i;
    var layer: f32;
    var seed: f32;
    var pace: f32;
    var warp: f32;
    var wave: f32;
    var hem: f32;
    var local_1: f32;
    var soft: f32;
    var rise: f32;
    var low: f32;
    var high: f32;
    var body: f32;
    var lobes: f32;
    var local_2: f32;
    var alpha: f32;
    var tint: vec3<f32>;
    var fade: f32;
    var strength: f32 = 1f;
    var dither: f32;
    var local_3: vec3<f32>;
    var tint_1: vec3<f32>;
    var alpha_1: f32;

    let _e18 = gl_FragCoord_1;
    frag = _e18.xy;
    let _e22 = frag;
    let _e27 = sceneU.v[1];
    y = (1f - (_e22.y / _e27.y));
    let _e33 = y;
    let _e35 = y;
    y = mix(_e33, (1f - _e35), uFlip);
    let _e38 = frag;
    let _e43 = sceneU.v[1];
    u = (_e38.x / _e43.x);
    let _e48 = frag;
    let _e53 = sceneU.v[1];
    let _e62 = sceneU.v[1];
    X = ((_e48.x - (_e53.x * 0.5f)) / _e62.y);
    let _e70 = sceneU.v[2];
    t_3 = _e70.x;
    let _e77 = X;
    let _e85 = square(((_e77 - 0f) / 0.38f));
    reach = (0f * exp(-(_e85)));
    loop {
        let _e97 = k;
        if !((_e97 < 3i)) {
            break;
        }
        {
            let _e104 = k;
            if (_e104 >= uLayers) {
                break;
            }
            let _e106 = k;
            layer = f32(_e106);
            let _e109 = layer;
            seed = (_e109 * 13.7f);
            let _e113 = t_3;
            let _e115 = layer;
            pace = (_e113 * (1f - (_e115 * 0.18f)));
            let _e121 = X;
            let _e125 = pace;
            let _e129 = seed;
            let _e131 = pace;
            let _e134 = seed;
            let _e137 = snoise(vec2<f32>(((((_e121 * 0.45f) * uScale) + (_e125 * 0.02f)) + _e129), ((_e131 * 0.05f) + _e134)));
            warp = _e137;
            let _e139 = X;
            let _e143 = warp;
            let _e147 = pace;
            let _e151 = seed;
            let _e153 = pace;
            let _e156 = seed;
            let _e159 = snoise(vec2<f32>((((((_e139 * 0.75f) * uScale) + (_e143 * 0.35f)) - (_e147 * 0.03f)) + _e151), ((_e153 * 0.07f) - _e156)));
            let _e162 = X;
            let _e166 = warp;
            let _e170 = pace;
            let _e174 = seed;
            let _e176 = pace;
            let _e179 = seed;
            let _e184 = snoise(vec2<f32>((((((_e162 * 1.6f) * uScale) + (_e166 * 0.5f)) + (_e170 * 0.04f)) - _e174), ((_e176 * 0.1f) + (_e179 * 0.5f))));
            wave = ((_e159 * 0.72f) + (_e184 * 0.28f));
            let _e189 = layer;
            let _e193 = wave;
            hem = ((uHeight + (_e189 * 0.07f)) + ((_e193 * 0.15f) * uAmplitude));
            let _e199 = hem;
            let _e200 = reach;
            let _e203 = layer;
            if (_e203 < 0.5f) {
                local_1 = 1f;
            } else {
                local_1 = 0.4f;
            }
            let _e209 = local_1;
            hem = (_e199 + ((_e200 * 0.08f) * _e209));
            let _e214 = hem;
            hem = mix(-0.25f, _e214, uReveal);
            let _e222 = layer;
            soft = (0.12f * (1f + (_e222 * 0.9f)));
            let _e228 = hem;
            let _e229 = y;
            rise = (_e228 - _e229);
            let _e232 = soft;
            low = (-(_e232) - 0.08400001f);
            let _e240 = soft;
            high = (0.26f + (_e240 * 0.6f));
            let _e245 = low;
            let _e246 = high;
            let _e247 = rise;
            let _e248 = smootherstep(_e245, _e246, _e247);
            body = pow(_e248, 1.86f);
            let _e258 = X;
            let _e262 = pace;
            let _e266 = seed;
            let _e268 = y;
            let _e271 = pace;
            let _e276 = snoise(vec2<f32>(((((_e258 * 0.9f) * uScale) - (_e262 * 0.025f)) + _e266), ((_e268 * 0.3f) + (_e271 * 0.04f))));
            lobes = (0.86f + (0.14f * _e276));
            let _e280 = body;
            let _e281 = lobes;
            let _e283 = layer;
            if (_e283 < 0.5f) {
                local_2 = 1f;
            } else {
                let _e288 = layer;
                local_2 = (0.32f / _e288);
            }
            let _e291 = local_2;
            alpha = ((_e280 * _e281) * _e291);
            let _e294 = alpha;
            let _e296 = reach;
            let _e301 = y;
            let _e302 = hem;
            let _e305 = smootherstep(0.9f, 0f, abs((_e301 - _e302)));
            alpha = clamp((_e294 * (1f + ((_e296 * 0.25f) * _e305))), 0f, 1f);
            let _e312 = u;
            let _e314 = pace;
            let _e317 = layer;
            let _e324 = layer;
            let _e328 = rise;
            let _e334 = ramp((((_e312 + (0.05f * sin(((_e314 * 0.08f) + (_e317 * 2.3f))))) + (_e324 * 0.1f)) + (max(_e328, 0f) * 0.05f)));
            tint = _e334;
            let _e338 = glow;
            let _e342 = tint;
            let _e343 = alpha;
            glow = (vec3(1f) - ((vec3(1f) - _e338) * (vec3(1f) - (_e342 * _e343))));
            let _e352 = cover;
            let _e355 = alpha;
            cover = (1f - ((1f - _e352) * (1f - _e355)));
        }
        continuing {
            let _e101 = k;
            k = (_e101 + 1i);
        }
    }
    let _e361 = smootherstep(0f, 0.7f, uReveal);
    fade = (_e361 * uOpacity);
    let _e369 = glow;
    let _e370 = fade;
    let _e371 = strength;
    glow = (_e369 * (_e370 * min(_e371, 1f)));
    let _e376 = cover;
    let _e377 = fade;
    let _e378 = strength;
    cover = (_e376 * (_e377 * min(_e378, 1f)));
    let _e385 = glow;
    let _e388 = strength;
    glow = (vec3(1f) - pow((vec3(1f) - _e385), vec3(max(_e388, 1f))));
    let _e395 = frag;
    let _e396 = hash(_e395);
    dither = ((_e396 - 0.5f) / 255f);
    if false {
        {
            let _e405 = cover;
            if (_e405 > 0.0001f) {
                let _e408 = glow;
                let _e409 = cover;
                local_3 = (_e408 / vec3(_e409));
            } else {
                local_3 = vec3(0f);
            }
            let _e415 = local_3;
            tint_1 = _e415;
            let _e417 = cover;
            let _e420 = cover;
            let _e421 = smootherstep(0f, 0.25f, _e420);
            cover = (_e417 * _e421);
            let _e423 = cover;
            alpha_1 = (_e423 * 0.7f);
            let _e427 = tint_1;
            let _e428 = alpha_1;
            let _e430 = dither;
            let _e432 = ((_e427 * _e428) + vec3(_e430));
            let _e433 = alpha_1;
            let _e434 = dither;
            fragColor = vec4<f32>(_e432.x, _e432.y, _e432.z, clamp((_e433 + _e434), 0f, 1f));
            return;
        }
    }
    let _e443 = glow;
    let _e444 = dither;
    let _e446 = (_e443 + vec3(_e444));
    let _e447 = cover;
    let _e448 = dither;
    fragColor = vec4<f32>(_e446.x, _e446.y, _e446.z, clamp((_e447 + _e448), 0f, 1f));
    return;
}

fn main_1() {
    var c_4: vec3<f32>;
    var l_1: f32;

    run();
    let _e18 = fragColor;
    let _e24 = sceneU.v[0];
    c_4 = clamp((_e18.xyz * (1f + _e24.x)), vec3(0f), vec3(1f));
    let _e34 = c_4;
    l_1 = dot(_e34, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e41 = c_4;
    let _e42 = l_1;
    let _e43 = l_1;
    let _e51 = l_1;
    c_4 = (_e41 * ((_e42 - (max((_e43 - 0.42f), 0f) * 0.62f)) / max(_e51, 0.001f)));
    let _e56 = c_4;
    let _e57 = fragColor;
    fragColor = vec4<f32>(_e56.x, _e56.y, _e56.z, _e57.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e34 = fragColor;
    return FragmentOutput(_e34);
}
