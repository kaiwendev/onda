struct U {
    v: array<vec4<f32>, 23>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uMirror: f32 = 1f;
const uFade: vec2<f32> = vec2<f32>(0f, 0.6f);
const uIntensity: f32 = 0.10605f;
const uSharp: f32 = 1.2f;
const uCore: f32 = 0f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> vUv_1: vec2<f32>;
var<private> vNormal_1: vec3<f32>;
var<private> vView_1: vec3<f32>;
var<private> vColor_1: vec3<f32>;
var<private> vFog_1: f32;
var<private> vAbove_1: f32;
var<private> vThin_1: f32;

fn run() {
    var facing: f32;
    var alpha: f32;

    let _e16 = vNormal_1;
    let _e18 = vView_1;
    facing = abs(dot(normalize(_e16), normalize(_e18)));
    let _e23 = facing;
    let _e31 = vUv_1;
    let _e36 = vThin_1;
    let _e39 = vFog_1;
    alpha = ((((pow(_e23, uSharp) * smoothstep(0f, 0.6f, _e31.x)) * uIntensity) * _e36) * (1f - _e39));
    let _e43 = alpha;
    let _e45 = vAbove_1;
    alpha = (_e43 * mix(1f, exp((-(_e45) * 0.9f)), uMirror));
    let _e52 = alpha;
    if (_e52 < 0.003f) {
        discard;
    }
    let _e55 = vColor_1;
    let _e58 = facing;
    let _e63 = mix(_e55, vec3(1f), vec3((pow(_e58, 12f) * uCore)));
    let _e64 = alpha;
    fragColor = vec4<f32>(_e63.x, _e63.y, _e63.z, min(_e64, 1f));
    return;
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
fn main(@location(0) vUv: vec2<f32>, @location(1) vNormal: vec3<f32>, @location(2) vView: vec3<f32>, @location(3) vColor: vec3<f32>, @location(4) vFog: f32, @location(5) vAbove: f32, @location(6) vThin: f32) -> FragmentOutput {
    vUv_1 = vUv;
    vNormal_1 = vNormal;
    vView_1 = vView;
    vColor_1 = vColor;
    vFog_1 = vFog;
    vAbove_1 = vAbove;
    vThin_1 = vThin;
    main_1();
    let _e44 = fragColor;
    return FragmentOutput(_e44);
}
