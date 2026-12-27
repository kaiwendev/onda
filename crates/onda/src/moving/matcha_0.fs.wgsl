struct U {
    v: array<vec4<f32>, 7>,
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
const e: f32 = 2.7182817f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn noise(texCoord: vec2<f32>) -> f32 {
    var texCoord_1: vec2<f32>;
    var G: f32 = e;
    var r: vec2<f32>;

    texCoord_1 = texCoord;
    let _e16 = G;
    let _e17 = G;
    let _e18 = texCoord_1;
    r = (_e16 * sin((_e17 * _e18)));
    let _e23 = r;
    let _e25 = r;
    let _e29 = texCoord_1;
    return fract(((_e23.x * _e25.y) * (1f + _e29.x)));
}

fn rotateUvs(uv: vec2<f32>, angle: f32) -> vec2<f32> {
    var uv_1: vec2<f32>;
    var angle_1: f32;
    var c: f32;
    var s: f32;
    var rot: mat2x2<f32>;

    uv_1 = uv;
    angle_1 = angle;
    let _e17 = angle_1;
    c = cos(_e17);
    let _e20 = angle_1;
    s = sin(_e20);
    let _e23 = c;
    let _e24 = s;
    let _e26 = s;
    let _e27 = c;
    rot = mat2x2<f32>(vec2<f32>(_e23, -(_e24)), vec2<f32>(_e26, _e27));
    let _e32 = rot;
    let _e33 = uv_1;
    return (_e32 * _e33);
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
    let _e18 = sceneU.v[1];
    let _e24 = sceneU.v[1];
    aspect = vec2<f32>((_e18.x / _e24.y), 1f);
    let _e31 = uv_3;
    let _e39 = aspect;
    offset = ((_e31 - vec2<f32>(0f, 1f)) * _e39);
    let _e47 = offset;
    let _e48 = offset;
    touch = (0f * exp((-(dot(_e47, _e48)) / 0.1024f)));
    let _e66 = uv_3;
    let _e67 = touch;
    uv_3 = (_e66 - (uDrag * _e67));
    loop {
        let _e72 = i;
        if !((_e72 < 4i)) {
            break;
        }
        {
            let _e80 = i;
            let _e85 = sceneU.v[(3i + i32(_e80))];
            wave = _e85;
            let _e87 = wave;
            if (_e87.w <= 0f) {
                continue;
            }
            let _e91 = uv_3;
            let _e92 = wave;
            let _e95 = aspect;
            q = ((_e91 - _e92.xy) * _e95);
            let _e98 = q;
            dist = length(_e98);
            let _e101 = dist;
            let _e102 = wave;
            front = (_e101 - _e102.z);
            let _e106 = front;
            let _e108 = front;
            let _e113 = wave;
            ring = (exp(((-(_e106) * _e108) * 60f)) * _e113.w);
            let _e117 = uv_3;
            let _e118 = q;
            let _e119 = dist;
            let _e124 = aspect;
            let _e126 = ring;
            let _e130 = front;
            uv_3 = (_e117 + (((((_e118 / vec2(max(_e119, 0.0001f))) / _e124) * _e126) * 0.034f) * sin((_e130 * 34f))));
        }
        continuing {
            let _e76 = i;
            i = (_e76 + 1i);
        }
    }
    let _e136 = uv_3;
    return _e136;
}

fn silk(vUv: vec2<f32>) -> f32 {
    var vUv_1: vec2<f32>;
    var uv_4: vec2<f32>;
    var tex: vec2<f32>;
    var tOffset: f32;

    vUv_1 = vUv;
    let _e15 = vUv_1;
    let _e17 = rotateUvs((_e15 * uScale), uRotation);
    uv_4 = _e17;
    let _e19 = uv_4;
    tex = ((_e19 * uScale) + uShift);
    let _e26 = sceneU.v[2];
    tOffset = _e26.x;
    let _e30 = tex;
    let _e36 = tex;
    let _e39 = tOffset;
    tex.y = (_e30.y + (0.03f * sin(((8f * _e36.x) - _e39))));
    let _e49 = tex;
    let _e51 = tex;
    let _e55 = tex;
    let _e59 = tex;
    let _e66 = tOffset;
    let _e71 = tex;
    let _e73 = tex;
    let _e77 = tOffset;
    return (0.6f + (0.4f * sin(((5f * (((_e49.x + _e51.y) + cos(((3f * _e55.x) + (5f * _e59.y)))) + (0.02f * _e66))) + (uRipple * sin((20f * ((_e71.x + _e73.y) - (0.1f * _e77)))))))));
}

fn main_1() {
    var vUv_2: vec2<f32>;
    var pattern: f32;
    var n: f32;

    let _e14 = gl_FragCoord_1;
    let _e19 = sceneU.v[1];
    vUv_2 = (_e14.xy / _e19.xy);
    let _e23 = vUv_2;
    let _e24 = bend(_e23);
    let _e25 = silk(_e24);
    pattern = _e25;
    let _e27 = pattern;
    n = clamp(((_e27 - 0.2f) / 0.8f), 0f, 1f);
    let _e36 = n;
    fragColor = vec4<f32>(pow(_e36, 6f), 0f, 0f, 1f);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e26 = fragColor;
    return FragmentOutput(_e26);
}
