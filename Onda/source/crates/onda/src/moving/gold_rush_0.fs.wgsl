struct U {
    v: array<vec4<f32>, 5>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uUnit: f32 = 760f;
const uAmplitude: f32 = 0.3f;
const uFrequency: vec2<f32> = vec2<f32>(3f, 3f);
const uDetail: f32 = 4f;
const uSharpness: f32 = 1.6666666f;
const uDepth: f32 = 1f;
const uPresence: f32 = 1f;
const uTint: vec3<f32> = vec3<f32>(1f, 0.47044024f, 0.023103556f);
const uRoughness: f32 = 0.3f;
const uExposure: f32 = 1f;
const uLight: f32 = 0f;
const uSlopeSize: vec2<f32> = vec2<f32>(320f, 190f);

@group(0) @binding(0) 
var<uniform> sceneU: U;
@group(0) @binding(2) 
var uSlope: texture_2d<f32>;
@group(0) @binding(1) 
var soft_3: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn square(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e20 = x_1;
    let _e21 = x_1;
    return (_e20 * _e21);
}

fn slopeAt(uv: vec2<f32>) -> vec2<f32> {
    var uv_1: vec2<f32>;
    var st: vec2<f32>;
    var i: vec2<f32>;
    var f: vec2<f32>;
    var f2_: vec2<f32>;
    var f3_: vec2<f32>;
    var w0_: vec2<f32>;
    var w1_: vec2<f32>;
    var w2_: vec2<f32>;
    var w3_: vec2<f32>;
    var g0_: vec2<f32>;
    var g1_: vec2<f32>;
    var h0_: vec2<f32>;
    var h1_: vec2<f32>;
    var a: vec2<f32>;
    var b: vec2<f32>;
    var c: vec2<f32>;
    var d: vec2<f32>;

    uv_1 = uv;
    let _e20 = uv_1;
    st = ((_e20 * uSlopeSize) - vec2(0.5f));
    let _e26 = st;
    i = floor(_e26);
    let _e29 = st;
    let _e30 = i;
    f = (_e29 - _e30);
    let _e33 = f;
    let _e34 = f;
    f2_ = (_e33 * _e34);
    let _e37 = f2_;
    let _e38 = f;
    f3_ = (_e37 * _e38);
    let _e41 = f3_;
    let _e44 = f2_;
    let _e48 = f;
    w0_ = ((((-(_e41) + (3f * _e44)) - (3f * _e48)) + vec2(1f)) / vec2(6f));
    let _e59 = f3_;
    let _e62 = f2_;
    w1_ = ((((3f * _e59) - (6f * _e62)) + vec2(4f)) / vec2(6f));
    let _e74 = f3_;
    let _e77 = f2_;
    let _e81 = f;
    w2_ = (((((-3f * _e74) + (3f * _e77)) + (3f * _e81)) + vec2(1f)) / vec2(6f));
    let _e91 = f3_;
    w3_ = (_e91 / vec2(6f));
    let _e96 = w0_;
    let _e97 = w1_;
    g0_ = (_e96 + _e97);
    let _e100 = w2_;
    let _e101 = w3_;
    g1_ = (_e100 + _e101);
    let _e104 = i;
    let _e108 = w1_;
    let _e109 = g0_;
    h0_ = (((_e104 - vec2(0.5f)) + (_e108 / _e109)) / uSlopeSize);
    let _e114 = i;
    let _e118 = w3_;
    let _e119 = g1_;
    h1_ = (((_e114 + vec2(1.5f)) + (_e118 / _e119)) / uSlopeSize);
    let _e124 = h0_;
    let _e126 = h0_;
    let _e129 = textureSample(uSlope, soft_3, vec2<f32>(_e124.x, _e126.y));
    a = _e129.xy;
    let _e132 = h1_;
    let _e134 = h0_;
    let _e137 = textureSample(uSlope, soft_3, vec2<f32>(_e132.x, _e134.y));
    b = _e137.xy;
    let _e140 = h0_;
    let _e142 = h1_;
    let _e145 = textureSample(uSlope, soft_3, vec2<f32>(_e140.x, _e142.y));
    c = _e145.xy;
    let _e148 = h1_;
    let _e150 = h1_;
    let _e153 = textureSample(uSlope, soft_3, vec2<f32>(_e148.x, _e150.y));
    d = _e153.xy;
    let _e156 = g0_;
    let _e158 = g0_;
    let _e160 = a;
    let _e162 = g1_;
    let _e164 = b;
    let _e168 = g1_;
    let _e170 = g0_;
    let _e172 = c;
    let _e174 = g1_;
    let _e176 = d;
    return ((_e156.y * ((_e158.x * _e160) + (_e162.x * _e164))) + (_e168.y * ((_e170.x * _e172) + (_e174.x * _e176))));
}

fn lamp(p: vec2<f32>, center: vec2<f32>, size: vec2<f32>, soft: f32) -> f32 {
    var p_1: vec2<f32>;
    var center_1: vec2<f32>;
    var size_1: vec2<f32>;
    var soft_1: f32;
    var grown: vec2<f32>;
    var q: vec2<f32>;
    var d_1: f32;
    var edge: f32;
    var shape: f32;

    p_1 = p;
    center_1 = center;
    size_1 = size;
    soft_1 = soft;
    let _e26 = size_1;
    let _e27 = soft_1;
    grown = (_e26 + vec2(_e27));
    let _e31 = p_1;
    let _e32 = center_1;
    let _e34 = grown;
    q = ((_e31 - _e32) / _e34);
    let _e37 = q;
    let _e38 = q;
    q = (_e37 * _e38);
    let _e40 = q;
    let _e41 = q;
    d_1 = sqrt(sqrt(dot(_e40, _e41)));
    let _e46 = soft_1;
    let _e47 = grown;
    let _e49 = grown;
    edge = (_e46 / min(_e47.x, _e49.y));
    let _e56 = edge;
    let _e59 = edge;
    let _e61 = d_1;
    let _e66 = d_1;
    let _e68 = d_1;
    shape = ((1f - smoothstep((1f - _e56), (1f + _e59), _e61)) * (1f - ((0.45f * _e66) * _e68)));
    let _e73 = shape;
    let _e74 = size_1;
    let _e77 = size_1;
    let _e80 = grown;
    let _e82 = grown;
    return (((_e73 * _e74.x) * _e77.y) / (_e80.x * _e82.y));
}

fn studio(r: vec3<f32>, blur: f32) -> vec3<f32> {
    var r_1: vec3<f32>;
    var blur_1: f32;
    var p_2: vec2<f32>;
    var radius: f32;
    var soft_2: f32;
    var dir: vec2<f32>;
    var key: f32;
    var side: f32;
    var ground: f32;
    var rise: f32;
    var edge_1: f32;
    var lobe: f32;
    var tone: f32;
    var width: f32;
    var width_1: f32;
    var rim: f32;
    var band: f32;
    var wall: f32;
    var streak: f32;
    var color: vec3<f32>;

    r_1 = r;
    blur_1 = blur;
    let _e22 = r_1;
    let _e24 = r_1;
    p_2 = (_e22.xy / vec2(max((_e24.z + 1f), 0.05f)));
    let _e33 = p_2;
    let _e37 = sceneU.v[3];
    let _e41 = p_2;
    p_2 = (_e33 + (_e37.xy * smoothstep(0.3f, 1f, length(_e41))));
    let _e46 = p_2;
    radius = length(_e46);
    let _e50 = blur_1;
    soft_2 = (0.008f + _e50);
    let _e53 = p_2;
    let _e54 = radius;
    dir = (_e53 / vec2(max(_e54, 0.001f)));
    let _e60 = p_2;
    let _e68 = soft_2;
    let _e69 = lamp(_e60, vec2<f32>(-0.25f, 0.42f), vec2<f32>(0.3f, 0.12f), _e68);
    key = _e69;
    let _e71 = p_2;
    let _e78 = soft_2;
    let _e79 = lamp(_e71, vec2<f32>(0.48f, 0.12f), vec2<f32>(0.06f, 0.3f), _e78);
    side = _e79;
    let _e81 = p_2;
    let _e90 = soft_2;
    let _e91 = lamp(_e81, vec2<f32>(-0.1f, -0.55f), vec2<f32>(0.45f, 0.06f), _e90);
    ground = _e91;
    let _e96 = dir;
    rise = smoothstep(-1f, 1f, _e96.y);
    if false {
        {
            let _e104 = blur_1;
            edge_1 = (0.008f + (_e104 * 0.8f));
            let _e113 = dir;
            let _e115 = dir;
            lobe = smoothstep(0.15f, 0.85f, (0.5f + (0.5f * sin(((atan2(_e113.y, _e115.x) * 2f) + 0.9f)))));
            let _e130 = edge_1;
            let _e133 = edge_1;
            let _e135 = radius;
            tone = mix(2.4f, 0.95f, smoothstep((0.5f - _e130), (1f + _e133), _e135));
            let _e139 = tone;
            let _e142 = edge_1;
            let _e145 = edge_1;
            let _e147 = radius;
            tone = mix(_e139, 0.02f, smoothstep((0.98f - _e142), (1.12f + _e145), _e147));
            let _e150 = tone;
            let _e153 = lobe;
            let _e157 = rise;
            let _e162 = edge_1;
            let _e165 = edge_1;
            let _e167 = radius;
            tone = mix(_e150, (mix(0.03f, 0.3f, _e153) * (0.8f + (0.4f * _e157))), smoothstep((1.15f - _e162), (1.3f + _e165), _e167));
            let _e171 = edge_1;
            width = (0.035f + _e171);
            let _e174 = tone;
            let _e176 = radius;
            let _e179 = width;
            let _e181 = square(((_e176 - 1.4f) / _e179));
            let _e187 = width;
            let _e193 = rise;
            tone = (_e174 + (((2.4f * exp(-(_e181))) * min(1f, (0.06f / _e187))) * (0.6f + (0.4f * _e193))));
            let _e198 = tone;
            let _e202 = side;
            let _e208 = ground;
            let _e213 = key;
            return (((vec3(_e198) * (1f - (0.5f * _e202))) * (1f - (0.3f * _e208))) + vec3((0.8f * _e213)));
        }
    }
    let _e218 = soft_2;
    width_1 = (0.015f + (_e218 * 2f));
    let _e223 = radius;
    let _e228 = width_1;
    let _e233 = width_1;
    let _e239 = p_2;
    rim = (((exp((-(abs((_e223 - 1f))) / _e228)) * 0.031f) / _e233) * (0.8f + smoothstep(-0.5f, 0.8f, _e239.y)));
    let _e248 = soft_2;
    let _e251 = soft_2;
    let _e253 = radius;
    band = (1f - (0.95f * smoothstep((1.04f - _e248), (1.12f + _e251), _e253)));
    let _e260 = radius;
    let _e264 = rise;
    wall = (smoothstep(1.25f, 1.55f, _e260) * (0.6f + (0.4f * _e264)));
    let _e273 = dir;
    let _e275 = dir;
    streak = smoothstep(0.2f, 0.8f, (0.5f + (0.5f * sin(((atan2(_e273.y, _e275.x) * 3f) + 0.6f)))));
    let _e295 = p_2;
    color = (vec3<f32>(0.004f, 0.004f, 0.005f) + vec3((0.02f * smoothstep(-0.4f, 0.6f, _e295.y))));
    let _e302 = color;
    let _e307 = key;
    let _e315 = side;
    let _e320 = ground;
    color = (_e302 + ((((vec3<f32>(1f, 0.97f, 0.94f) * _e307) * 4f) + ((vec3<f32>(0.9f, 0.95f, 1f) * _e315) * 3f)) + vec3((_e320 * 1.2f))));
    let _e326 = color;
    let _e331 = rim;
    color = (_e326 + (vec3<f32>(1f, 0.98f, 0.95f) * _e331));
    let _e334 = color;
    let _e335 = band;
    color = (_e334 * _e335);
    let _e337 = color;
    let _e340 = streak;
    let _e343 = wall;
    return (_e337 + (vec3(mix(0.45f, 1.8f, _e340)) * _e343));
}

fn shade(slope: vec2<f32>, v: vec3<f32>, blur_2: f32, f0_: vec3<f32>) -> vec3<f32> {
    var slope_1: vec2<f32>;
    var v_1: vec3<f32>;
    var blur_3: f32;
    var f0_1: vec3<f32>;
    var steep: f32;
    var n: vec3<f32>;
    var r_2: vec3<f32>;
    var facing: f32;

    slope_1 = slope;
    v_1 = v;
    blur_3 = blur_2;
    f0_1 = f0_;
    let _e26 = slope_1;
    steep = length(_e26);
    let _e29 = slope_1;
    let _e31 = steep;
    let _e36 = steep;
    slope_1 = (_e29 * ((3f * tanh((_e31 / 3f))) / max(_e36, 0.000001f)));
    let _e41 = slope_1;
    let _e42 = -(_e41);
    n = normalize(vec3<f32>(_e42.x, _e42.y, 1f));
    let _e49 = v_1;
    let _e50 = n;
    r_2 = reflect(_e49, _e50);
    let _e53 = n;
    let _e54 = v_1;
    facing = clamp(dot(_e53, -(_e54)), 0f, 1f);
    let _e61 = r_2;
    let _e62 = blur_3;
    let _e63 = studio(_e61, _e62);
    let _e64 = f0_1;
    let _e66 = f0_1;
    let _e70 = facing;
    return (_e63 * (_e64 + ((vec3(1f) - _e66) * pow((1f - _e70), 5f))));
}

fn aces(x_2: vec3<f32>) -> vec3<f32> {
    var x_3: vec3<f32>;

    x_3 = x_2;
    let _e20 = x_3;
    let _e22 = x_3;
    let _e28 = x_3;
    let _e30 = x_3;
    return clamp(((_e20 * ((2.51f * _e22) + vec3(0.03f))) / ((_e28 * ((2.43f * _e30) + vec3(0.59f))) + vec3(0.14f))), vec3(0f), vec3(1f));
}

fn run() {
    var frag: vec2<f32>;
    var uv_2: vec2<f32>;
    var p_3: vec2<f32>;
    var rowX: vec2<f32> = vec2<f32>(1f, 0f);
    var rowY: vec2<f32> = vec2<f32>(0f, 1f);
    var amplitude: f32 = 0.3f;
    var i_1: f32 = 1f;
    var a_1: f32;
    var soften: f32;
    var argX: f32;
    var argY: f32;
    var phase: f32;
    var field: vec2<f32>;
    var density: f32;
    var across: vec2<f32>;
    var k: f32 = uSharpness;
    var sn: f32;
    var cs: f32;
    var th: f32;
    var bevel: f32;
    var fade: f32;
    var weight: f32;
    var slope_2: vec2<f32>;
    var sweep: vec2<f32>;
    var stepX: vec2<f32>;
    var stepY: vec2<f32>;
    var local: vec2<f32>;
    var crease: vec2<f32>;
    var bend: f32;
    var alpha: f32;
    var f0_2: vec3<f32>;
    var v_2: vec3<f32>;
    var blur_4: f32 = 0.105000004f;
    var light: vec3<f32>;
    var t: f32 = -0.375f;
    var color_1: vec3<f32>;
    var grain: f32;

    let _e19 = gl_FragCoord_1;
    frag = _e19.xy;
    let _e23 = frag;
    let _e28 = sceneU.v[1];
    uv_2 = (((2f * _e23) - _e28.xy) / vec2(760f));
    let _e35 = uv_2;
    p_3 = _e35;
    loop {
        let _e51 = i_1;
        if !((_e51 < 9f)) {
            break;
        }
        {
            let _e58 = i_1;
            if (_e58 > uDetail) {
                break;
            }
            let _e60 = amplitude;
            let _e61 = i_1;
            a_1 = (_e60 / _e61);
            let _e66 = i_1;
            soften = exp((0.3f - (0.3f * _e66)));
            let _e71 = i_1;
            let _e76 = p_3;
            let _e82 = sceneU.v[2];
            argX = (((_e71 * 3f) * _e76.y) + _e82.x);
            let _e87 = p_3;
            let _e89 = a_1;
            let _e90 = argX;
            p_3.x = (_e87.x + (_e89 * cos(_e90)));
            let _e94 = rowX;
            let _e95 = a_1;
            let _e96 = argX;
            let _e99 = i_1;
            let _e105 = soften;
            let _e107 = rowY;
            rowX = (_e94 - (((((_e95 * sin(_e96)) * _e99) * 3f) * _e105) * _e107));
            let _e110 = i_1;
            let _e115 = p_3;
            let _e121 = sceneU.v[2];
            argY = (((_e110 * 3f) * _e115.x) + _e121.x);
            let _e126 = p_3;
            let _e128 = a_1;
            let _e129 = argY;
            p_3.y = (_e126.y + (_e128 * cos(_e129)));
            let _e133 = rowY;
            let _e134 = a_1;
            let _e135 = argY;
            let _e138 = i_1;
            let _e144 = soften;
            let _e146 = rowX;
            rowY = (_e133 - (((((_e134 * sin(_e135)) * _e138) * 3f) * _e144) * _e146));
        }
        continuing {
            let _e55 = i_1;
            i_1 = (_e55 + 1f);
        }
    }
    let _e152 = sceneU.v[2];
    let _e154 = p_3;
    let _e157 = p_3;
    phase = ((_e152.x - _e154.x) - _e157.y);
    let _e161 = rowX;
    let _e162 = rowY;
    field = -((_e161 + _e162));
    let _e166 = field;
    density = max(length(_e166), 0.001f);
    let _e171 = field;
    let _e172 = density;
    across = (_e171 / vec2(_e172));
    let _e177 = phase;
    sn = sin(_e177);
    let _e180 = phase;
    cs = cos(_e180);
    let _e183 = k;
    let _e184 = sn;
    th = tanh((_e183 * _e184));
    let _e189 = th;
    let _e190 = th;
    let _e193 = k;
    bevel = ((1f - (_e189 * _e190)) / tanh(_e193));
    let _e202 = density;
    fade = smoothstep(3f, 9f, (2387.6084f / _e202));
    let _e209 = fade;
    weight = (1f * _e209);
    let _e212 = k;
    let _e213 = cs;
    let _e215 = bevel;
    let _e217 = weight;
    let _e219 = across;
    let _e221 = frag;
    let _e225 = sceneU.v[1];
    let _e228 = slopeAt((_e221 / _e225.xy));
    let _e232 = sceneU.v[4];
    slope_2 = (((((_e212 * _e213) * _e215) * _e217) * _e219) + (_e228 * _e232.x));
    let _e237 = k;
    let _e239 = bevel;
    let _e241 = sn;
    let _e243 = k;
    let _e245 = cs;
    let _e247 = cs;
    let _e249 = th;
    let _e253 = weight;
    let _e255 = density;
    let _e260 = across;
    sweep = (((((((-(_e237) * _e239) * (_e241 + ((((2f * _e243) * _e245) * _e247) * _e249))) * _e253) * _e255) * 2f) / uUnit) * _e260);
    let _e263 = slope_2;
    let _e264 = dpdx(_e263);
    stepX = _e264;
    let _e266 = slope_2;
    let _e267 = dpdy(_e266);
    stepY = _e267;
    let _e269 = stepX;
    let _e270 = stepX;
    let _e272 = stepY;
    let _e273 = stepY;
    if (dot(_e269, _e270) > dot(_e272, _e273)) {
        let _e276 = stepX;
        local = _e276;
    } else {
        let _e277 = stepY;
        local = _e277;
    }
    let _e279 = local;
    crease = _e279;
    let _e281 = crease;
    let _e282 = crease;
    let _e284 = sweep;
    let _e285 = sweep;
    if (dot(_e281, _e282) > dot(_e284, _e285)) {
        let _e288 = crease;
        sweep = _e288;
    }
    let _e289 = sweep;
    bend = length(_e289);
    let _e294 = slope_2;
    alpha = smoothstep(0f, 0.1f, length(_e294));
    let _e302 = slope_2;
    f0_2 = (mix(vec3(1f), uTint, vec3(smoothstep(0.05f, 0.6f, length(_e302)))) * 0.92f);
    let _e310 = uv_2;
    let _e312 = (_e310 * 0.08f);
    v_2 = normalize(vec3<f32>(_e312.x, _e312.y, -1f));
    let _e325 = bend;
    if (_e325 < 0.01f) {
        {
            let _e328 = slope_2;
            let _e329 = v_2;
            let _e330 = blur_4;
            let _e331 = bend;
            let _e335 = f0_2;
            let _e336 = shade(_e328, _e329, (_e330 + (_e331 * 0.5f)), _e335);
            light = _e336;
        }
    } else {
        {
            light = vec3(0f);
            loop {
                let _e342 = t;
                if !((_e342 < 0.4f)) {
                    break;
                }
                {
                    let _e349 = light;
                    let _e350 = slope_2;
                    let _e351 = sweep;
                    let _e352 = t;
                    let _e355 = v_2;
                    let _e356 = blur_4;
                    let _e357 = bend;
                    let _e361 = f0_2;
                    let _e362 = shade((_e350 + (_e351 * _e352)), _e355, (_e356 + (_e357 * 0.15f)), _e361);
                    light = (_e349 + _e362);
                }
                continuing {
                    let _e346 = t;
                    t = (_e346 + 0.25f);
                }
            }
            let _e364 = light;
            light = (_e364 * 0.25f);
        }
    }
    let _e367 = light;
    let _e369 = aces((_e367 * uExposure));
    color_1 = pow(_e369, vec3(0.45454544f));
    let _e377 = frag;
    grain = fract((52.982918f * fract(dot(_e377, vec2<f32>(0.06711056f, 0.00583715f)))));
    let _e386 = color_1;
    let _e387 = grain;
    color_1 = (_e386 + vec3(((_e387 - 0.5f) / 255f)));
    let _e394 = color_1;
    let _e400 = alpha;
    let _e401 = (clamp(_e394, vec3(0f), vec3(1f)) * _e400);
    let _e402 = alpha;
    fragColor = vec4<f32>(_e401.x, _e401.y, _e401.z, _e402);
    return;
}

fn main_1() {
    var c_1: vec3<f32>;
    var l: f32;

    run();
    let _e19 = fragColor;
    let _e25 = sceneU.v[0];
    c_1 = clamp((_e19.xyz * (1f + _e25.x)), vec3(0f), vec3(1f));
    let _e35 = c_1;
    l = dot(_e35, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e42 = c_1;
    let _e43 = l;
    let _e44 = l;
    let _e52 = l;
    c_1 = (_e42 * ((_e43 - (max((_e44 - 0.42f), 0f) * 0.62f)) / max(_e52, 0.001f)));
    let _e57 = c_1;
    let _e58 = fragColor;
    fragColor = vec4<f32>(_e57.x, _e57.y, _e57.z, _e58.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e36 = fragColor;
    return FragmentOutput(_e36);
}
