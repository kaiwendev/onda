struct U {
    v: array<vec4<f32>, 8>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uScale: f32 = 1f;
const uRotation: f32 = 0f;
const uWave: f32 = 1f;
const uRipple: f32 = 1f;
const uFold: f32 = 1f;
const uShift: vec2<f32> = vec2<f32>(0f, 0f);
const uPointer: vec4<f32> = vec4<f32>(0f, 1f, 0f, 0.32f);
const uDrag: vec2<f32> = vec2<f32>(0f, 0f);
const uColor: vec3<f32> = vec3<f32>(0.36862746f, 0.5411765f, 0.22745098f);
const uSheenColor: vec3<f32> = vec3<f32>(0.9137255f, 1f, 0.76862746f);
const uNoiseIntensity: f32 = 1.5f;
const uDepth: f32 = 0.5f;
const uSheen: f32 = 0.5f;
const uGlow: f32 = 0.3f;
const uLightMode: f32 = 0f;
const uLight: vec3<f32> = vec3<f32>(-0.55f, 0.7f, 0f);
const uPresence: f32 = 1f;
const uFade: f32 = 0f;
const e: f32 = 2.7182817f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
@group(0) @binding(2) 
var uBloom: texture_2d<f32>;
@group(0) @binding(1) 
var soft: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn noise(texCoord: vec2<f32>) -> f32 {
    var texCoord_1: vec2<f32>;
    var G: f32 = e;
    var r: vec2<f32>;

    texCoord_1 = texCoord;
    let _e28 = G;
    let _e29 = G;
    let _e30 = texCoord_1;
    r = (_e28 * sin((_e29 * _e30)));
    let _e35 = r;
    let _e37 = r;
    let _e41 = texCoord_1;
    return fract(((_e35.x * _e37.y) * (1f + _e41.x)));
}

fn rotateUvs(uv: vec2<f32>, angle: f32) -> vec2<f32> {
    var uv_1: vec2<f32>;
    var angle_1: f32;
    var c: f32;
    var s: f32;
    var rot: mat2x2<f32>;

    uv_1 = uv;
    angle_1 = angle;
    let _e29 = angle_1;
    c = cos(_e29);
    let _e32 = angle_1;
    s = sin(_e32);
    let _e35 = c;
    let _e36 = s;
    let _e38 = s;
    let _e39 = c;
    rot = mat2x2<f32>(vec2<f32>(_e35, -(_e36)), vec2<f32>(_e38, _e39));
    let _e44 = rot;
    let _e45 = uv_1;
    return (_e44 * _e45);
}

fn bend(uv_2: vec2<f32>) -> vec2<f32> {
    var uv_3: vec2<f32>;
    var aspect: vec2<f32>;
    var offset: vec2<f32>;
    var touch: f32;
    var i: i32 = 0i;
    var wave: vec4<f32>;
    var q: vec2<f32>;
    var dist: f32;
    var front: f32;
    var ring: f32;

    uv_3 = uv_2;
    let _e30 = sceneU.v[1];
    let _e36 = sceneU.v[1];
    aspect = vec2<f32>((_e30.x / _e36.y), 1f);
    let _e43 = uv_3;
    let _e51 = aspect;
    offset = ((_e43 - vec2<f32>(0f, 1f)) * _e51);
    let _e59 = offset;
    let _e60 = offset;
    touch = (0f * exp((-(dot(_e59, _e60)) / 0.1024f)));
    let _e78 = uv_3;
    let _e79 = touch;
    uv_3 = (_e78 - (uDrag * _e79));
    loop {
        let _e84 = i;
        if !((_e84 < 4i)) {
            break;
        }
        {
            let _e92 = i;
            let _e97 = sceneU.v[(3i + i32(_e92))];
            wave = _e97;
            let _e99 = wave;
            if (_e99.w <= 0f) {
                continue;
            }
            let _e103 = uv_3;
            let _e104 = wave;
            let _e107 = aspect;
            q = ((_e103 - _e104.xy) * _e107);
            let _e110 = q;
            dist = length(_e110);
            let _e113 = dist;
            let _e114 = wave;
            front = (_e113 - _e114.z);
            let _e118 = front;
            let _e120 = front;
            let _e125 = wave;
            ring = (exp(((-(_e118) * _e120) * 60f)) * _e125.w);
            let _e129 = uv_3;
            let _e130 = q;
            let _e131 = dist;
            let _e136 = aspect;
            let _e138 = ring;
            let _e142 = front;
            uv_3 = (_e129 + (((((_e130 / vec2(max(_e131, 0.0001f))) / _e136) * _e138) * 0.034f) * sin((_e142 * 34f))));
        }
        continuing {
            let _e88 = i;
            i = (_e88 + 1i);
        }
    }
    let _e148 = uv_3;
    return _e148;
}

fn silk(vUv: vec2<f32>) -> f32 {
    var vUv_1: vec2<f32>;
    var uv_4: vec2<f32>;
    var tex: vec2<f32>;
    var tOffset: f32;

    vUv_1 = vUv;
    let _e27 = vUv_1;
    let _e29 = rotateUvs((_e27 * uScale), uRotation);
    uv_4 = _e29;
    let _e31 = uv_4;
    tex = ((_e31 * uScale) + uShift);
    let _e38 = sceneU.v[2];
    tOffset = _e38.x;
    let _e42 = tex;
    let _e48 = tex;
    let _e51 = tOffset;
    tex.y = (_e42.y + (0.03f * sin(((8f * _e48.x) - _e51))));
    let _e61 = tex;
    let _e63 = tex;
    let _e67 = tex;
    let _e71 = tex;
    let _e78 = tOffset;
    let _e83 = tex;
    let _e85 = tex;
    let _e89 = tOffset;
    return (0.6f + (0.4f * sin(((5f * (((_e61.x + _e63.y) + cos(((3f * _e67.x) + (5f * _e71.y)))) + (0.02f * _e78))) + (uRipple * sin((20f * ((_e83.x + _e85.y) - (0.1f * _e89)))))))));
}

fn smootherstep01_(t: f32) -> f32 {
    var t_1: f32;

    t_1 = t;
    let _e27 = t_1;
    t_1 = clamp(_e27, 0f, 1f);
    let _e31 = t_1;
    let _e32 = t_1;
    let _e34 = t_1;
    let _e36 = t_1;
    let _e37 = t_1;
    return (((_e31 * _e32) * _e34) * ((_e36 * ((_e37 * 6f) - 15f)) + 10f));
}

fn softClip(c_1: vec3<f32>) -> vec3<f32> {
    var c_2: vec3<f32>;
    var over: vec3<f32>;

    c_2 = c_1;
    let _e27 = c_2;
    over = max((_e27 - vec3(0.75f)), vec3(0f));
    let _e35 = c_2;
    let _e41 = over;
    return (min(_e35, vec3(0.75f)) + (0.25f * (vec3(1f) - exp((-(_e41) * 4f)))));
}

fn run() {
    var vUv_2: vec2<f32>;
    var coord: vec2<f32>;
    var pattern: f32;
    var rnd: f32;
    var n: f32;
    var gx: f32;
    var gy: f32;
    var normal: vec3<f32>;
    var toLight: vec3<f32> = vec3<f32>(-0.44684443f, 0.5687111f, 0.69057775f);
    var relief: f32;
    var halfway: vec3<f32>;
    var gloss: f32;
    var crest: f32;
    var shine: f32;
    var bloom: f32 = 0f;
    var result: vec3<f32>;
    var fold: f32;
    var specular: f32;
    var shadowColor: vec3<f32> = vec3<f32>(0.24329413f, 0.3571765f, 0.15011765f);
    var bodyColor: vec3<f32> = vec3<f32>(0.4349804f, 0.63858825f, 0.26839215f);
    var lightBase: vec3<f32>;
    var fineNoise: f32;
    var grainSignal: f32;
    var grainStrength: f32 = 0.056999996f;
    var grain: f32;
    var floorValue: f32;
    var local: f32;
    var curve: f32;
    var local_1: f32;
    var shade: f32;
    var tone: vec3<f32>;
    var lit: vec3<f32>;
    var tint: vec3<f32>;
    var extra: vec3<f32>;
    var blend: f32 = 1f;
    var edge: f32 = 0f;
    var mask: f32 = 1f;
    var alpha: f32;

    let _e26 = gl_FragCoord_1;
    let _e31 = sceneU.v[1];
    vUv_2 = (_e26.xy / _e31.xy);
    let _e35 = vUv_2;
    let _e36 = bend(_e35);
    coord = _e36;
    let _e38 = coord;
    let _e39 = silk(_e38);
    pattern = _e39;
    let _e41 = gl_FragCoord_1;
    let _e43 = noise(_e41.xy);
    rnd = _e43;
    let _e45 = pattern;
    n = clamp(((_e45 - 0.2f) / 0.8f), 0f, 1f);
    let _e54 = coord;
    let _e58 = sceneU.v[7];
    let _e64 = silk((_e54 + vec2<f32>(_e58.x, 0f)));
    let _e65 = pattern;
    gx = (_e64 - _e65);
    let _e68 = coord;
    let _e73 = sceneU.v[7];
    let _e78 = silk((_e68 + vec2<f32>(0f, _e73.y)));
    let _e79 = pattern;
    gy = (_e78 - _e79);
    let _e82 = gx;
    let _e86 = gy;
    normal = normalize(vec3<f32>((-(_e82) * 26f), (-(_e86) * 26f), 1f));
    let _e108 = normal;
    let _e109 = toLight;
    let _e111 = toLight;
    relief = (1f + (((dot(_e108, _e109) - _e111.z) * 1.8f) * uDepth));
    let _e119 = toLight;
    halfway = normalize((_e119 + vec3<f32>(0f, 0f, 1f)));
    let _e127 = normal;
    let _e128 = halfway;
    let _e136 = n;
    gloss = (pow(max(dot(_e127, _e128), 0f), 48f) * smoothstep(0.25f, 0.85f, _e136));
    let _e140 = n;
    crest = pow(_e140, 5f);
    let _e144 = gloss;
    let _e147 = crest;
    shine = ((((_e144 * 0.85f) + (_e147 * 0.4f)) * uSheen) * 1f);
    if true {
        {
            let _e167 = bloom;
            let _e168 = vUv_2;
            let _e170 = textureSampleLevel(uBloom, soft, _e168, 1f);
            bloom = (_e167 + (_e170.x * 0.35f));
            let _e175 = bloom;
            let _e176 = vUv_2;
            let _e178 = textureSampleLevel(uBloom, soft, _e176, 2f);
            bloom = (_e175 + (_e178.x * 0.3f));
            let _e183 = bloom;
            let _e184 = vUv_2;
            let _e186 = textureSampleLevel(uBloom, soft, _e184, 3f);
            bloom = (_e183 + (_e186.x * 0.2f));
            let _e191 = bloom;
            let _e192 = vUv_2;
            let _e194 = textureSampleLevel(uBloom, soft, _e192, 4f);
            bloom = (_e191 + (_e194.x * 0.15f));
        }
    }
    if false {
        {
            let _e205 = pattern;
            fold = smoothstep(0.28f, 0.9f, _e205);
            let _e210 = pattern;
            specular = smoothstep(0.72f, 0.98f, _e210);
            let _e247 = shadowColor;
            let _e248 = bodyColor;
            let _e249 = fold;
            let _e253 = relief;
            lightBase = (mix(_e247, _e248, vec3(_e249)) * mix(1f, _e253, 0.6f));
            let _e258 = lightBase;
            let _e261 = specular;
            let _e264 = shine;
            let _e268 = bloom;
            lightBase = mix(_e258, vec3(1f), vec3(clamp((((_e261 * 0.92f) + (_e264 * 0.22f)) + ((_e268 * uGlow) * 0.2f)), 0f, 1f)));
            let _e278 = gl_FragCoord_1;
            let _e286 = noise(((_e278.xy * 0.63f) + vec2<f32>(17f, 41f)));
            fineNoise = _e286;
            let _e288 = rnd;
            let _e289 = fineNoise;
            grainSignal = ((_e288 + _e289) - 1f);
            let _e301 = lightBase;
            let _e302 = grainSignal;
            let _e303 = grainStrength;
            result = clamp((_e301 + vec3((_e302 * _e303))), vec3(0f), vec3(1f));
        }
    } else {
        {
            let _e312 = rnd;
            grain = ((_e312 / 15f) * uNoiseIntensity);
            floorValue = mix(0.2f, 0.03f, uDepth);
            if true {
                let _e325 = n;
                local = pow(_e325, 1.7f);
            } else {
                let _e332 = n;
                local = _e332;
            }
            let _e334 = local;
            curve = _e334;
            if true {
                let _e339 = floorValue;
                let _e341 = floorValue;
                let _e343 = curve;
                local_1 = (_e339 + ((1f - _e341) * _e343));
            } else {
                let _e346 = pattern;
                local_1 = _e346;
            }
            let _e348 = local_1;
            shade = _e348;
            let _e363 = n;
            tone = mix(uColor, vec3<f32>(0.23526219f, 0.41052672f, 0.11681196f), vec3(((1f - _e363) * uDepth)));
            let _e369 = tone;
            let _e370 = shade;
            let _e372 = relief;
            let _e374 = grain;
            lit = (((_e369 * _e370) * _e372) - vec3(_e374));
            tint = mix(uColor, uSheenColor, vec3(0.8f));
            let _e390 = tint;
            let _e391 = shine;
            let _e392 = bloom;
            extra = (_e390 * (_e391 + ((_e392 * uGlow) * 0.55f)));
            let _e408 = lit;
            let _e414 = lit;
            let _e415 = extra;
            let _e417 = softClip((_e414 + _e415));
            let _e423 = blend;
            result = mix(clamp(_e408, vec3(0f), vec3(1f)), clamp(_e417, vec3(0f), vec3(1f)), vec3(_e423));
        }
    }
    let _e432 = edge;
    if (_e432 > 0f) {
        {
            let _e435 = vUv_2;
            let _e437 = edge;
            let _e439 = smootherstep01_((_e435.x / _e437));
            let _e441 = vUv_2;
            let _e444 = edge;
            let _e446 = smootherstep01_(((1f - _e441.x) / _e444));
            mask = (_e439 * _e446);
            let _e448 = mask;
            let _e449 = vUv_2;
            let _e451 = edge;
            let _e453 = smootherstep01_((_e449.y / _e451));
            let _e455 = vUv_2;
            let _e458 = edge;
            let _e460 = smootherstep01_(((1f - _e455.y) / _e458));
            mask = (_e448 * (_e453 * _e460));
        }
    }
    let _e463 = mask;
    alpha = (uPresence * _e463);
    let _e466 = result;
    let _e467 = alpha;
    let _e468 = (_e466 * _e467);
    let _e469 = alpha;
    fragColor = vec4<f32>(_e468.x, _e468.y, _e468.z, _e469);
    return;
}

fn main_1() {
    var c_3: vec3<f32>;
    var l: f32;

    run();
    let _e26 = fragColor;
    let _e32 = sceneU.v[0];
    c_3 = clamp((_e26.xyz * (1f + _e32.x)), vec3(0f), vec3(1f));
    let _e42 = c_3;
    l = dot(_e42, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e49 = c_3;
    let _e50 = l;
    let _e51 = l;
    let _e59 = l;
    c_3 = (_e49 * ((_e50 - (max((_e51 - 0.42f), 0f) * 0.62f)) / max(_e59, 0.001f)));
    let _e64 = c_3;
    let _e65 = fragColor;
    fragColor = vec4<f32>(_e64.x, _e64.y, _e64.z, _e65.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e50 = fragColor;
    return FragmentOutput(_e50);
}
