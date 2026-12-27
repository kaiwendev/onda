struct U {
    v: array<vec4<f32>, 23>,
}

struct VertexOutput {
    @location(0) vNormal: vec3<f32>,
    @location(1) vView: vec3<f32>,
    @location(2) vColor: vec3<f32>,
    @location(3) vFog: f32,
    @location(4) vAbove: f32,
    @location(5) vHeight: f32,
    @location(6) vThin: f32,
    @builtin(position) gl_Position: vec4<f32>,
}

const uCurvature: f32 = 1f;
const uCurveB: f32 = 0f;
const uFogNear: f32 = 88f;
const uFogFar: f32 = 380f;
const uTravel: f32 = 400f;
const uCount: f32 = 20f;
const uEdge: f32 = 11.8f;
const uHeight: f32 = 1f;
const uRadiusScale: f32 = 2.4f;
const uMirror: f32 = 1f;
const uColorCount: f32 = 1f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> normal_1: vec3<f32>;
var<private> position_1: vec3<f32>;
var<private> aSeed_1: vec4<f32>;
var<private> aIndex_1: f32;
var<private> aSide_1: f32;
var<private> vNormal: vec3<f32>;
var<private> vView: vec3<f32>;
var<private> vColor: vec3<f32>;
var<private> vFog: f32;
var<private> vAbove: f32;
var<private> vHeight: f32;
var<private> vThin: f32;
var<private> gl_Position: vec4<f32>;

fn square(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e16 = x_1;
    let _e17 = x_1;
    return (_e16 * _e17);
}

fn nsin(v: f32) -> f32 {
    var v_1: f32;

    v_1 = v;
    let _e18 = v_1;
    return ((sin(_e18) * 0.5f) + 0.5f);
}

fn gentle(p: f32) -> vec3<f32> {
    var p_1: f32;

    p_1 = p;
    let _e18 = p_1;
    let _e26 = sceneU.v[12];
    let _e40 = sceneU.v[12];
    let _e47 = p_1;
    let _e59 = sceneU.v[12];
    let _e77 = sceneU.v[12];
    return vec3<f32>(((cos((((_e18 * 3.1415927f) * 5f) + _e26.x)) * 25f) - (cos((0.31415927f + _e40.x)) * 25f)), ((sin(((((_e47 * 3.1415927f) * 2f) + 1.5707964f) + _e59.x)) * 15f) - (sin((1.6964601f + _e77.x)) * 15f)), 0f);
}

fn windX(p_2: f32) -> f32 {
    var p_3: f32;

    p_3 = p_2;
    let _e19 = p_3;
    let _e26 = sceneU.v[12];
    let _e33 = p_3;
    let _e40 = sceneU.v[12];
    let _e46 = square(cos((((3.1415927f * _e33) * 8f) + (_e40.x * 2f))));
    return ((cos((((3.1415927f * _e19) * 4f) + _e26.x)) * 25f) + (_e46 * 5f));
}

fn windY(p_4: f32) -> f32 {
    var p_5: f32;

    p_5 = p_4;
    let _e19 = p_5;
    let _e26 = sceneU.v[12];
    let _e29 = nsin((((3.1415927f * _e19) * 8f) + _e26.x));
    let _e34 = p_5;
    let _e39 = sceneU.v[12];
    let _e44 = nsin(((3.1415927f * _e34) + (_e39.x / 8f)));
    return ((-(_e29) * 10f) - (pow(_e44, 5f) * 10f));
}

fn winding(p_6: f32) -> vec3<f32> {
    var p_7: f32;

    p_7 = p_6;
    let _e18 = p_7;
    let _e19 = windX(_e18);
    let _e21 = windX(0.0125f);
    let _e23 = p_7;
    let _e24 = windY(_e23);
    let _e26 = windY(0.0125f);
    return vec3<f32>((_e19 - _e21), (_e24 - _e26), 0f);
}

fn hills(p_8: f32) -> vec3<f32> {
    var p_9: f32;

    p_9 = p_8;
    let _e18 = p_9;
    let _e26 = sceneU.v[12];
    let _e40 = sceneU.v[12];
    let _e47 = p_9;
    let _e55 = sceneU.v[12];
    let _e58 = nsin((((_e47 * 3.1415927f) * 6f) + _e55.x));
    let _e69 = sceneU.v[12];
    let _e72 = nsin((0.37699115f + _e69.x));
    let _e76 = p_9;
    let _e84 = sceneU.v[12];
    let _e87 = nsin((((_e76 * 3.1415927f) * 10f) + _e84.x));
    let _e98 = sceneU.v[12];
    let _e101 = nsin((0.62831855f + _e98.x));
    return vec3<f32>(((cos((((_e18 * 3.1415927f) * 3f) + _e26.x)) * 30f) - (cos((0.18849558f + _e40.x)) * 30f)), ((_e58 * 30f) - (_e72 * 30f)), ((_e87 * 20f) - (_e101 * 20f)));
}

