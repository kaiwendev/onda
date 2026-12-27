struct U {
    v: array<vec4<f32>, 11>,
}

struct VertexOutput {
    @location(0) vAlpha: f32,
    @builtin(position) gl_Position: vec4<f32>,
}

const uCurvature: f32 = 1f;
const uCurveB: f32 = 0f;
const uFogNear: f32 = 88f;
const uFogFar: f32 = 380f;
const uTravel: f32 = 400f;
const uStretch: f32 = 0f;
const uSpread: f32 = 110f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> aSeed_1: vec4<f32>;
var<private> aEnd_1: f32;
var<private> vAlpha: f32;
var<private> gl_Position: vec4<f32>;

fn square(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e12 = x_1;
    let _e13 = x_1;
    return (_e12 * _e13);
}

fn nsin(v: f32) -> f32 {
    var v_1: f32;

    v_1 = v;
    let _e12 = v_1;
    return ((sin(_e12) * 0.5f) + 0.5f);
}

fn gentle(p: f32) -> vec3<f32> {
    var p_1: f32;

    p_1 = p;
    let _e12 = p_1;
    let _e20 = sceneU.v[9];
    let _e34 = sceneU.v[9];
    let _e41 = p_1;
    let _e53 = sceneU.v[9];
    let _e71 = sceneU.v[9];
    return vec3<f32>(((cos((((_e12 * 3.1415927f) * 5f) + _e20.x)) * 25f) - (cos((0.31415927f + _e34.x)) * 25f)), ((sin(((((_e41 * 3.1415927f) * 2f) + 1.5707964f) + _e53.x)) * 15f) - (sin((1.6964601f + _e71.x)) * 15f)), 0f);
}

fn windX(p_2: f32) -> f32 {
    var p_3: f32;

    p_3 = p_2;
    let _e13 = p_3;
    let _e20 = sceneU.v[9];
    let _e27 = p_3;
    let _e34 = sceneU.v[9];
    let _e40 = square(cos((((3.1415927f * _e27) * 8f) + (_e34.x * 2f))));
    return ((cos((((3.1415927f * _e13) * 4f) + _e20.x)) * 25f) + (_e40 * 5f));
}

fn windY(p_4: f32) -> f32 {
    var p_5: f32;

    p_5 = p_4;
    let _e13 = p_5;
    let _e20 = sceneU.v[9];
    let _e23 = nsin((((3.1415927f * _e13) * 8f) + _e20.x));
    let _e28 = p_5;
    let _e33 = sceneU.v[9];
    let _e38 = nsin(((3.1415927f * _e28) + (_e33.x / 8f)));
    return ((-(_e23) * 10f) - (pow(_e38, 5f) * 10f));
}

fn winding(p_6: f32) -> vec3<f32> {
    var p_7: f32;

    p_7 = p_6;
    let _e12 = p_7;
    let _e13 = windX(_e12);
    let _e15 = windX(0.0125f);
    let _e17 = p_7;
    let _e18 = windY(_e17);
    let _e20 = windY(0.0125f);
    return vec3<f32>((_e13 - _e15), (_e18 - _e20), 0f);
}

fn hills(p_8: f32) -> vec3<f32> {
    var p_9: f32;

    p_9 = p_8;
    let _e12 = p_9;
    let _e20 = sceneU.v[9];
    let _e34 = sceneU.v[9];
    let _e41 = p_9;
    let _e49 = sceneU.v[9];
    let _e52 = nsin((((_e41 * 3.1415927f) * 6f) + _e49.x));
    let _e63 = sceneU.v[9];
    let _e66 = nsin((0.37699115f + _e63.x));
    let _e70 = p_9;
    let _e78 = sceneU.v[9];
    let _e81 = nsin((((_e70 * 3.1415927f) * 10f) + _e78.x));
    let _e92 = sceneU.v[9];
    let _e95 = nsin((0.62831855f + _e92.x));
    return vec3<f32>(((cos((((_e12 * 3.1415927f) * 3f) + _e20.x)) * 30f) - (cos((0.18849558f + _e34.x)) * 30f)), ((_e52 * 30f) - (_e66 * 30f)), ((_e81 * 20f) - (_e95 * 20f)));
}

fn racing(p_10: f32) -> vec3<f32> {
    var p_11: f32;

    p_11 = p_10;
    let _e12 = p_11;
    let _e20 = sceneU.v[9];
    let _e34 = sceneU.v[9];
    let _e41 = p_11;
    let _e49 = sceneU.v[9];
    let _e63 = sceneU.v[9];
    return vec3<f32>(((sin((((_e12 * 3.1415927f) * 2f) + _e20.x)) * 35f) - (sin((0.07853982f + _e34.x)) * 35f)), ((sin((((_e41 * 3.1415927f) * 3f) + _e49.x)) * 10f) - (sin((0.11780973f + _e63.x)) * 10f)), 0f);
}

fn deepX(p_12: f32) -> f32 {
    var p_13: f32;

    p_13 = p_12;
    let _e12 = p_13;
    let _e20 = sceneU.v[9];
    return (sin((((_e12 * 3.1415927f) * 4f) + _e20.x)) * 10f);
}

