struct U {
    v: array<vec4<f32>, 23>,
}

struct VertexOutput {
    @location(0) vUv: vec2<f32>,
    @location(1) vNormal: vec3<f32>,
    @location(2) vView: vec3<f32>,
    @location(3) vColor: vec3<f32>,
    @location(4) vFog: f32,
    @location(5) vAbove: f32,
    @location(6) vThin: f32,
    @builtin(position) gl_Position: vec4<f32>,
}

const uCurvature: f32 = 1f;
const uCurveB: f32 = 0f;
const uFogNear: f32 = 88f;
const uFogFar: f32 = 380f;
const uTravel: f32 = 400f;
const uRoadX: f32 = 6f;
const uRoadWidth: f32 = 10f;
const uLanes: f32 = 3f;
const uDirection: f32 = -1f;
const uSpeedRange: vec2<f32> = vec2<f32>(120f, 160f);
const uTrail: f32 = 1f;
const uStretch: f32 = 0f;
const uSize: f32 = 1f;
const uRadiusScale: f32 = 2.1f;
const uMirror: f32 = 1f;
const uColorCount: f32 = 3f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> uv_1: vec2<f32>;
var<private> normal_1: vec3<f32>;
var<private> position_1: vec3<f32>;
var<private> aSeedA_1: vec4<f32>;
var<private> aSeedB_1: vec4<f32>;
var<private> aPair_1: f32;
var<private> aTone_1: f32;
var<private> vUv: vec2<f32>;
var<private> vNormal: vec3<f32>;
var<private> vView: vec3<f32>;
var<private> vColor: vec3<f32>;
var<private> vFog: f32;
var<private> vAbove: f32;
var<private> vThin: f32;
var<private> gl_Position: vec4<f32>;

fn square(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e21 = x_1;
    let _e22 = x_1;
    return (_e21 * _e22);
}

fn nsin(v: f32) -> f32 {
    var v_1: f32;

    v_1 = v;
    let _e24 = v_1;
    return ((sin(_e24) * 0.5f) + 0.5f);
}

fn gentle(p: f32) -> vec3<f32> {
    var p_1: f32;

    p_1 = p;
    let _e24 = p_1;
    let _e32 = sceneU.v[12];
    let _e46 = sceneU.v[12];
    let _e53 = p_1;
    let _e65 = sceneU.v[12];
    let _e83 = sceneU.v[12];
    return vec3<f32>(((cos((((_e24 * 3.1415927f) * 5f) + _e32.x)) * 25f) - (cos((0.31415927f + _e46.x)) * 25f)), ((sin(((((_e53 * 3.1415927f) * 2f) + 1.5707964f) + _e65.x)) * 15f) - (sin((1.6964601f + _e83.x)) * 15f)), 0f);
}

fn windX(p_2: f32) -> f32 {
    var p_3: f32;

    p_3 = p_2;
    let _e25 = p_3;
    let _e32 = sceneU.v[12];
    let _e39 = p_3;
    let _e46 = sceneU.v[12];
    let _e52 = square(cos((((3.1415927f * _e39) * 8f) + (_e46.x * 2f))));
    return ((cos((((3.1415927f * _e25) * 4f) + _e32.x)) * 25f) + (_e52 * 5f));
}

fn windY(p_4: f32) -> f32 {
    var p_5: f32;

    p_5 = p_4;
    let _e25 = p_5;
    let _e32 = sceneU.v[12];
    let _e35 = nsin((((3.1415927f * _e25) * 8f) + _e32.x));
    let _e40 = p_5;
    let _e45 = sceneU.v[12];
    let _e50 = nsin(((3.1415927f * _e40) + (_e45.x / 8f)));
    return ((-(_e35) * 10f) - (pow(_e50, 5f) * 10f));
}

fn winding(p_6: f32) -> vec3<f32> {
    var p_7: f32;

    p_7 = p_6;
    let _e24 = p_7;
    let _e25 = windX(_e24);
    let _e27 = windX(0.0125f);
    let _e29 = p_7;
    let _e30 = windY(_e29);
    let _e32 = windY(0.0125f);
    return vec3<f32>((_e25 - _e27), (_e30 - _e32), 0f);
}

fn hills(p_8: f32) -> vec3<f32> {
    var p_9: f32;

    p_9 = p_8;
    let _e24 = p_9;
    let _e32 = sceneU.v[12];
    let _e46 = sceneU.v[12];
    let _e53 = p_9;
    let _e61 = sceneU.v[12];
    let _e64 = nsin((((_e53 * 3.1415927f) * 6f) + _e61.x));
    let _e75 = sceneU.v[12];
    let _e78 = nsin((0.37699115f + _e75.x));
    let _e82 = p_9;
    let _e90 = sceneU.v[12];
    let _e93 = nsin((((_e82 * 3.1415927f) * 10f) + _e90.x));
    let _e104 = sceneU.v[12];
    let _e107 = nsin((0.62831855f + _e104.x));
    return vec3<f32>(((cos((((_e24 * 3.1415927f) * 3f) + _e32.x)) * 30f) - (cos((0.18849558f + _e46.x)) * 30f)), ((_e64 * 30f) - (_e78 * 30f)), ((_e93 * 20f) - (_e107 * 20f)));
}

