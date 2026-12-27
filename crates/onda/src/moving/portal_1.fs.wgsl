struct U {
    v: array<vec4<f32>, 7>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uPillarRot: vec2<f32> = vec2<f32>(0.9063078f, 0.42261827f);
const uShift: f32 = 0f;
const uIntensity: f32 = 1.1f;
const uNoiseIntensity: f32 = 0.5f;
const uLightMode: f32 = 0f;
const uNeutral: f32 = 0f;
const uBloom: f32 = 0.5f;
const uFade: f32 = 0f;
const uReveal: f32 = 10000f;
const uFlare: f32 = 0f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
@group(0) @binding(2) 
var uField: texture_2d<f32>;
@group(0) @binding(1) 
var soft: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn tap(uv: vec2<f32>) -> vec3<f32> {
    var uv_1: vec2<f32>;

    uv_1 = uv;
    let _e18 = uv_1;
    let _e20 = textureSampleLevel(uField, soft, _e18, 0f);
    return _e20.xyz;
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
    var result: vec3<f32> = vec3(0f);

    uv_3 = uv_2;
    let _e18 = uv_3;
    let _e22 = sceneU.v[1];
    position = (_e18 * _e22.xy);
    let _e26 = position;
    center = (floor((_e26 - vec2(0.5f))) + vec2(0.5f));
    let _e35 = position;
    let _e36 = center;
    f = (_e35 - _e36);
    let _e39 = f;
    let _e42 = f;
    let _e45 = f;
    w0_ = (_e39 * (vec2(-0.5f) + (_e42 * (vec2(1f) - (0.5f * _e45)))));
    let _e55 = f;
    let _e56 = f;
    let _e61 = f;
    w1_ = (vec2(1f) + ((_e55 * _e56) * (vec2(-2.5f) + (1.5f * _e61))));
    let _e69 = f;
    let _e71 = f;
    let _e74 = f;
    w2_ = (_e69 * (vec2(0.5f) + (_e71 * (vec2(2f) - (1.5f * _e74)))));
    let _e83 = f;
    let _e84 = f;
    let _e89 = f;
    w3_ = ((_e83 * _e84) * (vec2(-0.5f) + (0.5f * _e89)));
    let _e95 = w1_;
    let _e96 = w2_;
    w12_ = (_e95 + _e96);
    let _e99 = center;
    let _e106 = sceneU.v[1];
    t0_ = ((_e99 - vec2(1f)) / _e106.xy);
    let _e110 = center;
    let _e117 = sceneU.v[1];
    t3_ = ((_e110 + vec2(2f)) / _e117.xy);
    let _e121 = center;
    let _e122 = w2_;
    let _e123 = w12_;
    let _e129 = sceneU.v[1];
    t12_ = ((_e121 + (_e122 / _e123)) / _e129.xy);
    let _e136 = result;
    let _e137 = t0_;
    let _e139 = t0_;
    let _e142 = tap(vec2<f32>(_e137.x, _e139.y));
    let _e143 = w0_;
    let _e146 = w0_;
    result = (_e136 + ((_e142 * _e143.x) * _e146.y));
    let _e150 = result;
    let _e151 = t12_;
    let _e153 = t0_;
    let _e156 = tap(vec2<f32>(_e151.x, _e153.y));
    let _e157 = w12_;
    let _e160 = w0_;
    result = (_e150 + ((_e156 * _e157.x) * _e160.y));
    let _e164 = result;
    let _e165 = t3_;
    let _e167 = t0_;
    let _e170 = tap(vec2<f32>(_e165.x, _e167.y));
    let _e171 = w3_;
    let _e174 = w0_;
    result = (_e164 + ((_e170 * _e171.x) * _e174.y));
    let _e178 = result;
    let _e179 = t0_;
    let _e181 = t12_;
    let _e184 = tap(vec2<f32>(_e179.x, _e181.y));
    let _e185 = w0_;
    let _e188 = w12_;
    result = (_e178 + ((_e184 * _e185.x) * _e188.y));
    let _e192 = result;
    let _e193 = t12_;
    let _e195 = t12_;
    let _e198 = tap(vec2<f32>(_e193.x, _e195.y));
    let _e199 = w12_;
    let _e202 = w12_;
    result = (_e192 + ((_e198 * _e199.x) * _e202.y));
    let _e206 = result;
    let _e207 = t3_;
    let _e209 = t12_;
    let _e212 = tap(vec2<f32>(_e207.x, _e209.y));
    let _e213 = w3_;
    let _e216 = w12_;
    result = (_e206 + ((_e212 * _e213.x) * _e216.y));
    let _e220 = result;
    let _e221 = t0_;
    let _e223 = t3_;
    let _e226 = tap(vec2<f32>(_e221.x, _e223.y));
    let _e227 = w0_;
    let _e230 = w3_;
    result = (_e220 + ((_e226 * _e227.x) * _e230.y));
    let _e234 = result;
    let _e235 = t12_;
    let _e237 = t3_;
    let _e240 = tap(vec2<f32>(_e235.x, _e237.y));
    let _e241 = w12_;
    let _e244 = w3_;
    result = (_e234 + ((_e240 * _e241.x) * _e244.y));
    let _e248 = result;
    let _e249 = t3_;
    let _e251 = t3_;
    let _e254 = tap(vec2<f32>(_e249.x, _e251.y));
    let _e255 = w3_;
    let _e258 = w3_;
    result = (_e248 + ((_e254 * _e255.x) * _e258.y));
    let _e262 = result;
    return max(_e262, vec3(0f));
}

fn smootherstep01_(t: f32) -> f32 {
    var t_1: f32;

    t_1 = t;
    let _e18 = t_1;
    t_1 = clamp(_e18, 0f, 1f);
    let _e22 = t_1;
    let _e23 = t_1;
    let _e25 = t_1;
    let _e27 = t_1;
    let _e28 = t_1;
    return (((_e22 * _e23) * _e25) * ((_e27 * ((_e28 * 6f) - 15f)) + 10f));
}

fn run() {
    var uv_4: vec2<f32>;
    var col: vec3<f32>;
    var l3_: vec4<f32>;
    var l4_: vec4<f32>;
    var l5_: vec4<f32>;
    var l6_: vec4<f32>;
    var halo: f32;
    var tint: vec3<f32>;
    var glow: vec3<f32>;
    var p: vec2<f32>;
    var axis: f32;
    var boost: f32 = 0f;
    var i: i32 = 0i;
    var pulse: vec4<f32>;
    var offset: f32;
    var head: f32;
    var lum: f32;
    var result_1: vec3<f32>;
    var mask: f32;
    var edge: f32 = 0f;
    var energy: f32;
    var hue: vec3<f32>;
    var coverage: f32;
    var tinted: vec3<f32>;
    var ink: vec3<f32>;

    let _e17 = gl_FragCoord_1;
    let _e22 = sceneU.v[2];
    uv_4 = (_e17.xy / _e22.xy);
    let _e26 = uv_4;
    let _e27 = bicubic(_e26);
    col = _e27;
    if true {
        {
            let _e32 = uv_4;
            let _e34 = textureSampleLevel(uField, soft, _e32, 3f);
            l3_ = _e34;
            let _e36 = uv_4;
            let _e38 = textureSampleLevel(uField, soft, _e36, 4f);
            l4_ = _e38;
            let _e40 = uv_4;
            let _e42 = textureSampleLevel(uField, soft, _e40, 5f);
            l5_ = _e42;
            let _e44 = uv_4;
            let _e46 = textureSampleLevel(uField, soft, _e44, 6f);
            l6_ = _e46;
            let _e48 = l3_;
            let _e52 = l4_;
            let _e57 = l5_;
            let _e62 = l6_;
            halo = ((((_e48.w * 0.3f) + (_e52.w * 0.3f)) + (_e57.w * 0.25f)) + (_e62.w * 0.15f));
            let _e68 = l4_;
            let _e70 = l5_;
            tint = (_e68.xyz + _e70.xyz);
            let _e74 = tint;
            let _e75 = tint;
            let _e77 = tint;
            let _e79 = tint;
            tint = (_e74 / vec3(max(max(_e75.x, max(_e77.y, _e79.z)), 0.001f)));
            let _e87 = tint;
            let _e88 = halo;
            glow = clamp((((_e87 * _e88) * uBloom) * 1.1f), vec3(0f), vec3(1f));
            let _e101 = col;
            let _e110 = glow;
            col = (vec3(1f) - ((vec3(1f) - clamp(_e101, vec3(0f), vec3(1f))) * (vec3(1f) - _e110)));
        }
    }
    let _e116 = uv_4;
    let _e125 = sceneU.v[3];
    p = (((_e116 * 2f) - vec2(1f)) * _e125.xy);
    let _e130 = p;
    p.x = (_e130.x - uShift);
    let _e136 = p;
    let _e142 = p;
    axis = ((0.42261827f * _e136.x) + (0.9063078f * _e142.y));
    loop {
        let _e151 = i;
        if !((_e151 < 3i)) {
            break;
        }
        {
            let _e159 = i;
            let _e164 = sceneU.v[(4i + i32(_e159))];
            pulse = _e164;
            let _e166 = pulse;
            if (_e166.y <= 0f) {
                continue;
            }
            let _e170 = axis;
            let _e171 = pulse;
            offset = ((_e170 - _e171.x) / 0.24f);
            let _e177 = boost;
            let _e178 = offset;
            let _e180 = offset;
            let _e183 = pulse;
            boost = (_e177 + (exp((-(_e178) * _e180)) * _e183.y));
        }
        continuing {
            let _e155 = i;
            i = (_e155 + 1i);
        }
    }
    let _e187 = axis;
    head = (((_e187 - uReveal) + 0.35f) / 0.3f);
    let _e194 = boost;
    let _e195 = head;
    let _e197 = head;
    boost = (_e194 + (exp((-(_e195) * _e197)) * uFlare));
    let _e202 = col;
    let _e204 = col;
    let _e206 = col;
    lum = max(_e202.x, max(_e204.y, _e206.z));
    let _e211 = col;
    let _e212 = col;
    let _e213 = lum;
    let _e218 = boost;
    col = (_e211 + ((mix(_e212, vec3(_e213), vec3(0.45f)) * _e218) * 1.8f));
    let _e223 = col;
    let _e224 = gl_FragCoord_1;
    col = (_e223 - vec3(((fract((sin(dot(_e224.xy, vec2<f32>(12.9898f, 78.233f))) * 43758.547f)) / 15f) * uNoiseIntensity)));
    let _e239 = col;
    result_1 = clamp((_e239 * uIntensity), vec3(0f), vec3(1f));
    let _e250 = axis;
    mask = smoothstep(uReveal, 9999.1f, _e250);
    let _e257 = edge;
    if (_e257 > 0f) {
        {
            let _e260 = mask;
            let _e261 = uv_4;
            let _e263 = edge;
            let _e265 = smootherstep01_((_e261.x / _e263));
            let _e267 = uv_4;
            let _e270 = edge;
            let _e272 = smootherstep01_(((1f - _e267.x) / _e270));
            mask = (_e260 * (_e265 * _e272));
            let _e275 = mask;
            let _e276 = uv_4;
            let _e278 = edge;
            let _e280 = smootherstep01_((_e276.y / _e278));
            let _e282 = uv_4;
            let _e285 = edge;
            let _e287 = smootherstep01_(((1f - _e282.y) / _e285));
            mask = (_e275 * (_e280 * _e287));
        }
    }
    if false {
        {
            let _e293 = result_1;
            let _e295 = result_1;
            let _e297 = result_1;
            energy = max(_e293.x, max(_e295.y, _e297.z));
            let _e302 = result_1;
            let _e303 = energy;
            hue = (_e302 / vec3(max(_e303, 0.001f)));
            let _e311 = energy;
            coverage = smoothstep(0.025f, 0.95f, _e311);
            let _e314 = hue;
            hue = pow(clamp(_e314, vec3(0f), vec3(1f)), vec3(1.25f));
            let _e325 = hue;
            let _e326 = coverage;
            let _e329 = mask;
            tinted = mix(vec3(1f), _e325, vec3(((_e326 * 0.94f) * _e329)));
            let _e336 = result_1;
            let _e342 = mask;
            ink = (vec3(1f) - ((pow(_e336, vec3(1.6f)) * 0.85f) * _e342));
            let _e346 = tinted;
            let _e347 = ink;
            result_1 = mix(_e346, _e347, vec3(0f));
        }
    } else {
        {
            let _e351 = result_1;
            let _e352 = mask;
            result_1 = (_e351 * _e352);
        }
    }
    let _e354 = result_1;
    fragColor = vec4<f32>(_e354.x, _e354.y, _e354.z, 1f);
    return;
}

fn main_1() {
    var c: vec3<f32>;

    run();
    let _e17 = fragColor;
    let _e23 = sceneU.v[0];
    c = clamp((_e17.xyz * (1f + _e23.x)), vec3(0f), vec3(1f));
    let _e33 = c;
    c = (_e33 * vec3<f32>(0.62f, 0.42f, 0.72f));
    let _e39 = c;
    let _e40 = fragColor;
    fragColor = vec4<f32>(_e39.x, _e39.y, _e39.z, _e40.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e32 = fragColor;
    return FragmentOutput(_e32);
}
