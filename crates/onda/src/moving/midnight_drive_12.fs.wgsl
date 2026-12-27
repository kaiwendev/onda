struct U {
    v: array<vec4<f32>, 3>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

@group(0) @binding(0) 
var<uniform> sceneU: U;
@group(0) @binding(2) 
var uTexture: texture_2d<f32>;
@group(0) @binding(1) 
var soft: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn tap(offset: vec2<f32>) -> vec4<f32> {
    var offset_1: vec2<f32>;

    offset_1 = offset;
    let _e9 = gl_FragCoord_1;
    let _e14 = sceneU.v[2];
    let _e20 = sceneU.v[1];
    let _e22 = offset_1;
    let _e25 = textureSample(uTexture, soft, ((_e9.xy / _e14.xy) + (_e20.xy * _e22)));
    return min(_e25, vec4(1f));
}

fn main_1() {
    var sum: vec4<f32>;

    let _e9 = tap(vec2(0f));
    let _e17 = tap(vec2<f32>(-1f, -1f));
    let _e23 = tap(vec2<f32>(1f, -1f));
    let _e29 = tap(vec2<f32>(-1f, 1f));
    let _e34 = tap(vec2<f32>(1f, 1f));
    sum = (((((_e9 * 4f) + _e17) + _e23) + _e29) + _e34);
    let _e37 = sum;
    fragColor = (_e37 * 0.125f);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e12 = fragColor;
    return FragmentOutput(_e12);
}
