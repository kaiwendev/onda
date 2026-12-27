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

fn tent() -> vec4<f32> {
    var sum: vec4<f32>;

    let _e7 = gl_FragCoord_1;
    let _e12 = sceneU.v[2];
    let _e18 = sceneU.v[1];
    let _e26 = textureSample(uTexture, soft, ((_e7.xy / _e12.xy) + (_e18.xy * vec2<f32>(-1f, 0f))));
    sum = _e26;
    let _e28 = sum;
    let _e29 = gl_FragCoord_1;
    let _e34 = sceneU.v[2];
    let _e40 = sceneU.v[1];
    let _e47 = textureSample(uTexture, soft, ((_e29.xy / _e34.xy) + (_e40.xy * vec2<f32>(1f, 0f))));
    sum = (_e28 + _e47);
    let _e49 = sum;
    let _e50 = gl_FragCoord_1;
    let _e55 = sceneU.v[2];
    let _e61 = sceneU.v[1];
    let _e69 = textureSample(uTexture, soft, ((_e50.xy / _e55.xy) + (_e61.xy * vec2<f32>(0f, -1f))));
    sum = (_e49 + _e69);
    let _e71 = sum;
    let _e72 = gl_FragCoord_1;
    let _e77 = sceneU.v[2];
    let _e83 = sceneU.v[1];
    let _e90 = textureSample(uTexture, soft, ((_e72.xy / _e77.xy) + (_e83.xy * vec2<f32>(0f, 1f))));
    sum = (_e71 + _e90);
    let _e92 = sum;
    let _e93 = gl_FragCoord_1;
    let _e98 = sceneU.v[2];
    let _e104 = sceneU.v[1];
    let _e113 = textureSample(uTexture, soft, ((_e93.xy / _e98.xy) + (_e104.xy * vec2<f32>(-0.5f, -0.5f))));
    sum = (_e92 + (_e113 * 2f));
    let _e117 = sum;
    let _e118 = gl_FragCoord_1;
    let _e123 = sceneU.v[2];
    let _e129 = sceneU.v[1];
    let _e137 = textureSample(uTexture, soft, ((_e118.xy / _e123.xy) + (_e129.xy * vec2<f32>(0.5f, -0.5f))));
    sum = (_e117 + (_e137 * 2f));
    let _e141 = sum;
    let _e142 = gl_FragCoord_1;
    let _e147 = sceneU.v[2];
    let _e153 = sceneU.v[1];
    let _e161 = textureSample(uTexture, soft, ((_e142.xy / _e147.xy) + (_e153.xy * vec2<f32>(-0.5f, 0.5f))));
    sum = (_e141 + (_e161 * 2f));
    let _e165 = sum;
    let _e166 = gl_FragCoord_1;
    let _e171 = sceneU.v[2];
    let _e177 = sceneU.v[1];
    let _e184 = textureSample(uTexture, soft, ((_e166.xy / _e171.xy) + (_e177.xy * vec2<f32>(0.5f, 0.5f))));
    sum = (_e165 + (_e184 * 2f));
    let _e188 = sum;
    return (_e188 / vec4(12f));
}

fn main_1() {
    let _e7 = tent();
    fragColor = _e7;
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e12 = fragColor;
    return FragmentOutput(_e12);
}