fn racing(p_10: f32) -> vec3<f32> {
    var p_11: f32;

    p_11 = p_10;
    let _e18 = p_11;
    let _e26 = sceneU.v[12];
    let _e40 = sceneU.v[12];
    let _e47 = p_11;
    let _e55 = sceneU.v[12];
    let _e69 = sceneU.v[12];
    return vec3<f32>(((sin((((_e18 * 3.1415927f) * 2f) + _e26.x)) * 35f) - (sin((0.07853982f + _e40.x)) * 35f)), ((sin((((_e47 * 3.1415927f) * 3f) + _e55.x)) * 10f) - (sin((0.11780973f + _e69.x)) * 10f)), 0f);
}

fn deepX(p_12: f32) -> f32 {
    var p_13: f32;

    p_13 = p_12;
    let _e18 = p_13;
    let _e26 = sceneU.v[12];
    return (sin((((_e18 * 3.1415927f) * 4f) + _e26.x)) * 10f);
}

fn deepY(p_14: f32) -> f32 {
    var p_15: f32;

    p_15 = p_14;
    let _e18 = p_15;
    let _e22 = square(abs((_e18 * 10f)));
    let _e23 = p_15;
    let _e31 = sceneU.v[12];
    return (_e22 + (sin((((_e23 * 3.1415927f) * 8f) + _e31.x)) * 20f));
}

fn deep(p_16: f32) -> vec3<f32> {
    var p_17: f32;

    p_17 = p_16;
    let _e18 = p_17;
    let _e19 = deepX(_e18);
    let _e21 = deepX(0.02f);
    let _e23 = p_17;
    let _e24 = deepY(_e23);
    let _e26 = deepY(0.02f);
    return vec3<f32>((_e19 - _e21), (_e24 - _e26), 0f);
}

fn bend(p_18: f32) -> vec3<f32> {
    var p_19: f32;
    var d: vec3<f32>;

    p_19 = p_18;
    let _e18 = p_19;
    let _e19 = gentle(_e18);
    let _e23 = sceneU.v[13];
    let _e26 = p_19;
    let _e27 = winding(_e26);
    let _e31 = sceneU.v[13];
    let _e35 = p_19;
    let _e36 = hills(_e35);
    let _e40 = sceneU.v[13];
    let _e44 = p_19;
    let _e45 = racing(_e44);
    let _e49 = sceneU.v[13];
    let _e53 = p_19;
    let _e54 = deep(_e53);
    d = (((((_e19 * _e23.x) + (_e27 * _e31.y)) + (_e36 * _e40.z)) + (_e45 * _e49.w)) + (_e54 * uCurveB));
    let _e58 = d;
    return (_e58 * uCurvature);
}

