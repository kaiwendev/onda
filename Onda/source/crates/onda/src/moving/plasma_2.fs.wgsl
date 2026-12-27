struct U {
    v: array<vec4<f32>, 3>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const PI: f32 = 3.1415927f;
const TAU: f32 = 6.2831855f;
const HALF_PI: f32 = 1.5707963f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
@group(0) @binding(2) 
var uSource: texture_2d<f32>;
@group(0) @binding(1) 
var soft: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn main_1() {
    var uv: vec2<f32>;
    var sum: vec4<f32>;

    let _e10 = gl_FragCoord_1;
    let _e15 = sceneU.v[2];
    uv = (_e10.xy / _e15.xy);
    let _e19 = uv;
    let _e20 = textureSample(uSource, soft, _e19);
    sum = (_e20 * 4f);
    let _e24 = sum;
    let _e25 = uv;
    let _e29 = sceneU.v[1];
    let _e32 = textureSample(uSource, soft, (_e25 - _e29.xy));
    sum = (_e24 + _e32);
    let _e34 = sum;
    let _e35 = uv;
    let _e39 = sceneU.v[1];
    let _e42 = textureSample(uSource, soft, (_e35 + _e39.xy));
    sum = (_e34 + _e42);
    let _e44 = sum;
    let _e45 = uv;
    let _e49 = sceneU.v[1];
    let _e55 = sceneU.v[1];
    let _e61 = textureSample(uSource, soft, (_e45 + vec2<f32>(_e49.x, -(_e55.y))));
    sum = (_e44 + _e61);
    let _e63 = sum;
    let _e64 = uv;
    let _e68 = sceneU.v[1];
    let _e74 = sceneU.v[1];
    let _e80 = textureSample(uSource, soft, (_e64 - vec2<f32>(_e68.x, -(_e74.y))));
    sum = (_e63 + _e80);
    let _e82 = sum;
    fragColor = (_e82 / vec4(8f));
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e18 = fragColor;
    return FragmentOutput(_e18);
}
