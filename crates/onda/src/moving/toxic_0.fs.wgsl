struct U {
    v: array<vec4<f32>, 10>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uSpin: f32 = -0.4f;
const uOffset: vec2<f32> = vec2<f32>(0.3f, -0.2f);
const uColor1_: vec3<f32> = vec3<f32>(0.5254902f, 0.8784314f, 0.11764706f);
const uColor2_: vec3<f32> = vec3<f32>(0.05882353f, 0.3529412f, 0.14117648f);
const uColor3_: vec3<f32> = vec3<f32>(0.011764706f, 0.0627451f, 0.015686275f);
const uContrast: f32 = 3.5f;
const uLighting: f32 = 0.4f;
const uSwirl: f32 = 0.25f;
const uScale: f32 = 1f;
const uDetail: i32 = 5i;
const uReveal: f32 = 1f;
const uLight: f32 = 0f;
const uOpacity: f32 = 1f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
@group(0) @binding(2) 
var uField: texture_2d<f32>;
@group(0) @binding(1) 
var soft: sampler;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn paint(screenSize: vec2<f32>, coords: vec2<f32>) -> vec3<f32> {
    var screenSize_1: vec2<f32>;
    var coords_1: vec2<f32>;
    var uv: vec2<f32>;
    var radius: f32;
    var speed: f32 = 301.80002f;
    var angle: f32;
    var mid: vec2<f32>;
    var uv2_: vec2<f32>;
    var i: i32 = 0i;
    var contrastMod: f32 = 2.2f;
    var amount: f32;
    var c1_: f32;
    var c2_: f32;
    var c3_: f32;
    var light: f32;
    var local: vec3<f32>;
    var gap: vec3<f32>;
    var base: f32 = 0.08571429f;
    var color: vec3<f32>;

    screenSize_1 = screenSize;
    coords_1 = coords;
    let _e23 = coords_1;
    let _e25 = screenSize_1;
    let _e28 = screenSize_1;
    uv = (((_e23 - (0.5f * _e25)) / vec2(length(_e28))) - uOffset);
    let _e34 = uv;
    radius = length(_e34);
    let _e41 = uv;
    let _e43 = uv;
    let _e46 = speed;
    let _e49 = radius;
    angle = ((atan2(_e41.y, _e43.x) + _e46) - (20f * ((uSwirl * _e49) + 0.75f)));
    let _e58 = screenSize_1;
    let _e59 = screenSize_1;
    mid = ((_e58 / vec2(length(_e59))) / vec2(2f));
    let _e67 = radius;
    let _e68 = angle;
    let _e71 = mid;
    let _e74 = radius;
    let _e75 = angle;
    let _e78 = mid;
    let _e82 = mid;
    uv = (vec2<f32>(((_e67 * cos(_e68)) + _e71.x), ((_e74 * sin(_e75)) + _e78.y)) - _e82);
    let _e84 = uv;
    uv = (_e84 * 30f);
    let _e92 = sceneU.v[4];
    speed = _e92.x;
    let _e94 = uv;
    let _e96 = uv;
    uv2_ = vec2((_e94.x + _e96.y));
    loop {
        let _e103 = i;
        if !((_e103 < 8i)) {
            break;
        }
        {
            let _e110 = i;
            if (_e110 >= uDetail) {
                break;
            }
            let _e112 = uv2_;
            let _e113 = uv;
            let _e115 = uv;
            let _e119 = uv;
            uv2_ = (_e112 + (vec2(sin(max(_e113.x, _e115.y))) + _e119));
            let _e123 = uv;
            let _e127 = uv2_;
            let _e131 = speed;
            let _e136 = uv2_;
            let _e139 = speed;
            uv = (_e123 + (0.5f * vec2<f32>(cos(((5.1123314f + (0.353f * _e127.y)) + (_e131 * 0.131121f))), sin((_e136.x - (0.113f * _e139))))));
            let _e146 = uv;
            let _e147 = uv;
            let _e149 = uv;
            let _e153 = uv;
            let _e157 = uv;
            uv = (_e146 - vec2((cos((_e147.x + _e149.y)) - sin(((_e153.x * 0.711f) - _e157.y)))));
        }
        continuing {
            let _e107 = i;
            i = (_e107 + 1i);
        }
    }
    let _e176 = uv;
    let _e180 = contrastMod;
    amount = min(2f, max(0f, ((length(_e176) * 0.035f) * _e180)));
    let _e187 = contrastMod;
    let _e189 = amount;
    c1_ = max(0f, (1f - (_e187 * abs((1f - _e189)))));
    let _e198 = contrastMod;
    let _e199 = amount;
    c2_ = max(0f, (1f - (_e198 * abs(_e199))));
    let _e207 = c1_;
    let _e208 = c2_;
    c3_ = (1f - min(1f, (_e207 + _e208)));
    let _e216 = c1_;
    let _e224 = c2_;
    light = ((0.2f * max(((_e216 * 5f) - 4f), 0f)) + (uLighting * max(((_e224 * 5f) - 4f), 0f)));
    if false {
        local = mix(uColor3_, vec3(1f), vec3(0.9f));
    } else {
        local = uColor3_;
    }
    let _e247 = local;
    gap = _e247;
    let _e253 = base;
    let _e256 = base;
    let _e258 = c1_;
    let _e260 = c2_;
    let _e263 = gap;
    let _e264 = c3_;
    let _e269 = light;
    color = (((_e253 * uColor1_) + ((1f - _e256) * (((uColor1_ * _e258) + (uColor2_ * _e260)) + (_e263 * _e264)))) + vec3(_e269));
    let _e273 = gap;
    let _e274 = color;
    return mix(_e273, _e274, vec3(1f));
}

fn run() {
    var cell: vec2<f32>;
    var p: vec2<f32>;
    var i_1: i32 = 0i;
    var twirl: vec4<f32>;
    var rel: vec2<f32>;
    var turn: f32;
    var c: f32;
    var s: f32;
    var color_1: vec3<f32>;
    var grain: f32;

    let _e20 = gl_FragCoord_1;
    cell = (floor(_e20.xy) + vec2(0.5f));
    let _e27 = cell;
    let _e32 = sceneU.v[2];
    let _e35 = cell;
    let _e42 = sceneU.v[3];
    p = (vec2<f32>(_e27.x, (_e32.y - _e35.y)) * _e42.x);
    let _e49 = sceneU.v[5];
    if (_e49.x > 0.5f) {
        {
            let _e53 = p;
            let _e54 = p;
            let _e59 = sceneU.v[1];
            let _e64 = p;
            let _e69 = sceneU.v[1];
            let _e75 = textureSample(uField, soft, vec2<f32>((_e54.x / _e59.x), (1f - (_e64.y / _e69.y))));
            p = (_e53 - _e75.xy);
        }
    }
    loop {
        let _e80 = i_1;
        if !((_e80 < 4i)) {
            break;
        }
        {
            let _e88 = i_1;
            let _e93 = sceneU.v[(6i + i32(_e88))];
            twirl = _e93;
            let _e95 = twirl;
            if (_e95.w <= 0f) {
                continue;
            }
            let _e99 = p;
            let _e100 = twirl;
            rel = (_e99 - _e100.xy);
            let _e104 = twirl;
            let _e106 = rel;
            let _e107 = rel;
            let _e110 = twirl;
            let _e112 = twirl;
            turn = (_e104.z * exp((-(dot(_e106, _e107)) / (_e110.w * _e112.w))));
            let _e119 = turn;
            c = cos(_e119);
            let _e122 = turn;
            s = sin(_e122);
            let _e125 = twirl;
            let _e127 = c;
            let _e128 = rel;
            let _e131 = s;
            let _e132 = rel;
            let _e136 = s;
            let _e137 = rel;
            let _e140 = c;
            let _e141 = rel;
            p = (_e125.xy + vec2<f32>(((_e127 * _e128.x) - (_e131 * _e132.y)), ((_e136 * _e137.x) + (_e140 * _e141.y))));
        }
        continuing {
            let _e84 = i_1;
            i_1 = (_e84 + 1i);
        }
    }
    let _e150 = sceneU.v[1];
    let _e152 = p;
    let _e157 = sceneU.v[1];
    let _e160 = p;
    let _e164 = paint(_e150.xy, vec2<f32>(_e152.x, (_e157.y - _e160.y)));
    color_1 = _e164;
    let _e167 = cell;
    grain = ((fract((52.982918f * fract(dot(_e167, vec2<f32>(0.06711056f, 0.00583715f))))) - 0.5f) / 255f);
    let _e180 = color_1;
    let _e181 = grain;
    color_1 = clamp((_e180 + vec3(_e181)), vec3(0f), vec3(1f));
    let _e189 = color_1;
    let _e190 = (_e189 * uOpacity);
    fragColor = vec4<f32>(_e190.x, _e190.y, _e190.z, uOpacity);
    return;
}

fn main_1() {
    var c_1: vec3<f32>;
    var l: f32;

    run();
    let _e20 = fragColor;
    let _e26 = sceneU.v[0];
    c_1 = clamp((_e20.xyz * (1f + _e26.x)), vec3(0f), vec3(1f));
    let _e36 = c_1;
    l = dot(_e36, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e43 = c_1;
    let _e44 = l;
    let _e45 = l;
    let _e53 = l;
    c_1 = (_e43 * ((_e44 - (max((_e45 - 0.42f), 0f) * 0.62f)) / max(_e53, 0.001f)));
    let _e58 = c_1;
    let _e59 = fragColor;
    fragColor = vec4<f32>(_e58.x, _e58.y, _e58.z, _e59.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e38 = fragColor;
    return FragmentOutput(_e38);
}