fn run() {
    var width: f32;
    var height: f32;
    var spacing: f32 = 20f;
    var center: vec3<f32>;
    var depth: f32;
    var wanted: f32;
    var shown: f32;
    var p_20: vec3<f32>;
    var mv: vec4<f32>;

    let _e26 = position_1;
    vHeight = (_e26.y + 0.5f);
    let _e32 = aSeed_1;
    width = mix(0.08f, 0.22f, _e32.y);
    let _e38 = aSeed_1;
    height = (mix(1.3f, 1.9f, _e38.z) * uHeight);
    let _e49 = aSide_1;
    let _e51 = vHeight;
    let _e52 = height;
    let _e59 = sceneU.v[12];
    let _e63 = aIndex_1;
    let _e64 = aSeed_1;
    let _e69 = spacing;
    let _e71 = ((_e59.x * 120f) + ((_e63 + (_e64.x * 0.6f)) * _e69));
    center = vec3<f32>((_e49 * uEdge), (_e51 * _e52), (-400f + (_e71 - (floor((_e71 / uTravel)) * uTravel))));
    let _e79 = center;
    vAbove = _e79.y;
    let _e82 = center;
    let _e84 = center;
    center.y = mix(_e82.y, (-(_e84.y) * 1.6f), uMirror);
    let _e90 = center;
    let _e91 = center;
    let _e95 = bend(abs((_e91.z / uTravel)));
    center = (_e90 + _e95);
    let _e101 = sceneU.v[8];
    let _e105 = sceneU.v[9];
    let _e109 = sceneU.v[10];
    let _e113 = sceneU.v[11];
    let _e135 = center;
    depth = max(0.1f, -((mat4x4<f32>(vec4<f32>(_e101.x, _e101.y, _e101.z, _e101.w), vec4<f32>(_e105.x, _e105.y, _e105.z, _e105.w), vec4<f32>(_e109.x, _e109.y, _e109.z, _e109.w), vec4<f32>(_e113.x, _e113.y, _e113.z, _e113.w)) * vec4<f32>(_e135.x, _e135.y, _e135.z, 1f)).z));
    let _e146 = width;
    wanted = (_e146 * uRadiusScale);
    let _e149 = wanted;
    let _e150 = depth;
    let _e154 = sceneU.v[14];
    shown = max(_e149, ((_e150 * _e154.x) * 0.75f));
    let _e161 = wanted;
    let _e162 = shown;
    vThin = (_e161 / _e162);
    let _e164 = center;
    let _e165 = position_1;
    let _e167 = shown;
    let _e170 = position_1;
    let _e172 = shown;
    p_20 = (_e164 + vec3<f32>((_e165.x * _e167), 0f, (_e170.z * _e172)));
    let _e180 = sceneU.v[8];
    let _e184 = sceneU.v[9];
    let _e188 = sceneU.v[10];
    let _e192 = sceneU.v[11];
    let _e214 = p_20;
    mv = (mat4x4<f32>(vec4<f32>(_e180.x, _e180.y, _e180.z, _e180.w), vec4<f32>(_e184.x, _e184.y, _e184.z, _e184.w), vec4<f32>(_e188.x, _e188.y, _e188.z, _e188.w), vec4<f32>(_e192.x, _e192.y, _e192.z, _e192.w)) * vec4<f32>(_e214.x, _e214.y, _e214.z, 1f));
    let _e226 = sceneU.v[4];
    let _e230 = sceneU.v[5];
    let _e234 = sceneU.v[6];
    let _e238 = sceneU.v[7];
    let _e260 = mv;
    gl_Position = (mat4x4<f32>(vec4<f32>(_e226.x, _e226.y, _e226.z, _e226.w), vec4<f32>(_e230.x, _e230.y, _e230.z, _e230.w), vec4<f32>(_e234.x, _e234.y, _e234.z, _e234.w), vec4<f32>(_e238.x, _e238.y, _e238.z, _e238.w)) * _e260);
    let _e265 = sceneU.v[1];
    let _e266 = _e265.xyz;
    let _e270 = sceneU.v[2];
    let _e271 = _e270.xyz;
    let _e275 = sceneU.v[3];
    let _e276 = _e275.xyz;
    let _e290 = normal_1;
    vNormal = normalize((mat3x3<f32>(vec3<f32>(_e266.x, _e266.y, _e266.z), vec3<f32>(_e271.x, _e271.y, _e271.z), vec3<f32>(_e276.x, _e276.y, _e276.z)) * _e290));
    let _e293 = mv;
    vView = -(_e293.xyz);
    let _e297 = aSeed_1;
    let _e310 = sceneU.v[(15i + i32(i32(min(floor((_e297.w * uColorCount)), 0f))))];
    vColor = _e310.xyz;
    let _e312 = mv;
    vFog = smoothstep(uFogNear, uFogFar, -(_e312.z));
    return;
}

fn main_1() {
    run();
    let _e27 = gl_Position;
    let _e29 = gl_Position;
    let _e32 = gl_Position;
    let _e34 = gl_Position;
    let _e39 = gl_Position;
    gl_Position = vec4<f32>(_e27.x, -(_e29.y), ((_e32.z + _e34.w) * 0.5f), _e39.w);
    return;
}

@vertex 
fn main(@location(1) normal: vec3<f32>, @location(0) position: vec3<f32>, @location(3) aSeed: vec4<f32>, @location(4) aIndex: f32, @location(5) aSide: f32) -> VertexOutput {
    normal_1 = normal;
    position_1 = position;
    aSeed_1 = aSeed;
    aIndex_1 = aIndex;
    aSide_1 = aSide;
    main_1();
    let _e60 = vNormal;
    let _e62 = vView;
    let _e64 = vColor;
    let _e66 = vFog;
    let _e68 = vAbove;
    let _e70 = vHeight;
    let _e72 = vThin;
    let _e74 = gl_Position;
    return VertexOutput(_e60, _e62, _e64, _e66, _e68, _e70, _e72, _e74);
}