fn racing(p_10: f32) -> vec3<f32> {
    var p_11: f32;

    p_11 = p_10;
    let _e24 = p_11;
    let _e32 = sceneU.v[12];
    let _e46 = sceneU.v[12];
    let _e53 = p_11;
    let _e61 = sceneU.v[12];
    let _e75 = sceneU.v[12];
    return vec3<f32>(((sin((((_e24 * 3.1415927f) * 2f) + _e32.x)) * 35f) - (sin((0.07853982f + _e46.x)) * 35f)), ((sin((((_e53 * 3.1415927f) * 3f) + _e61.x)) * 10f) - (sin((0.11780973f + _e75.x)) * 10f)), 0f);
}

fn deepX(p_12: f32) -> f32 {
    var p_13: f32;

    p_13 = p_12;
    let _e24 = p_13;
    let _e32 = sceneU.v[12];
    return (sin((((_e24 * 3.1415927f) * 4f) + _e32.x)) * 10f);
}

fn deepY(p_14: f32) -> f32 {
    var p_15: f32;

    p_15 = p_14;
    let _e24 = p_15;
    let _e28 = square(abs((_e24 * 10f)));
    let _e29 = p_15;
    let _e37 = sceneU.v[12];
    return (_e28 + (sin((((_e29 * 3.1415927f) * 8f) + _e37.x)) * 20f));
}

fn deep(p_16: f32) -> vec3<f32> {
    var p_17: f32;

    p_17 = p_16;
    let _e24 = p_17;
    let _e25 = deepX(_e24);
    let _e27 = deepX(0.02f);
    let _e29 = p_17;
    let _e30 = deepY(_e29);
    let _e32 = deepY(0.02f);
    return vec3<f32>((_e25 - _e27), (_e30 - _e32), 0f);
}

fn bend(p_18: f32) -> vec3<f32> {
    var p_19: f32;
    var d: vec3<f32>;

    p_19 = p_18;
    let _e24 = p_19;
    let _e25 = gentle(_e24);
    let _e29 = sceneU.v[13];
    let _e32 = p_19;
    let _e33 = winding(_e32);
    let _e37 = sceneU.v[13];
    let _e41 = p_19;
    let _e42 = hills(_e41);
    let _e46 = sceneU.v[13];
    let _e50 = p_19;
    let _e51 = racing(_e50);
    let _e55 = sceneU.v[13];
    let _e59 = p_19;
    let _e60 = deep(_e59);
    d = (((((_e25 * _e29.x) + (_e33 * _e37.y)) + (_e42 * _e46.z)) + (_e51 * _e55.w)) + (_e60 * uCurveB));
    let _e64 = d;
    return (_e64 * uCurvature);
}

