struct U {
    v: array<vec4<f32>, 11>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uRoadColor: vec3<f32> = vec3<f32>(0.03137255f, 0.03137255f, 0.039215688f);
const uLineColor: vec3<f32> = vec3<f32>(0.14509805f, 0.14509805f, 0.1764706f);
const uBackground: vec3<f32> = vec3<f32>(0f, 0f, 0f);
const uRoadWidth: f32 = 10f;
const uMedian: f32 = 2f;
const uLanes: f32 = 3f;
const uTransparent: f32 = 1f;
const uOpacity: f32 = 0.1f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> vRoad_1: vec2<f32>;
var<private> vFog_1: f32;

fn stripe(d: f32, w: f32) -> f32 {
    var d_1: f32;
    var w_1: f32;
    var aa: f32;

    d_1 = d;
    w_1 = w;
    let _e18 = d_1;
    let _e19 = fwidth(_e18);
    aa = (_e19 * 1.2f);
    let _e24 = w_1;
    let _e25 = aa;
    let _e27 = w_1;
    let _e28 = aa;
    let _e30 = d_1;
    return (1f - smoothstep((_e24 - _e25), (_e27 + _e28), _e30));
}

fn run() {
    var rx: f32;
    var local: vec3<f32>;
    var color: vec3<f32>;
    var laneWidth: f32 = 3.3333333f;
    var shoulder: f32;
    var nearest: f32;
    var inner: f32;
    var dash: f32;
    var marks: f32;
    var alpha: f32;

    let _e14 = vRoad_1;
    rx = (abs(_e14.x) - 1f);
    let _e22 = rx;
    if (_e22 < 0f) {
        local = mix(uRoadColor, uLineColor, vec3(0.12f));
    } else {
        local = uRoadColor;
    }
    let _e37 = local;
    color = _e37;
    let _e39 = rx;
    if (_e39 >= 0f) {
        {
            let _e46 = rx;
            let _e51 = stripe(abs((_e46 - 0.3f)), 0.07f);
            let _e52 = rx;
            let _e59 = stripe(abs((_e52 - 9.7f)), 0.07f);
            shoulder = max(_e51, _e59);
            let _e62 = rx;
            let _e63 = laneWidth;
            nearest = floor(((_e62 / _e63) + 0.5f));
            let _e70 = nearest;
            let _e72 = nearest;
            inner = (step(0.5f, _e70) * step(_e72, 2.5f));
            let _e80 = vRoad_1;
            let _e85 = sceneU.v[9];
            dash = step(0.5f, fract(((_e80.y - (_e85.x * 120f)) / 14f)));
            let _e95 = shoulder;
            let _e96 = rx;
            let _e97 = nearest;
            let _e98 = laneWidth;
            let _e103 = stripe(abs((_e96 - (_e97 * _e98))), 0.06f);
            let _e104 = inner;
            let _e106 = dash;
            marks = max(_e95, ((_e103 * _e104) * _e106));
            let _e110 = color;
            let _e111 = marks;
            color = mix(_e110, uLineColor, vec3(_e111));
        }
    }
    let _e116 = vFog_1;
    alpha = (mix(1f, (1f - _e116), uTransparent) * uOpacity);
    let _e121 = color;
    let _e122 = vFog_1;
    let _e128 = mix(_e121, uBackground, vec3((_e122 * 0f)));
    let _e129 = alpha;
    fragColor = vec4<f32>(_e128.x, _e128.y, _e128.z, _e129);
    return;
}

fn main_1() {
    var c: vec3<f32>;
    var l: f32;

    run();
    let _e14 = fragColor;
    let _e20 = sceneU.v[0];
    c = clamp((_e14.xyz * (1f + _e20.x)), vec3(0f), vec3(1f));
    let _e30 = c;
    l = dot(_e30, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e37 = c;
    let _e38 = l;
    let _e39 = l;
    let _e47 = l;
    c = (_e37 * ((_e38 - (max((_e39 - 0.42f), 0f) * 0.62f)) / max(_e47, 0.001f)));
    let _e52 = c;
    let _e53 = fragColor;
    fragColor = vec4<f32>(_e52.x, _e52.y, _e52.z, _e53.w);
    return;
}

@fragment 
fn main(@location(0) vRoad: vec2<f32>, @location(1) vFog: f32) -> FragmentOutput {
    vRoad_1 = vRoad;
    vFog_1 = vFog;
    main_1();
    let _e30 = fragColor;
    return FragmentOutput(_e30);
}
