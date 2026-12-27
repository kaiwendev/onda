struct U {
    v: array<vec4<f32>, 3>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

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

    let _e7 = gl_FragCoord_1;
    let _e12 = sceneU.v[1];
    uv = (_e7.xy / _e12.xy);
    let _e16 = uv;
    let _e17 = textureSample(uSource, soft, _e16);
    color = (_e17.xyz * 0.181862f);
    let _e22 = color;
    let _e23 = uv;
    let _e27 = sceneU.v[2];
    let _e32 = textureSample(uSource, soft, (_e23 + (_e27.xy * 1.423135f)));
    let _e34 = uv;
    let _e38 = sceneU.v[2];
    let _e43 = textureSample(uSource, soft, (_e34 - (_e38.xy * 1.423135f)));
    color = (_e22 + ((_e32.xyz + _e43.xyz) * 0.284316f));
    let _e49 = color;
    let _e50 = uv;
    let _e54 = sceneU.v[2];
    let _e59 = textureSample(uSource, soft, (_e50 + (_e54.xy * 3.326702f)));
    let _e61 = uv;
    let _e65 = sceneU.v[2];
    let _e70 = textureSample(uSource, soft, (_e61 - (_e65.xy * 3.326702f)));
    color = (_e49 + ((_e59.xyz + _e70.xyz) * 0.106598f));
    let _e76 = color;
    let _e77 = uv;
    let _e81 = sceneU.v[2];
    let _e86 = textureSample(uSource, soft, (_e77 + (_e81.xy * 5.242989f)));
    let _e88 = uv;
    let _e92 = sceneU.v[2];
    let _e97 = textureSample(uSource, soft, (_e88 - (_e92.xy * 5.242989f)));
    color = (_e76 + ((_e86.xyz + _e97.xyz) * 0.018156f));
    let _e103 = color;
    fragColor = vec4<f32>(_e103.x, _e103.y, _e103.z, 1f);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e12 = fragColor;
    return FragmentOutput(_e12);
}