fn deepY(p_14: f32) -> f32 {
    var p_15: f32;

    p_15 = p_14;
    let _e12 = p_15;
    let _e16 = square(abs((_e12 * 10f)));
    let _e17 = p_15;
    let _e25 = sceneU.v[9];
    return (_e16 + (sin((((_e17 * 3.1415927f) * 8f) + _e25.x)) * 20f));
}

fn deep(p_16: f32) -> vec3<f32> {
    var p_17: f32;

    p_17 = p_16;
    let _e12 = p_17;
    let _e13 = deepX(_e12);
    let _e15 = deepX(0.02f);
    let _e17 = p_17;
    let _e18 = deepY(_e17);
    let _e20 = deepY(0.02f);
    return vec3<f32>((_e13 - _e15), (_e18 - _e20), 0f);
}

fn bend(p_18: f32) -> vec3<f32> {
    var p_19: f32;
    var d: vec3<f32>;

    p_19 = p_18;
    let _e12 = p_19;
    let _e13 = gentle(_e12);
    let _e17 = sceneU.v[10];
    let _e20 = p_19;
    let _e21 = winding(_e20);
    let _e25 = sceneU.v[10];
    let _e29 = p_19;
    let _e30 = hills(_e29);
    let _e34 = sceneU.v[10];
    let _e38 = p_19;
    let _e39 = racing(_e38);
    let _e43 = sceneU.v[10];
    let _e47 = p_19;
    let _e48 = deep(_e47);
    d = (((((_e13 * _e17.x) + (_e21 * _e25.y)) + (_e30 * _e34.z)) + (_e39 * _e43.w)) + (_e48 * uCurveB));
    let _e52 = d;
    return (_e52 * uCurvature);
}

fn run() {
    var x_2: f32;
    var y: f32;
    var speed: f32;
    var z: f32;
    var len: f32;
    var p_20: vec3<f32>;
    var mv: vec4<f32>;

    let _e13 = aSeed_1;
    x_2 = ((_e13.x - 0.5f) * uSpread);
    let _e21 = aSeed_1;
    let _e23 = aSeed_1;
    y = mix(1f, 42f, (_e21.y * _e23.y));
    let _e30 = aSeed_1;
    speed = mix(140f, 260f, _e30.w);
    let _e39 = sceneU.v[9];
    let _e41 = speed;
    let _e43 = aSeed_1;
    let _e46 = ((_e39.x * _e41) + (_e43.z * uTravel));
    z = (-400f + (_e46 - (floor((_e46 / uTravel)) * uTravel)));
    let _e60 = aSeed_1;
    len = (0.6f * mix(0.6f, 1.4f, _e60.w));
    let _e65 = x_2;
    let _e66 = y;
    let _e67 = z;
    let _e68 = aEnd_1;
    let _e69 = len;
    p_20 = vec3<f32>(_e65, _e66, (_e67 + (_e68 * _e69)));
    let _e74 = p_20;
    let _e75 = p_20;
    let _e79 = bend(abs((_e75.z / uTravel)));
    p_20 = (_e74 + _e79);
    let _e84 = sceneU.v[5];
    let _e88 = sceneU.v[6];
    let _e92 = sceneU.v[7];
    let _e96 = sceneU.v[8];
    let _e118 = p_20;
    mv = (mat4x4<f32>(vec4<f32>(_e84.x, _e84.y, _e84.z, _e84.w), vec4<f32>(_e88.x, _e88.y, _e88.z, _e88.w), vec4<f32>(_e92.x, _e92.y, _e92.z, _e92.w), vec4<f32>(_e96.x, _e96.y, _e96.z, _e96.w)) * vec4<f32>(_e118.x, _e118.y, _e118.z, 1f));
    let _e130 = sceneU.v[1];
    let _e134 = sceneU.v[2];
    let _e138 = sceneU.v[3];
    let _e142 = sceneU.v[4];
    let _e164 = mv;
    gl_Position = (mat4x4<f32>(vec4<f32>(_e130.x, _e130.y, _e130.z, _e130.w), vec4<f32>(_e134.x, _e134.y, _e134.z, _e134.w), vec4<f32>(_e138.x, _e138.y, _e138.z, _e138.w), vec4<f32>(_e142.x, _e142.y, _e142.z, _e142.w)) * _e164);
    let _e166 = aEnd_1;
    let _e168 = mv;
    vAlpha = (_e166 * (1f - smoothstep(uFogNear, uFogFar, -(_e168.z))));
    return;
}

fn main_1() {
    run();
    let _e14 = gl_Position;
    let _e16 = gl_Position;
    let _e19 = gl_Position;
    let _e21 = gl_Position;
    let _e26 = gl_Position;
    gl_Position = vec4<f32>(_e14.x, -(_e16.y), ((_e19.z + _e21.w) * 0.5f), _e26.w);
    return;
}

@vertex 
fn main(@location(3) aSeed: vec4<f32>, @location(4) aEnd: f32) -> VertexOutput {
    aSeed_1 = aSeed;
    aEnd_1 = aEnd;
    main_1();
    let _e28 = vAlpha;
    let _e30 = gl_Position;
    return VertexOutput(_e28, _e30);
}