fn run() {
    var laneWidth: f32 = 3.3333333f;
    var lane: f32;
    var laneX: f32;
    var carWidth: f32;
    var radius: f32;
    var len: f32;
    var speed: f32;
    var center: vec3<f32>;
    var depth: f32;
    var wanted: f32;
    var shown: f32;
    var p_20: vec3<f32>;
    var mv: vec4<f32>;
    var n: vec3<f32>;

    let _e37 = aSeedA_1;
    lane = min(floor((_e37.x * uLanes)), 2f);
    let _e46 = lane;
    let _e49 = laneWidth;
    let _e55 = aSeedA_1;
    let _e61 = laneWidth;
    laneX = ((((_e46 + 0.5f) * _e49) - 5f) + (((_e55.y - 0.5f) * 0.5f) * _e61));
    let _e67 = aSeedA_1;
    let _e70 = laneWidth;
    carWidth = (mix(0.3f, 0.5f, _e67.z) * _e70);
    let _e75 = aSeedA_1;
    radius = (mix(0.05f, 0.14f, _e75.w) * uSize);
    let _e82 = aSeedB_1;
    len = (((mix(0.03f, 0.2f, _e82.x) * uTravel) * uTrail) * 1f);
    let _e98 = aSeedB_1;
    speed = (mix(120f, 160f, _e98.y) * uDirection);
    let _e103 = laneX;
    let _e105 = aPair_1;
    let _e106 = carWidth;
    let _e109 = aSeedB_1;
    let _e113 = radius;
    let _e117 = position_1;
    let _e119 = len;
    let _e121 = len;
    let _e126 = sceneU.v[12];
    let _e128 = speed;
    let _e130 = aSeedB_1;
    let _e133 = ((_e126.x * _e128) + (_e130.z * uTravel));
    center = vec3<f32>(((uRoadX + _e103) + (_e105 * _e106)), ((_e109.w * 0.8f) + (_e113 * 1.3f)), (((_e117.z * _e119) + _e121) - (_e133 - (floor((_e133 / uTravel)) * uTravel))));
    let _e141 = center;
    vAbove = _e141.y;
    let _e144 = center;
    let _e146 = center;
    center.y = mix(_e144.y, (-(_e146.y) * 1.8f), uMirror);
    let _e152 = center;
    let _e153 = center;
    let _e157 = bend(abs((_e153.z / uTravel)));
    center = (_e152 + _e157);
    let _e163 = sceneU.v[8];
    let _e167 = sceneU.v[9];
    let _e171 = sceneU.v[10];
    let _e175 = sceneU.v[11];
    let _e197 = center;
    depth = max(0.1f, -((mat4x4<f32>(vec4<f32>(_e163.x, _e163.y, _e163.z, _e163.w), vec4<f32>(_e167.x, _e167.y, _e167.z, _e167.w), vec4<f32>(_e171.x, _e171.y, _e171.z, _e171.w), vec4<f32>(_e175.x, _e175.y, _e175.z, _e175.w)) * vec4<f32>(_e197.x, _e197.y, _e197.z, 1f)).z));
    let _e208 = radius;
    wanted = (_e208 * uRadiusScale);
    let _e211 = wanted;
    let _e212 = depth;
    let _e216 = sceneU.v[14];
    shown = max(_e211, ((_e212 * _e216.x) * 0.75f));
    let _e223 = wanted;
    let _e224 = shown;
    vThin = (_e223 / _e224);
    let _e226 = center;
    let _e227 = position_1;
    let _e229 = shown;
    let _e231 = position_1;
    let _e233 = shown;
    p_20 = (_e226 + vec3<f32>((_e227.x * _e229), ((_e231.y * _e233) * mix(1f, 2.2f, uMirror)), 0f));
    let _e247 = sceneU.v[8];
    let _e251 = sceneU.v[9];
    let _e255 = sceneU.v[10];
    let _e259 = sceneU.v[11];
    let _e281 = p_20;
    mv = (mat4x4<f32>(vec4<f32>(_e247.x, _e247.y, _e247.z, _e247.w), vec4<f32>(_e251.x, _e251.y, _e251.z, _e251.w), vec4<f32>(_e255.x, _e255.y, _e255.z, _e255.w), vec4<f32>(_e259.x, _e259.y, _e259.z, _e259.w)) * vec4<f32>(_e281.x, _e281.y, _e281.z, 1f));
    let _e293 = sceneU.v[4];
    let _e297 = sceneU.v[5];
    let _e301 = sceneU.v[6];
    let _e305 = sceneU.v[7];
    let _e327 = mv;
    gl_Position = (mat4x4<f32>(vec4<f32>(_e293.x, _e293.y, _e293.z, _e293.w), vec4<f32>(_e297.x, _e297.y, _e297.z, _e297.w), vec4<f32>(_e301.x, _e301.y, _e301.z, _e301.w), vec4<f32>(_e305.x, _e305.y, _e305.z, _e305.w)) * _e327);
    let _e329 = normal_1;
    n = _e329;
    let _e332 = n;
    n.y = (_e332.y * -1f);
    let _e343 = sceneU.v[1];
    let _e344 = _e343.xyz;
    let _e348 = sceneU.v[2];
    let _e349 = _e348.xyz;
    let _e353 = sceneU.v[3];
    let _e354 = _e353.xyz;
    let _e368 = n;
    vNormal = normalize((mat3x3<f32>(vec3<f32>(_e344.x, _e344.y, _e344.z), vec3<f32>(_e349.x, _e349.y, _e349.z), vec3<f32>(_e354.x, _e354.y, _e354.z)) * _e368));
    let _e371 = mv;
    vView = -(_e371.xyz);
    let _e374 = uv_1;
    vUv = _e374;
    let _e376 = aTone_1;
    let _e388 = sceneU.v[(15i + i32(i32(min(floor((_e376 * uColorCount)), 2f))))];
    vColor = _e388.xyz;
    let _e390 = mv;
    vFog = smoothstep(uFogNear, uFogFar, -(_e390.z));
    return;
}

fn main_1() {
    run();
    let _e34 = gl_Position;
    let _e36 = gl_Position;
    let _e39 = gl_Position;
    let _e41 = gl_Position;
    let _e46 = gl_Position;
    gl_Position = vec4<f32>(_e34.x, -(_e36.y), ((_e39.z + _e41.w) * 0.5f), _e46.w);
    return;
}

@vertex 
fn main(@location(2) uv: vec2<f32>, @location(1) normal: vec3<f32>, @location(0) position: vec3<f32>, @location(3) aSeedA: vec4<f32>, @location(4) aSeedB: vec4<f32>, @location(5) aPair: f32, @location(6) aTone: f32) -> VertexOutput {
    uv_1 = uv;
    normal_1 = normal;
    position_1 = position;
    aSeedA_1 = aSeedA;
    aSeedB_1 = aSeedB;
    aPair_1 = aPair;
    aTone_1 = aTone;
    main_1();
    let _e78 = vUv;
    let _e80 = vNormal;
    let _e82 = vView;
    let _e84 = vColor;
    let _e86 = vFog;
    let _e88 = vAbove;
    let _e90 = vThin;
    let _e92 = gl_Position;
    return VertexOutput(_e78, _e80, _e82, _e84, _e86, _e88, _e90, _e92);
}
