struct U {
    v: array<vec4<f32>, 3>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uExact: f32 = 0f;
const uDecode: f32 = 1f;
const uBloom: f32 = 0f;
const uFade: f32 = 0f;
const uLightMode: f32 = 0f;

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

fn tap(uv: vec2<f32>) -> vec3<f32> {
    var uv_1: vec2<f32>;

    uv_1 = uv;
    let _e17 = uv_1;
    let _e19 = textureSampleLevel(uScene, soft, _e17, 0f);
    return _e19.xyz;
}

fn bicubic(uv_2: vec2<f32>) -> vec3<f32> {
    var uv_3: vec2<f32>;
    var position: vec2<f32>;
    var center: vec2<f32>;
    var f: vec2<f32>;
    var w0_: vec2<f32>;
    var w1_: vec2<f32>;
    var w2_: vec2<f32>;
    var w3_: vec2<f32>;
    var w12_: vec2<f32>;
    var t0_: vec2<f32>;
    var t3_: vec2<f32>;
    var t12_: vec2<f32>;
    var result: vec3<f32>;

    uv_3 = uv_2;
    let _e17 = uv_3;
    let _e21 = sceneU.v[1];
    position = (_e17 * _e21.xy);
    let _e25 = position;
    center = (floor((_e25 - vec2(0.5f))) + vec2(0.5f));
    let _e34 = position;
    let _e35 = center;
    f = (_e34 - _e35);
    let _e38 = f;
    let _e41 = f;
    let _e44 = f;
    w0_ = (_e38 * (vec2(-0.5f) + (_e41 * (vec2(1f) - (0.5f * _e44)))));
    let _e54 = f;
    let _e55 = f;
    let _e60 = f;
    w1_ = (vec2(1f) + ((_e54 * _e55) * (vec2(-2.5f) + (1.5f * _e60))));
    let _e68 = f;
    let _e70 = f;
    let _e73 = f;
    w2_ = (_e68 * (vec2(0.5f) + (_e70 * (vec2(2f) - (1.5f * _e73)))));
    let _e82 = f;
    let _e83 = f;
    let _e88 = f;
    w3_ = ((_e82 * _e83) * (vec2(-0.5f) + (0.5f * _e88)));
    let _e94 = w1_;
    let _e95 = w2_;
    w12_ = (_e94 + _e95);
    let _e98 = center;
    let _e105 = sceneU.v[1];
    t0_ = ((_e98 - vec2(1f)) / _e105.xy);
    let _e109 = center;
    let _e116 = sceneU.v[1];
    t3_ = ((_e109 + vec2(2f)) / _e116.xy);
    let _e120 = center;
    let _e121 = w2_;
    let _e122 = w12_;
    let _e128 = sceneU.v[1];
    t12_ = ((_e120 + (_e121 / _e122)) / _e128.xy);
    let _e132 = t0_;
    let _e134 = t0_;
    let _e137 = tap(vec2<f32>(_e132.x, _e134.y));
    let _e138 = w0_;
    let _e141 = w0_;
    result = ((_e137 * _e138.x) * _e141.y);
    let _e145 = result;
    let _e146 = t12_;
    let _e148 = t0_;
    let _e151 = tap(vec2<f32>(_e146.x, _e148.y));
    let _e152 = w12_;
    let _e155 = w0_;
    result = (_e145 + ((_e151 * _e152.x) * _e155.y));
    let _e159 = result;
    let _e160 = t3_;
    let _e162 = t0_;
    let _e165 = tap(vec2<f32>(_e160.x, _e162.y));
    let _e166 = w3_;
    let _e169 = w0_;
    result = (_e159 + ((_e165 * _e166.x) * _e169.y));
    let _e173 = result;
    let _e174 = t0_;
    let _e176 = t12_;
    let _e179 = tap(vec2<f32>(_e174.x, _e176.y));
    let _e180 = w0_;
    let _e183 = w12_;
    result = (_e173 + ((_e179 * _e180.x) * _e183.y));
    let _e187 = result;
    let _e188 = t12_;
    let _e190 = t12_;
    let _e193 = tap(vec2<f32>(_e188.x, _e190.y));
    let _e194 = w12_;
    let _e197 = w12_;
    result = (_e187 + ((_e193 * _e194.x) * _e197.y));
    let _e201 = result;
    let _e202 = t3_;
    let _e204 = t12_;
    let _e207 = tap(vec2<f32>(_e202.x, _e204.y));
    let _e208 = w3_;
    let _e211 = w12_;
    result = (_e201 + ((_e207 * _e208.x) * _e211.y));
    let _e215 = result;
    let _e216 = t0_;
    let _e218 = t3_;
    let _e221 = tap(vec2<f32>(_e216.x, _e218.y));
    let _e222 = w0_;
    let _e225 = w3_;
    result = (_e215 + ((_e221 * _e222.x) * _e225.y));
    let _e229 = result;
    let _e230 = t12_;
    let _e232 = t3_;
    let _e235 = tap(vec2<f32>(_e230.x, _e232.y));
    let _e236 = w12_;
    let _e239 = w3_;
    result = (_e229 + ((_e235 * _e236.x) * _e239.y));
    let _e243 = result;
    let _e244 = t3_;
    let _e246 = t3_;
    let _e249 = tap(vec2<f32>(_e244.x, _e246.y));
    let _e250 = w3_;
    let _e253 = w3_;
    result = (_e243 + ((_e249 * _e250.x) * _e253.y));
    let _e257 = result;
    return max(_e257, vec3(0f));
}

fn smootherstep01_(t: f32) -> f32 {
    var t_1: f32;

    t_1 = t;
    let _e17 = t_1;
    t_1 = clamp(_e17, 0f, 1f);
    let _e21 = t_1;
    let _e22 = t_1;
    let _e24 = t_1;
    let _e26 = t_1;
    let _e27 = t_1;
    return (((_e21 * _e22) * _e24) * ((_e26 * ((_e27 * 6f) - 15f)) + 10f));
}

fn run() {
    var uv_4: vec2<f32>;
    var local: vec3<f32>;
    var col: vec3<f32>;
    var halo: vec3<f32>;
    var local_1: f32;
    var mask: f32 = 1f;
    var edge: f32 = 0f;
    var energy: f32;
    var hue: vec3<f32>;
    var neutral: f32;
    var pigment: vec3<f32>;
    var coverage: f32;

    let _e16 = gl_FragCoord_1;
    let _e21 = sceneU.v[2];
    uv_4 = (_e16.xy / _e21.xy);
    if false {
        let _e28 = gl_FragCoord_1;
        let _e32 = textureLoad(uScene, vec2<i32>(_e28.xy), 0i);
        local = _e32.xyz;
    } else {
        let _e34 = uv_4;
        let _e35 = bicubic(_e34);
        local = _e35;
    }
    let _e37 = local;
    col = _e37;
    if false {
        {
            let _e42 = uv_4;
            let _e43 = textureSample(uBloom0_, soft, _e42);
            halo = (_e43.xyz * 0.42f);
            let _e48 = halo;
            let _e49 = uv_4;
            let _e50 = textureSample(uBloom1_, soft, _e49);
            halo = (_e48 + (_e50.xyz * 0.3f));
            let _e55 = halo;
            let _e56 = uv_4;
            let _e57 = textureSample(uBloom2_, soft, _e56);
            halo = (_e55 + (_e57.xyz * 0.18f));
            let _e62 = halo;
            let _e63 = uv_4;
            let _e64 = textureSample(uBloom3_, soft, _e63);
            halo = (_e62 + (_e64.xyz * 0.1f));
            let _e69 = col;
            let _e70 = halo;
            if false {
                local_1 = 0.25f;
            } else {
                local_1 = 1f;
            }
            let _e78 = local_1;
            col = (_e69 + ((_e70 * uBloom) * _e78));
        }
    }
    let _e81 = col;
    col = clamp((_e81 * uDecode), vec3(0f), vec3(1f));
    let _e94 = edge;
    if (_e94 > 0f) {
        {
            let _e97 = mask;
            let _e98 = uv_4;
            let _e100 = edge;
            let _e102 = smootherstep01_((_e98.x / _e100));
            let _e104 = uv_4;
            let _e107 = edge;
            let _e109 = smootherstep01_(((1f - _e104.x) / _e107));
            mask = (_e97 * (_e102 * _e109));
            let _e112 = mask;
            let _e113 = uv_4;
            let _e115 = edge;
            let _e117 = smootherstep01_((_e113.y / _e115));
            let _e119 = uv_4;
            let _e122 = edge;
            let _e124 = smootherstep01_(((1f - _e119.y) / _e122));
            mask = (_e112 * (_e117 * _e124));
        }
    }
    if false {
        {
            let _e130 = col;
            let _e132 = col;
            let _e135 = col;
            energy = max(max(_e130.x, _e132.y), _e135.z);
            let _e139 = col;
            let _e140 = energy;
            hue = (_e139 / vec3(max(_e140, 0.0001f)));
            let _e146 = hue;
            let _e148 = hue;
            let _e150 = hue;
            neutral = min(_e146.x, min(_e148.y, _e150.z));
            let _e155 = hue;
            let _e156 = neutral;
            hue = max((_e155 - vec3((_e156 * 0.68f))), vec3(0f));
            let _e164 = hue;
            let _e165 = hue;
            let _e167 = hue;
            let _e169 = hue;
            hue = (_e164 / vec3(max(max(_e165.x, max(_e167.y, _e169.z)), 0.0001f)));
            let _e177 = hue;
            let _e178 = hue;
            let _e179 = hue;
            pigment = (mix(_e177, (_e178 * _e179), vec3(0.24f)) * 0.64f);
            let _e189 = energy;
            coverage = smoothstep(0.001f, 0.32f, _e189);
            let _e192 = coverage;
            let _e197 = mask;
            coverage = ((pow(_e192, 0.72f) * 0.92f) * _e197);
            let _e199 = pigment;
            let _e200 = coverage;
            let _e201 = (_e199 * _e200);
            let _e202 = coverage;
            fragColor = vec4<f32>(_e201.x, _e201.y, _e201.z, _e202);
            return;
        }
    } else {
        {
            let _e207 = col;
            let _e208 = mask;
            col = (_e207 * _e208);
            let _e210 = col;
            let _e211 = col;
            let _e213 = col;
            let _e215 = col;
            fragColor = vec4<f32>(_e210.x, _e210.y, _e210.z, max(_e211.x, max(_e213.y, _e215.z)));
            return;
        }
    }
}

fn main_1() {
    var c: vec3<f32>;
    var l: f32;

    run();
    let _e16 = fragColor;
    let _e22 = sceneU.v[0];
    c = clamp((_e16.xyz * (1f + _e22.x)), vec3(0f), vec3(1f));
    let _e32 = c;
    l = dot(_e32, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e39 = c;
    let _e40 = l;
    let _e41 = l;
    let _e49 = l;
    c = (_e39 * ((_e40 - (max((_e41 - 0.42f), 0f) * 0.62f)) / max(_e49, 0.001f)));
    let _e54 = c;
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
