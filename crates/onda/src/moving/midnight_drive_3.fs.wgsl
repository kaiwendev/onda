struct U {
    v: array<vec4<f32>, 23>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uMirror: f32 = 1f;
const uIntensity: f32 = 0.09595f;
const uSharp: f32 = 1.2f;
const uCore: f32 = 0f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> vNormal_1: vec3<f32>;
var<private> vView_1: vec3<f32>;
var<private> vColor_1: vec3<f32>;
var<private> vFog_1: f32;
var<private> vAbove_1: f32;
var<private> vHeight_1: f32;
var<private> vThin_1: f32;

fn run() {
    var facing: f32;
    var ends: f32;
    var alpha: f32;

    let _e15 = vNormal_1;
    let _e17 = vView_1;
    facing = abs(dot(normalize(_e15), normalize(_e17)));
    let _e24 = vHeight_1;
    let _e28 = vHeight_1;
    ends = (smoothstep(0f, 0.08f, _e24) * smoothstep(1f, 0.9f, _e28));
    let _e32 = facing;
    let _e34 = ends;
    let _e37 = vThin_1;
    let _e40 = vFog_1;
    alpha = ((((pow(_e32, uSharp) * _e34) * uIntensity) * _e37) * (1f - _e40));
    let _e44 = alpha;
    let _e46 = vAbove_1;
    alpha = (_e44 * mix(1f, exp((-(_e46) * 0.6f)), uMirror));
    let _e53 = alpha;
    if (_e53 < 0.003f) {
        discard;
    }
    let _e56 = vColor_1;
    let _e59 = facing;
    let _e64 = mix(_e56, vec3(1f), vec3((pow(_e59, 12f) * uCore)));
    let _e65 = alpha;
    fragColor = vec4<f32>(_e64.x, _e64.y, _e64.z, min(_e65, 1f));
    return;
}

fn main_1() {
    var c: vec3<f32>;
    var l: f32;

    run();
    let _e15 = fragColor;
    let _e21 = sceneU.v[0];
    c = clamp((_e15.xyz * (1f + _e21.x)), vec3(0f), vec3(1f));
    let _e31 = c;
    l = dot(_e31, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e38 = c;
    let _e39 = l;
    let _e40 = l;
    let _e48 = l;
    c = (_e38 * ((_e39 - (max((_e40 - 0.42f), 0f) * 0.62f)) / max(_e48, 0.001f)));
    let _e53 = c;
    let _e54 = fragColor;
    fragColor = vec4<f32>(_e53.x, _e53.y, _e53.z, _e54.w);
    return;
}

@fragment 
fn main(@location(0) vNormal: vec3<f32>, @location(1) vView: vec3<f32>, @location(2) vColor: vec3<f32>, @location(3) vFog: f32, @location(4) vAbove: f32, @location(5) vHeight: f32, @location(6) vThin: f32) -> FragmentOutput {
    vNormal_1 = vNormal;
    vView_1 = vView;
    vColor_1 = vColor;
    vFog_1 = vFog;
    vAbove_1 = vAbove;
    vHeight_1 = vHeight;
    vThin_1 = vThin;
    main_1();
    let _e42 = fragColor;
    return FragmentOutput(_e42);
}
