struct U {
    v: array<vec4<f32>, 11>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uColor: vec3<f32> = vec3<f32>(1f, 1f, 1f);
const uIntensity: f32 = 0.45f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> vAlpha_1: f32;

fn run() {
    let _e7 = vAlpha_1;
    fragColor = vec4<f32>(1f, 1f, 1f, (_e7 * uIntensity));
    return;
}

fn main_1() {
    var c: vec3<f32>;
    var l: f32;

    run();
    let _e7 = fragColor;
    let _e13 = sceneU.v[0];
    c = clamp((_e7.xyz * (1f + _e13.x)), vec3(0f), vec3(1f));
    let _e23 = c;
    l = dot(_e23, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e30 = c;
    let _e31 = l;
    let _e32 = l;
    let _e40 = l;
    c = (_e30 * ((_e31 - (max((_e32 - 0.42f), 0f) * 0.62f)) / max(_e40, 0.001f)));
    let _e45 = c;
    let _e46 = fragColor;
    fragColor = vec4<f32>(_e45.x, _e45.y, _e45.z, _e46.w);
    return;
}

@fragment 
fn main(@location(0) vAlpha: f32) -> FragmentOutput {
    vAlpha_1 = vAlpha;
    main_1();
    let _e14 = fragColor;
    return FragmentOutput(_e14);
}
