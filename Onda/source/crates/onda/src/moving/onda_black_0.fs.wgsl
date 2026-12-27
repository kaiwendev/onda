struct U {
    v: array<vec4<f32>, 10>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uFocal: vec2<f32> = vec2<f32>(0.5f, 0.5f);
const uRotation: vec2<f32> = vec2<f32>(1f, 0f);
const uDensity: f32 = 1.3f;
const uSpeed: f32 = 1f;
const uMouse: vec2<f32> = vec2<f32>(0.5f, 0.5f);
const uStarGlow: f32 = 0.0225f;
const uFlareGain: f32 = 0.45f;
const uMouseRepulsion: f32 = 1f;
const uTwinkleIntensity: f32 = 0.5f;
const uRepulsionStrength: f32 = 2f;
const uMouseActiveFactor: f32 = 0f;
const uAutoCenterRepulsion: f32 = 0f;
const uLayers: i32 = 4i;
const uColorCount: i32 = 3i;
const uReveal: f32 = 1f;
const uMode: f32 = 0f;
const uBackground: vec3<f32> = vec3<f32>(0f, 0f, 0f);
const uOpacity: f32 = 1f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn Hash21_(p: vec2<f32>) -> f32 {
    var p_1: vec2<f32>;

    p_1 = p;
    let _e24 = p_1;
    p_1 = fract((_e24 * vec2<f32>(123.34f, 456.21f)));
    let _e30 = p_1;
    let _e31 = p_1;
    let _e32 = p_1;
    p_1 = (_e30 + vec2(dot(_e31, (_e32 + vec2(45.32f)))));
    let _e39 = p_1;
    let _e41 = p_1;
    return fract((_e39.x * _e41.y));
}

fn tri(x: f32) -> f32 {
    var x_1: f32;

    x_1 = x;
    let _e24 = x_1;
    return abs(((fract(_e24) * 2f) - 1f));
}

fn tris(x_2: f32) -> f32 {
    var x_3: f32;
    var t: f32;

    x_3 = x_2;
    let _e24 = x_3;
    t = fract(_e24);
    let _e31 = t;
    return (1f - smoothstep(0f, 1f, abs(((2f * _e31) - 1f))));
}

fn trisn(x_4: f32) -> f32 {
    var x_5: f32;
    var t_1: f32;

    x_5 = x_4;
    let _e24 = x_5;
    t_1 = fract(_e24);
    let _e32 = t_1;
    return ((2f * (1f - smoothstep(0f, 1f, abs(((2f * _e32) - 1f))))) - 1f);
}

fn hsv2rgb(c: vec3<f32>) -> vec3<f32> {
    var c_1: vec3<f32>;
    var K: vec4<f32> = vec4<f32>(1f, 0.6666667f, 0.33333334f, 3f);
    var p_2: vec3<f32>;

    c_1 = c;
    let _e34 = c_1;
    let _e36 = K;
    let _e42 = K;
    p_2 = abs(((fract((_e34.xxx + _e36.xyz)) * 6f) - _e42.www));
    let _e47 = c_1;
    let _e49 = K;
    let _e51 = p_2;
    let _e52 = K;
    let _e60 = c_1;
    return (_e47.z * mix(_e49.xxx, clamp((_e51 - _e52.xxx), vec3(0f), vec3(1f)), vec3(_e60.y)));
}

fn Star(uv: vec2<f32>, flare: f32, radial: vec2<f32>, invReach: f32) -> f32 {
    var uv_1: vec2<f32>;
    var flare_1: f32;
    var radial_1: vec2<f32>;
    var invReach_1: f32;
    var d: f32;
    var m: f32;
    var rays: f32;

    uv_1 = uv;
    flare_1 = flare;
    radial_1 = radial;
    invReach_1 = invReach;
    let _e30 = uv_1;
    d = length(_e30);
    let _e33 = d;
    m = (uStarGlow / _e33);
    let _e39 = uv_1;
    let _e41 = uv_1;
    rays = smoothstep(0f, 1f, (1f - abs(((_e39.x * _e41.y) * 1000f))));
    let _e50 = m;
    let _e51 = rays;
    let _e52 = flare_1;
    m = (_e50 + ((_e51 * _e52) * uFlareGain));
    let _e56 = uv_1;
    uv_1 = (_e56 * mat2x2<f32>(vec2<f32>(0.7071f, -0.7071f), vec2<f32>(0.7071f, 0.7071f)));
    let _e69 = uv_1;
    let _e71 = uv_1;
    rays = smoothstep(0f, 1f, (1f - abs(((_e69.x * _e71.y) * 1000f))));
    let _e79 = m;
    let _e80 = rays;
    let _e83 = flare_1;
    m = (_e79 + (((_e80 * 0.3f) * _e83) * uFlareGain));
    let _e87 = m;
    let _e90 = d;
    let _e91 = invReach_1;
    m = (_e87 * smoothstep(1f, 0.2f, (_e90 * _e91)));
    let _e95 = m;
    return _e95;
}

fn StarLayer(uv_2: vec2<f32>, radial_2: vec2<f32>, repelAt: vec2<f32>, pushCells: f32, spread: f32) -> vec3<f32> {
    var uv_3: vec2<f32>;
    var radial_3: vec2<f32>;
    var repelAt_1: vec2<f32>;
    var pushCells_1: f32;
    var spread_1: f32;
    var col: vec3<f32> = vec3(0f);
    var gv: vec2<f32>;
    var id: vec2<f32>;
    var y: i32 = -1i;
    var x_6: i32;
    var offset: vec2<f32>;
    var si: vec2<f32>;
    var seed: f32;
    var pad: vec2<f32>;
    var size: f32;
    var glossLocal: f32;
    var flareSize: f32;
    var pick: f32;
    var base: vec3<f32>;
    var shift: vec2<f32>;
    var invReach_2: f32;
    var star: f32;
    var twinkle: f32;

    uv_3 = uv_2;
    radial_3 = radial_2;
    repelAt_1 = repelAt;
    pushCells_1 = pushCells;
    spread_1 = spread;
    let _e35 = uv_3;
    gv = (fract(_e35) - vec2(0.5f));
    let _e41 = uv_3;
    id = floor(_e41);
    loop {
        let _e47 = y;
        if !((_e47 <= 1i)) {
            break;
        }
        {
            x_6 = -1i;
            loop {
                let _e57 = x_6;
                if !((_e57 <= 1i)) {
                    break;
                }
                {
                    let _e64 = x_6;
                    let _e66 = y;
                    offset = vec2<f32>(f32(_e64), f32(_e66));
                    let _e70 = id;
                    let _e71 = offset;
                    si = (_e70 + _e71);
                    let _e74 = si;
                    let _e75 = Hash21_(_e74);
                    seed = _e75;
                    let _e77 = seed;
                    let _e83 = sceneU.v[1];
                    let _e89 = tris(((_e77 * 34f) + ((_e83.x * uSpeed) / 10f)));
                    let _e90 = seed;
                    let _e96 = sceneU.v[1];
                    let _e102 = tris(((_e90 * 38f) + ((_e96.x * uSpeed) / 30f)));
                    pad = (vec2<f32>(_e89, _e102) - vec2(0.5f));
                    let _e108 = gv;
                    let _e109 = offset;
                    let _e111 = pad;
                    let _e113 = gv;
                    let _e114 = offset;
                    let _e116 = pad;
                    if (dot(((_e108 - _e109) - _e111), ((_e113 - _e114) - _e116)) >= 1f) {
                        continue;
                    }
                    let _e121 = seed;
                    size = fract((_e121 * 345.32f));
                    let _e129 = sceneU.v[3];
                    let _e132 = seed;
                    let _e137 = tri((_e129.x / ((3f * _e132) + 1f)));
                    glossLocal = _e137;
                    let _e141 = size;
                    let _e143 = glossLocal;
                    flareSize = (smoothstep(0.9f, 1f, _e141) * _e143);
                    let _e146 = si;
                    let _e150 = Hash21_((_e146 + vec2(7f)));
                    pick = (_e150 * 3f);
                    let _e156 = pick;
                    let _e168 = sceneU.v[(6i + i32(i32(min(floor(_e156), 2f))))];
                    base = _e168.xyz;
                    shift = vec2(0f);
                    invReach_2 = 1f;
                    let _e176 = gv;
                    let _e177 = offset;
                    let _e179 = pad;
                    let _e181 = shift;
                    let _e183 = flareSize;
                    let _e184 = radial_3;
                    let _e185 = invReach_2;
                    let _e186 = Star((((_e176 - _e177) - _e179) - _e181), _e183, _e184, _e185);
                    star = _e186;
                    let _e191 = sceneU.v[1];
                    let _e194 = seed;
                    let _e198 = trisn(((_e191.x * uSpeed) + (_e194 * 6.2831f)));
                    twinkle = ((_e198 * 0.5f) + 1f);
                    let _e205 = twinkle;
                    twinkle = mix(1f, _e205, uTwinkleIntensity);
                    let _e207 = col;
                    let _e208 = star;
                    let _e209 = twinkle;
                    let _e211 = size;
                    let _e213 = base;
                    col = (_e207 + (((_e208 * _e209) * _e211) * _e213));
                }
                continuing {
                    let _e61 = x_6;
                    x_6 = (_e61 + 1i);
                }
            }
        }
        continuing {
            let _e51 = y;
            y = (_e51 + 1i);
        }
    }
    let _e216 = col;
    return _e216;
}

fn run() {
    var focalPx: vec2<f32>;
    var uv_4: vec2<f32>;
    var mouseNorm: vec2<f32> = vec2<f32>(0f, 0f);
    var repelAt_2: vec2<f32> = vec2(0f);
    var strength: f32 = 0f;
    var push: f32 = 0f;
    var radius: f32;
    var local: vec2<f32>;
    var radial_4: vec2<f32>;
    var angle: f32;
    var col_1: vec3<f32> = vec3(0f);
    var layers: f32 = 4f;
    var k: i32 = 0i;
    var i: f32;
    var depth: f32;
    var scale: f32;
    var fade: f32;
    var offset_1: vec2<f32>;
    var lit: vec3<f32>;
    var energy: f32;
    var tint: vec3<f32>;
    var ink: vec3<f32>;
    var coverage: f32;
    var local_1: vec4<f32>;
    var alpha: f32;

    let _e25 = sceneU.v[2];
    focalPx = (uFocal * _e25.xy);
    let _e30 = gl_FragCoord_1;
    let _e32 = focalPx;
    let _e37 = sceneU.v[2];
    uv_4 = ((_e30.xy - _e32) / vec2(_e37.y));
    if false {
        {
            strength = uAutoCenterRepulsion;
            let _e64 = strength;
            push = (_e64 * 0.05f);
        }
    } else {
        if true {
            {
                let _e73 = sceneU.v[2];
                let _e76 = focalPx;
                let _e81 = sceneU.v[2];
                repelAt_2 = (((uMouse * _e73.xy) - _e76) / vec2(_e81.y));
                strength = 2f;
                let _e89 = strength;
                push = ((_e89 * 0.05f) * uMouseActiveFactor);
            }
        } else {
            {
                let _e93 = uv_4;
                let _e94 = mouseNorm;
                uv_4 = (_e93 + ((_e94 * 0.1f) * uMouseActiveFactor));
            }
        }
    }
    let _e101 = strength;
    radius = (0.16f + (0.04f * _e101));
    let _e105 = uv_4;
    if (length(_e105) > 0.0001f) {
        let _e109 = uv_4;
        local = normalize(_e109);
    } else {
        local = vec2<f32>(1f, 0f);
    }
    let _e115 = local;
    radial_4 = _e115;
    let _e120 = sceneU.v[5];
    angle = _e120.x;
    let _e123 = angle;
    let _e125 = angle;
    let _e128 = angle;
    let _e130 = angle;
    let _e135 = uv_4;
    uv_4 = (mat2x2<f32>(vec2<f32>(cos(_e123), -(sin(_e125))), vec2<f32>(sin(_e128), cos(_e130))) * _e135);
    let _e153 = uv_4;
    uv_4 = (mat2x2<f32>(vec2<f32>(1f, -0f), vec2<f32>(0f, 1f)) * _e153);
    let _e155 = angle;
    let _e157 = angle;
    let _e160 = angle;
    let _e162 = angle;
    let _e167 = radial_4;
    radial_4 = (mat2x2<f32>(vec2<f32>(cos(_e155), -(sin(_e157))), vec2<f32>(sin(_e160), cos(_e162))) * _e167);
    let _e185 = radial_4;
    radial_4 = (mat2x2<f32>(vec2<f32>(1f, -0f), vec2<f32>(0f, 1f)) * _e185);
    let _e187 = angle;
    let _e189 = angle;
    let _e192 = angle;
    let _e194 = angle;
    let _e199 = repelAt_2;
    repelAt_2 = (mat2x2<f32>(vec2<f32>(cos(_e187), -(sin(_e189))), vec2<f32>(sin(_e192), cos(_e194))) * _e199);
    let _e217 = repelAt_2;
    repelAt_2 = (mat2x2<f32>(vec2<f32>(1f, -0f), vec2<f32>(0f, 1f)) * _e217);
    loop {
        let _e227 = k;
        if !((_e227 < 8i)) {
            break;
        }
        {
            let _e234 = k;
            if (_e234 >= uLayers) {
                break;
            }
            let _e236 = k;
            let _e238 = layers;
            i = (f32(_e236) / _e238);
            let _e241 = i;
            let _e245 = sceneU.v[4];
            depth = fract((_e241 + _e245.x));
            let _e256 = depth;
            scale = mix(26f, 0.65f, _e256);
            let _e259 = depth;
            let _e262 = depth;
            fade = (_e259 * smoothstep(1f, 0.9f, _e262));
            let _e266 = i;
            offset_1 = vec2((_e266 * 453.32f));
            let _e271 = col_1;
            let _e272 = uv_4;
            let _e273 = scale;
            let _e275 = offset_1;
            let _e277 = radial_4;
            let _e278 = repelAt_2;
            let _e279 = scale;
            let _e281 = offset_1;
            let _e283 = push;
            let _e284 = scale;
            let _e287 = scale;
            let _e288 = radius;
            let _e291 = StarLayer(((_e272 * _e273) + _e275), _e277, ((_e278 * _e279) + _e281), (_e283 * _e284), (1f / (_e287 * _e288)));
            let _e292 = fade;
            col_1 = (_e271 + (_e291 * _e292));
        }
        continuing {
            let _e231 = k;
            k = (_e231 + 1i);
        }
    }
    let _e295 = col_1;
    col_1 = (_e295 * uReveal);
    if false {
        {
            let _e300 = col_1;
            let _e303 = col_1;
            lit = (_e300 * smoothstep(0f, 0.3f, length(_e303)));
            let _e308 = lit;
            let _e310 = lit;
            let _e313 = lit;
            energy = max(max(_e308.x, _e310.y), _e313.z);
            let _e317 = lit;
            let _e318 = energy;
            tint = (_e317 / vec3(max(_e318, 0.0001f)));
            let _e324 = tint;
            let _e326 = tint;
            ink = (_e324 * (0.16f / max(dot(_e326, vec3<f32>(0.2126f, 0.7152f, 0.0722f)), 0.16f)));
            let _e337 = energy;
            coverage = ((pow(min((_e337 * 1.3f), 1f), 1.3f) * 0.92f) * uOpacity);
            if false {
                let _e351 = ink;
                let _e352 = coverage;
                let _e353 = (_e351 * _e352);
                let _e354 = coverage;
                local_1 = vec4<f32>(_e353.x, _e353.y, _e353.z, _e354);
            } else {
                let _e359 = ink;
                let _e360 = coverage;
                let _e362 = mix(uBackground, _e359, vec3(_e360));
                local_1 = vec4<f32>(_e362.x, _e362.y, _e362.z, 1f);
            }
            let _e369 = local_1;
            fragColor = _e369;
            return;
        }
    } else {
        if false {
            {
                let _e375 = col_1;
                alpha = (min(smoothstep(0f, 0.3f, length(_e375)), 1f) * uOpacity);
                let _e382 = col_1;
                let _e383 = alpha;
                let _e384 = (_e382 * _e383);
                let _e385 = alpha;
                fragColor = vec4<f32>(_e384.x, _e384.y, _e384.z, _e385);
                return;
            }
        } else {
            {
                let _e390 = col_1;
                let _e393 = mix(uBackground, _e390, vec3(1f));
                fragColor = vec4<f32>(_e393.x, _e393.y, _e393.z, 1f);
                return;
            }
        }
    }
}

fn main_1() {
    var c_2: vec3<f32>;

    run();
    let _e23 = fragColor;
    let _e29 = sceneU.v[0];
    c_2 = clamp((_e23.xyz * (1f + _e29.x)), vec3(0f), vec3(1f));
    let _e39 = c_2;
    let _e40 = fragColor;
    fragColor = vec4<f32>(_e39.x, _e39.y, _e39.z, _e40.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e44 = fragColor;
    return FragmentOutput(_e44);
}
