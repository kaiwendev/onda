struct U {
    v: array<vec4<f32>, 13>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uIntensity: f32 = 2.2f;
const uColorCount: i32 = 3i;
const uDistort: f32 = 0f;
const uOffset: vec2<f32> = vec2<f32>(0f, 0f);
const uNoiseAmount: f32 = 0.8f;
const uRayCount: i32 = 0i;
const uZoom: f32 = 1f;
const uRayWidth: f32 = 1f;
const uTwist: f32 = 0f;
const uFlow: f32 = 0f;
const uCenterFade: f32 = 1f;
const uEncode: f32 = 1f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn square(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e18 = x_1;
    let _e19 = x_1;
    return (_e18 * _e19);
}

fn gradient(p: vec2<f32>) -> vec4<f32> {
    var p_1: vec2<f32>;
    var x_2: f32;
    var a: vec4<f32> = vec4<f32>(0.47843137f, 0.16862746f, 1f, 1f);
    var b: vec4<f32> = vec4<f32>(1f, 0.23137255f, 0.83137256f, 1f);
    var c: vec4<f32> = vec4<f32>(0.24705882f, 0.41960785f, 1f, 1f);
    var local: vec4<f32>;

    p_1 = p;
    let _e18 = p_1;
    x_2 = clamp(((_e18.x * 3f) - 0.5f), 0f, 2f);
    let _e46 = x_2;
    if (_e46 < 1f) {
        let _e49 = a;
        let _e50 = b;
        let _e51 = x_2;
        local = mix(_e49, _e50, vec4(_e51));
    } else {
        let _e54 = b;
        let _e55 = c;
        let _e56 = x_2;
        local = mix(_e54, _e55, vec4((_e56 - 1f)));
    }
    let _e62 = local;
    return _e62;
}

fn hash21_(p_2: vec2<f32>) -> f32 {
    var p_3: vec2<f32>;
    var f: f32;

    p_3 = p_2;
    let _e18 = p_3;
    p_3 = floor(_e18);
    let _e21 = p_3;
    f = (52.982918f * fract(dot(_e21, vec2<f32>(0.065f, 0.005f))));
    let _e29 = f;
    return fract(_e29);
}

fn rot30_() -> mat2x2<f32> {
    return mat2x2<f32>(vec2<f32>(0.8f, -0.5f), vec2<f32>(0.5f, 0.8f));
}

fn layeredNoise(fragPx: vec2<f32>) -> f32 {
    var fragPx_1: vec2<f32>;
    var p_4: vec2<f32>;
    var q: vec2<f32>;
    var n: f32 = 0f;

    fragPx_1 = fragPx;
    let _e18 = fragPx_1;
    let _e22 = sceneU.v[2];
    let _e29 = sceneU.v[2];
    let _e35 = (_e18 + vec2<f32>((_e22.x * 30f), (-(_e29.x) * 21f)));
    let _e37 = vec2(1024f);
    p_4 = (_e35 - (floor((_e35 / _e37)) * _e37));
    let _e43 = rot30_();
    let _e44 = p_4;
    q = (_e43 * _e44);
    let _e49 = n;
    let _e51 = q;
    let _e52 = hash21_(_e51);
    n = (_e49 + (0.4f * _e52));
    let _e55 = n;
    let _e57 = q;
    let _e63 = hash21_(((_e57 * 2f) + vec2(17f)));
    n = (_e55 + (0.25f * _e63));
    let _e66 = n;
    let _e68 = q;
    let _e74 = hash21_(((_e68 * 4f) + vec2(47f)));
    n = (_e66 + (0.2f * _e74));
    let _e77 = n;
    let _e79 = q;
    let _e85 = hash21_(((_e79 * 8f) + vec2(113f)));
    n = (_e77 + (0.1f * _e85));
    let _e88 = n;
    let _e90 = q;
    let _e96 = hash21_(((_e90 * 16f) + vec2(191f)));
    n = (_e88 + (0.05f * _e96));
    let _e99 = n;
    return _e99;
}

fn edgeFade(frag: vec2<f32>, res: vec2<f32>, offset: vec2<f32>) -> f32 {
    var frag_1: vec2<f32>;
    var res_1: vec2<f32>;
    var offset_1: vec2<f32>;
    var toC: vec2<f32>;
    var r: f32;
    var x_3: f32;
    var q_1: f32;
    var s: f32;
    var tail: f32;
    var dn: f32;

    frag_1 = frag;
    res_1 = res;
    offset_1 = offset;
    let _e22 = frag_1;
    let _e24 = res_1;
    let _e27 = offset_1;
    toC = ((_e22 - (0.5f * _e24)) - _e27);
    let _e30 = toC;
    let _e33 = res_1;
    let _e35 = res_1;
    r = (length(_e30) / ((0.5f * min(_e33.x, _e35.y)) * uCenterFade));
    let _e42 = r;
    x_3 = clamp(_e42, 0f, 1f);
    let _e47 = x_3;
    let _e48 = x_3;
    let _e50 = x_3;
    let _e52 = x_3;
    let _e53 = x_3;
    q_1 = (((_e47 * _e48) * _e50) * ((_e52 * ((_e53 * 6f) - 15f)) + 10f));
    let _e63 = q_1;
    s = (_e63 * 0.5f);
    let _e67 = s;
    s = pow(_e67, 1.5f);
    let _e72 = s;
    let _e74 = square((1f - _e72));
    tail = (1f - _e74);
    let _e77 = s;
    let _e78 = tail;
    s = mix(_e77, _e78, 0.2f);
    let _e81 = frag_1;
    let _e84 = layeredNoise((_e81 * 0.15f));
    let _e89 = s;
    dn = (((_e84 - 0.5f) * 0.0015f) * _e89);
    let _e92 = s;
    let _e93 = dn;
    return clamp((_e92 + _e93), 0f, 1f);
}

fn rot2_(v: vec2<f32>, a_1: f32) -> vec2<f32> {
    var v_1: vec2<f32>;
    var a_2: f32;
    var s_1: f32;
    var c_1: f32;

    v_1 = v;
    a_2 = a_1;
    let _e20 = a_2;
    s_1 = sin(_e20);
    let _e23 = a_2;
    c_1 = cos(_e23);
    let _e26 = c_1;
    let _e27 = s_1;
    let _e29 = s_1;
    let _e30 = c_1;
    let _e34 = v_1;
    return (mat2x2<f32>(vec2<f32>(_e26, -(_e27)), vec2<f32>(_e29, _e30)) * _e34);
}

fn bendAngle(q_2: vec3<f32>, t: f32) -> f32 {
    var q_3: vec3<f32>;
    var t_1: f32;

    q_3 = q_2;
    t_1 = t;
    let _e21 = q_3;
    let _e25 = t_1;
    let _e32 = q_3;
    let _e36 = t_1;
    let _e44 = q_3;
    let _e48 = t_1;
    return (((0.8f * sin(((_e21.x * 0.55f) + (_e25 * 0.6f)))) + (0.7f * sin(((_e32.y * 0.5f) - (_e36 * 0.5f))))) + (0.6f * sin(((_e44.z * 0.6f) + (_e48 * 0.7f)))));
}

fn main_1() {
    var frag_2: vec2<f32>;
    var t_2: f32;
    var jitterAmp: f32 = 0.080000006f;
    var centered: vec2<f32>;
    var dir: vec3<f32>;
    var marchT: f32 = 0f;
    var col: vec3<f32> = vec3(0f);
    var n_1: f32;
    var amp: f32 = 0f;
    var edge: f32 = 0.5f;
    var twist: mat2x2<f32> = mat2x2<f32>(vec2<f32>(1f, 0f), vec2<f32>(0f, 1f));
    var a_3: f32;
    var c_2: f32;
    var s_2: f32;
    var i: i32 = 0i;
    var P: vec3<f32>;
    var rad: f32;
    var Pl: vec3<f32>;
    var stepLen: f32;
    var Pb: vec3<f32>;
    var grow: f32;
    var a1_: f32;
    var a2_: f32;
    var rayPattern: f32;
    var ang: f32;
    var comb: f32;
    var depth: f32;
    var spectral: vec3<f32>;
    var saw: f32;
    var tRay: f32;
    var unit: f32;
    var radius: f32;
    var lift: f32 = 1f;
    var k: i32 = 0i;
    var pulse: vec4<f32>;
    var d: f32;
    var m: vec2<f32>;
    var toC_1: vec2<f32>;
    var ang_1: f32;
    var streak: f32;
    var front: f32;
    var d_1: f32;

    let _e17 = gl_FragCoord_1;
    frag_2 = _e17.xy;
    let _e23 = sceneU.v[3];
    t_2 = _e23.x;
    let _e34 = frag_2;
    let _e40 = sceneU.v[1];
    centered = ((2f * (_e34 - uOffset)) - _e40.xy);
    let _e44 = centered;
    let _e48 = sceneU.v[1];
    dir = normalize(vec3<f32>(_e44.x, _e44.y, (_e48.y * 1f)));
    let _e65 = frag_2;
    let _e66 = layeredNoise(_e65);
    n_1 = _e66;
    if false {
        {
            let _e92 = centered;
            let _e98 = sceneU.v[1];
            a_3 = ((uTwist * length(_e92)) / _e98.y);
            let _e103 = a_3;
            c_2 = cos(_e103);
            let _e106 = a_3;
            s_2 = sin(_e106);
            let _e109 = c_2;
            let _e110 = s_2;
            let _e111 = s_2;
            let _e113 = c_2;
            twist = mat2x2<f32>(vec2<f32>(_e109, _e110), vec2<f32>(-(_e111), _e113));
        }
    }
    loop {
        let _e119 = i;
        if !((_e119 < 44i)) {
            break;
        }
        {
            let _e126 = marchT;
            let _e127 = dir;
            P = (_e126 * _e127);
            let _e131 = P;
            P.z = (_e131.z - 2f);
            let _e135 = P;
            rad = length(_e135);
            let _e138 = P;
            let _e140 = rad;
            Pl = (_e138 * (10f / max(_e140, 0.000001f)));
            if false {
                let _e149 = Pl;
                let _e151 = twist;
                let _e152 = Pl;
                let _e154 = (_e151 * _e152.xy);
                Pl.x = _e154.x;
                Pl.y = _e154.y;
            }
            let _e162 = sceneU.v[4];
            let _e163 = _e162.xyz;
            let _e167 = sceneU.v[5];
            let _e168 = _e167.xyz;
            let _e172 = sceneU.v[6];
            let _e173 = _e172.xyz;
            let _e187 = Pl;
            Pl = (mat3x3<f32>(vec3<f32>(_e163.x, _e163.y, _e163.z), vec3<f32>(_e168.x, _e168.y, _e168.z), vec3<f32>(_e173.x, _e173.y, _e173.z)) * _e187);
            let _e189 = rad;
            let _e192 = n_1;
            let _e193 = jitterAmp;
            stepLen = (min((_e189 - 0.3f), (_e192 * _e193)) + 0.1f);
            let _e199 = Pl;
            Pb = _e199;
            let _e201 = amp;
            if (_e201 > 0f) {
                {
                    let _e206 = marchT;
                    grow = smoothstep(0.35f, 3f, _e206);
                    let _e209 = amp;
                    let _e210 = grow;
                    let _e212 = Pl;
                    let _e215 = t_2;
                    let _e216 = bendAngle((_e212 * 0.6f), _e215);
                    a1_ = ((_e209 * _e210) * _e216);
                    let _e220 = amp;
                    let _e222 = grow;
                    let _e224 = Pl;
                    let _e231 = t_2;
                    let _e234 = bendAngle(((_e224.zyx * 0.5f) + vec3(3.1f)), (_e231 * 0.9f));
                    a2_ = (((0.5f * _e220) * _e222) * _e234);
                    let _e237 = Pb;
                    let _e239 = Pb;
                    let _e241 = a1_;
                    let _e242 = rot2_(_e239.xz, _e241);
                    Pb.x = _e242.x;
                    Pb.z = _e242.y;
                    let _e247 = Pb;
                    let _e249 = Pb;
                    let _e251 = a2_;
                    let _e252 = rot2_(_e249.xy, _e251);
                    Pb.x = _e252.x;
                    Pb.y = _e252.y;
                }
            }
            let _e257 = edge;
            let _e258 = edge;
            let _e261 = Pb;
            let _e263 = Pb;
            let _e266 = Pb;
            let _e272 = Pb;
            let _e274 = Pb;
            let _e277 = Pb;
            let _e279 = t_2;
            rayPattern = smoothstep(_e257, (_e258 + 0.2f), (sin((_e261.x + (cos(_e263.y) * cos(_e266.z)))) * sin((_e272.z + (sin(_e274.y) * cos((_e277.x + _e279)))))));
            if false {
                {
                    let _e291 = Pb;
                    let _e293 = Pb;
                    ang = atan2(_e291.y, _e293.x);
                    let _e301 = ang;
                    comb = (0.5f + (0.5f * cos((0f * _e301))));
                    let _e307 = comb;
                    comb = pow(_e307, 3f);
                    let _e310 = rayPattern;
                    let _e313 = comb;
                    rayPattern = (_e310 * smoothstep(0.15f, 0.95f, _e313));
                }
            }
            let _e316 = marchT;
            depth = (_e316 - uFlow);
            if true {
                {
                    let _e323 = depth;
                    saw = fract((_e323 * 0.25f));
                    let _e328 = saw;
                    let _e329 = saw;
                    let _e333 = saw;
                    tRay = ((_e328 * _e329) * (3f - (2f * _e333)));
                    let _e339 = tRay;
                    let _e345 = gradient(vec2<f32>(clamp(_e339, 0f, 1f), 0.5f));
                    spectral = (2f * _e345.xyz);
                }
            } else {
                {
                    let _e349 = depth;
                    spectral = (vec3(1f) + cos((vec3((_e349 * 3f)) + vec3<f32>(0f, 1f, 2f))));
                }
            }
            let _e361 = col;
            let _e364 = stepLen;
            let _e369 = rad;
            let _e372 = spectral;
            let _e374 = rayPattern;
            col = (_e361 + ((((0.05f / (0.4f + _e364)) * smoothstep(5f, 0f, _e369)) * _e372) * _e374));
            let _e377 = marchT;
            let _e378 = stepLen;
            marchT = (_e377 + _e378);
        }
        continuing {
            let _e123 = i;
            i = (_e123 + 1i);
        }
    }
    let _e380 = col;
    let _e381 = frag_2;
    let _e385 = sceneU.v[1];
    let _e387 = edgeFade(_e381, _e385.xy, uOffset);
    col = (_e380 * _e387);
    let _e389 = col;
    col = (_e389 * uIntensity);
    let _e395 = sceneU.v[1];
    let _e401 = sceneU.v[1];
    unit = (0.5f * min(_e395.x, _e401.y));
    let _e407 = frag_2;
    let _e412 = sceneU.v[1];
    let _e418 = unit;
    radius = (length(((_e407 - (0.5f * _e412.xy)) - uOffset)) / _e418);
    loop {
        let _e425 = k;
        if !((_e425 < 4i)) {
            break;
        }
        {
            let _e433 = k;
            let _e438 = sceneU.v[(8i + i32(_e433))];
            pulse = _e438;
            let _e440 = pulse;
            if (_e440.y <= 0f) {
                continue;
            }
            let _e444 = radius;
            let _e445 = pulse;
            let _e448 = pulse;
            d = ((_e444 - _e445.x) / _e448.z);
            let _e452 = lift;
            let _e453 = pulse;
            let _e455 = d;
            let _e457 = d;
            let _e461 = pulse;
            lift = (_e452 + ((_e453.y * exp((-(_e455) * _e457))) + _e461.w));
        }
        continuing {
            let _e429 = k;
            k = (_e429 + 1i);
        }
    }
    let _e468 = sceneU.v[7];
    if (_e468.z > 0f) {
        {
            let _e472 = frag_2;
            let _e476 = sceneU.v[7];
            let _e479 = unit;
            m = ((_e472 - _e476.xy) / vec2(_e479));
            let _e483 = lift;
            let _e487 = sceneU.v[7];
            let _e489 = m;
            let _e490 = m;
            let _e496 = sceneU.v[7];
            let _e501 = sceneU.v[7];
            lift = (_e483 + (_e487.z * exp((-(dot(_e489, _e490)) / max((_e496.w * _e501.w), 0.0001f)))));
        }
    }
    let _e513 = sceneU.v[12];
    if (_e513.z > 0f) {
        {
            let _e518 = frag_2;
            let _e523 = sceneU.v[1];
            toC_1 = ((_e518 - (0.5f * _e523.xy)) - uOffset);
            let _e529 = toC_1;
            let _e531 = toC_1;
            ang_1 = atan2(_e529.y, _e531.x);
            let _e537 = ang_1;
            let _e546 = ang_1;
            let _e555 = ang_1;
            streak = (((0.5f + (0.22f * sin(((_e537 * 5f) + 1.3f)))) + (0.16f * sin(((_e546 * 13f) + 4.1f)))) + (0.12f * sin(((_e555 * 29f) + 2.2f))));
            let _e567 = sceneU.v[12];
            let _e572 = streak;
            front = (_e567.x * (0.7f + (0.3f * _e572)));
            let _e577 = radius;
            let _e578 = front;
            d_1 = ((_e577 - _e578) / 0.2f);
            let _e583 = lift;
            let _e587 = sceneU.v[12];
            let _e590 = d_1;
            let _e592 = d_1;
            lift = (_e583 + (_e587.y * exp((-(_e590) * _e592))));
            let _e597 = lift;
            let _e598 = front;
            let _e599 = front;
            let _e602 = radius;
            lift = (_e597 * smoothstep(_e598, (_e599 - 0.5f), _e602));
        }
    }
    let _e605 = col;
    let _e606 = lift;
    let _e608 = ((_e605 * _e606) * uEncode);
    fragColor = vec4<f32>(_e608.x, _e608.y, _e608.z, 1f);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e32 = fragColor;
    return FragmentOutput(_e32);
}
