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
@group(0) @binding(3) 
var uBase: texture_2d<f32>;
@group(0) @binding(1) 
var soft: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn main_1() {
    var uv: vec2<f32>;
    var h: vec2<f32>;
    var sum: vec4<f32>;

    let _e11 = gl_FragCoord_1;
    let _e16 = sceneU.v[2];
    uv = (_e11.xy / _e16.xy);
    let _e23 = sceneU.v[1];
    h = (_e23.xy * 0.5f);
    let _e28 = uv;
    let _e29 = h;
    let _e37 = textureSample(uSource, soft, (_e28 + vec2<f32>((-(_e29.x) * 2f), 0f)));
    sum = _e37;
    let _e39 = sum;
    let _e40 = uv;
    let _e41 = h;
    let _e48 = textureSample(uSource, soft, (_e40 + vec2<f32>((_e41.x * 2f), 0f)));
    sum = (_e39 + _e48);
    let _e50 = sum;
    let _e51 = uv;
    let _e53 = h;
    let _e60 = textureSample(uSource, soft, (_e51 + vec2<f32>(0f, (-(_e53.y) * 2f))));
    sum = (_e50 + _e60);
    let _e62 = sum;
    let _e63 = uv;
    let _e65 = h;
    let _e71 = textureSample(uSource, soft, (_e63 + vec2<f32>(0f, (_e65.y * 2f))));
    sum = (_e62 + _e71);
    let _e73 = sum;
    let _e74 = uv;
    let _e75 = h;
    let _e78 = h;
    let _e82 = textureSample(uSource, soft, (_e74 + vec2<f32>(-(_e75.x), _e78.y)));
    sum = (_e73 + (_e82 * 2f));
    let _e86 = sum;
    let _e87 = uv;
    let _e88 = h;
    let _e90 = textureSample(uSource, soft, (_e87 + _e88));
    sum = (_e86 + (_e90 * 2f));
    let _e94 = sum;
    let _e95 = uv;
    let _e96 = h;
    let _e98 = h;
    let _e103 = textureSample(uSource, soft, (_e95 + vec2<f32>(_e96.x, -(_e98.y))));
    sum = (_e94 + (_e103 * 2f));
    let _e107 = sum;
    let _e108 = uv;
    let _e109 = h;
    let _e111 = textureSample(uSource, soft, (_e108 - _e109));
    sum = (_e107 + (_e111 * 2f));
    let _e115 = sum;
    let _e119 = uv;
    let _e120 = textureSample(uBase, soft, _e119);
    fragColor = ((_e115 / vec4(12f)) + _e120);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e20 = fragColor;
    return FragmentOutput(_e20);
}
