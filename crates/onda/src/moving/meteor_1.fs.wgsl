struct U {
    v: array<vec4<f32>, 3>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uLimit: f32 = 4f;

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
    var color: vec3<f32>;

    let _e8 = gl_FragCoord_1;
    let _e13 = sceneU.v[1];
    uv = (_e8.xy / _e13.xy);
    let _e17 = uv;
    let _e21 = sceneU.v[2];
    let _e24 = textureSample(uSource, soft, (_e17 - _e21.xy));
    color = _e24.xyz;
    let _e27 = color;
    let _e28 = uv;
    let _e32 = sceneU.v[2];
    let _e35 = textureSample(uSource, soft, (_e28 + _e32.xy));
    color = (_e27 + _e35.xyz);
    let _e38 = color;
    let _e39 = uv;
    let _e43 = sceneU.v[2];
    let _e49 = sceneU.v[2];
    let _e55 = textureSample(uSource, soft, (_e39 + vec2<f32>(_e43.x, -(_e49.y))));
    color = (_e38 + _e55.xyz);
    let _e58 = color;
    let _e59 = uv;
    let _e63 = sceneU.v[2];
    let _e70 = sceneU.v[2];
    let _e75 = textureSample(uSource, soft, (_e59 + vec2<f32>(-(_e63.x), _e70.y)));
    color = (_e58 + _e75.xyz);
    let _e78 = color;
    let _e83 = min((_e78 * 0.25f), vec3(4f));
    fragColor = vec4<f32>(_e83.x, _e83.y, _e83.z, 1f);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e14 = fragColor;
    return FragmentOutput(_e14);
}
