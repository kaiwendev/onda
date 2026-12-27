struct U {
    v: array<vec4<f32>, 3>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uStrength: f32 = 1.4f;
const uCeiling: f32 = 0.5f;
const uLight: f32 = 0f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
@group(0) @binding(2) 
var uTexture: texture_2d<f32>;
@group(0) @binding(1) 
var soft: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn tent() -> vec4<f32> {
    var sum: vec4<f32>;

    let _e10 = gl_FragCoord_1;
    let _e15 = sceneU.v[2];
    let _e21 = sceneU.v[1];
    let _e29 = textureSample(uTexture, soft, ((_e10.xy / _e15.xy) + (_e21.xy * vec2<f32>(-1f, 0f))));
    sum = _e29;
    let _e31 = sum;
    let _e32 = gl_FragCoord_1;
    let _e37 = sceneU.v[2];
    let _e43 = sceneU.v[1];
    let _e50 = textureSample(uTexture, soft, ((_e32.xy / _e37.xy) + (_e43.xy * vec2<f32>(1f, 0f))));
    sum = (_e31 + _e50);
    let _e52 = sum;
    let _e53 = gl_FragCoord_1;
    let _e58 = sceneU.v[2];
    let _e64 = sceneU.v[1];
    let _e72 = textureSample(uTexture, soft, ((_e53.xy / _e58.xy) + (_e64.xy * vec2<f32>(0f, -1f))));
    sum = (_e52 + _e72);
    let _e74 = sum;
    let _e75 = gl_FragCoord_1;
    let _e80 = sceneU.v[2];
    let _e86 = sceneU.v[1];
    let _e93 = textureSample(uTexture, soft, ((_e75.xy / _e80.xy) + (_e86.xy * vec2<f32>(0f, 1f))));
    sum = (_e74 + _e93);
    let _e95 = sum;
    let _e96 = gl_FragCoord_1;
    let _e101 = sceneU.v[2];
    let _e107 = sceneU.v[1];
    let _e116 = textureSample(uTexture, soft, ((_e96.xy / _e101.xy) + (_e107.xy * vec2<f32>(-0.5f, -0.5f))));
    sum = (_e95 + (_e116 * 2f));
    let _e120 = sum;
    let _e121 = gl_FragCoord_1;
    let _e126 = sceneU.v[2];
    let _e132 = sceneU.v[1];
    let _e140 = textureSample(uTexture, soft, ((_e121.xy / _e126.xy) + (_e132.xy * vec2<f32>(0.5f, -0.5f))));
    sum = (_e120 + (_e140 * 2f));
    let _e144 = sum;
    let _e145 = gl_FragCoord_1;
    let _e150 = sceneU.v[2];
    let _e156 = sceneU.v[1];
    let _e164 = textureSample(uTexture, soft, ((_e145.xy / _e150.xy) + (_e156.xy * vec2<f32>(-0.5f, 0.5f))));
    sum = (_e144 + (_e164 * 2f));
    let _e168 = sum;
    let _e169 = gl_FragCoord_1;
    let _e174 = sceneU.v[2];
    let _e180 = sceneU.v[1];
    let _e187 = textureSample(uTexture, soft, ((_e169.xy / _e174.xy) + (_e180.xy * vec2<f32>(0.5f, 0.5f))));
    sum = (_e168 + (_e187 * 2f));
    let _e191 = sum;
    return (_e191 / vec4(12f));
}

fn run() {
    var color: vec4<f32>;
    var local: f32;
    var peak: f32;
    var local_1: vec4<f32>;

    let _e10 = tent();
    color = (_e10 * uStrength);
    if false {
        let _e16 = color;
        local = _e16.w;
    } else {
        let _e18 = color;
        let _e20 = color;
        let _e22 = color;
        local = max(_e18.x, max(_e20.y, _e22.z));
    }
    let _e27 = local;
    peak = max(_e27, 0.0001f);
    let _e31 = color;
    let _e33 = peak;
    let _e39 = peak;
    color = (_e31 * ((uCeiling * (1f - exp((-(_e33) / uCeiling)))) / _e39));
    if false {
        let _e45 = color;
        local_1 = _e45;
    } else {
        let _e46 = color;
        let _e47 = _e46.xyz;
        local_1 = vec4<f32>(_e47.x, _e47.y, _e47.z, 0f);
    }
    let _e54 = local_1;
    fragColor = _e54;
    return;
}

fn main_1() {
    var c: vec3<f32>;
    var l: f32;

    run();
    let _e10 = fragColor;
    let _e16 = sceneU.v[0];
    c = clamp((_e10.xyz * (1f + _e16.x)), vec3(0f), vec3(1f));
    let _e26 = c;
    l = dot(_e26, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e33 = c;
    let _e34 = l;
    let _e35 = l;
    let _e43 = l;
    c = (_e33 * ((_e34 - (max((_e35 - 0.42f), 0f) * 0.62f)) / max(_e43, 0.001f)));
    let _e48 = c;
    let _e49 = fragColor;
    fragColor = vec4<f32>(_e48.x, _e48.y, _e48.z, _e49.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e18 = fragColor;
    return FragmentOutput(_e18);
}
