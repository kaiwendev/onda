struct U {
    v: array<vec4<f32>, 11>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uAim: vec2<f32> = vec2<f32>(0f, 1f);
const uColor: vec3<f32> = vec3<f32>(0.37254903f, 0.9607843f, 0.8784314f);
const uSpread: f32 = 0.9f;
const uLength: f32 = 3f;
const uFade: f32 = 1f;
const uSaturation: f32 = 1f;
const uPulsating: f32 = 0f;
const uNoise: f32 = 0f;
const uDistortion: f32 = 0.12f;
const uDensity: f32 = 1f;
const uSharpness: f32 = 0.35f;
const uGlow: f32 = 0.6f;
const uHaze: f32 = 0.5f;
const uAtmosphere: f32 = 1f;
const uIntensity: f32 = 1.3f;
const uIntro: vec2<f32> = vec2<f32>(2.6f, 1f);
const uLight: f32 = 0f;
const uOpacity: f32 = 1f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn hash(p: vec2<f32>) -> f32 {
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

fn valueNoise(p_2: vec2<f32>) -> f32 {
    var p_3: vec2<f32>;
    var i: vec2<f32>;
    var f: vec2<f32>;
    var w: vec2<f32>;

    p_3 = p_2;
    let _e24 = p_3;
    i = floor(_e24);
    let _e27 = p_3;
    let _e28 = i;
    f = (_e27 - _e28);
    let _e31 = f;
    let _e32 = f;
    let _e34 = f;
    let _e36 = f;
    let _e37 = f;
    w = (((_e31 * _e32) * _e34) * ((_e36 * ((_e37 * 6f) - vec2(15f))) + vec2(10f)));
    let _e49 = i;
    let _e50 = hash(_e49);
    let _e51 = i;
    let _e56 = hash((_e51 + vec2<f32>(1f, 0f)));
    let _e57 = w;
    let _e60 = i;
    let _e65 = hash((_e60 + vec2<f32>(0f, 1f)));
    let _e66 = i;
    let _e71 = hash((_e66 + vec2<f32>(1f, 1f)));
    let _e72 = w;
    let _e75 = w;
    return mix(mix(_e50, _e56, _e57.x), mix(_e65, _e71, _e72.x), _e75.y);
}

fn shape(strength: f32, width: f32) -> f32 {
    var strength_1: f32;
    var width_1: f32;
    var edge: f32;

    strength_1 = strength;
    width_1 = width;
    let _e30 = width_1;
    edge = max(mix(0.5f, 0.08f, uSharpness), _e30);
    let _e33 = strength_1;
    let _e35 = edge;
    let _e38 = edge;
    let _e40 = strength_1;
    return mix(_e33, smoothstep((0.62f - _e35), (0.62f + _e38), _e40), uSharpness);
}

fn run() {
    var coord: vec2<f32>;
    var delta: vec2<f32>;
    var distance_: f32;
    var dir: vec2<f32>;
    var cosAngle: f32;
    var angle: f32;
    var slope: f32;
    var depth: f32;
    var source: f32;
    var glowLight: f32;
    var spread: f32;
    var lengthFalloff: f32;
    var fadeFalloff: f32;
    var envelope: f32;
    var reveal: f32;
    var phaseA: f32;
    var phaseB: f32;
    var phaseC: f32;
    var phaseD: f32;
    var strengthA: f32;
    var strengthB: f32;
    var widthA: f32;
    var widthB: f32;
    var local: f32;
    var pulseA: f32;
    var local_1: f32;
    var pulseB: f32;
    var rayLight: f32;
    var around: f32;
    var drift: vec2<f32>;
    var fog: f32;
    var toCursor: vec2<f32>;
    var cursorDistance: f32;
    var along: f32;
    var side: f32;
    var trail: f32;
    var width_2: f32;
    var behind: f32;
    var shade: f32;
    var boost: f32 = 0f;
    var i_1: i32 = 0i;
    var wave: vec4<f32>;
    var x: f32;
    var light: f32;
    var n: f32;
    var near: f32;
    var tint: vec3<f32>;
    var gray: f32;
    var hue: vec3<f32>;
    var grain: f32;
    var color: vec3<f32>;
    var energy: f32;
    var tone: vec3<f32>;
    var warm: f32;
    var ink: vec3<f32>;
    var density: f32;
    var local_2: f32;
    var level: f32;
    var top: f32;
    var shown: vec3<f32>;

    let _e23 = gl_FragCoord_1;
    let _e28 = sceneU.v[1];
    let _e31 = gl_FragCoord_1;
    let _e38 = sceneU.v[2];
    coord = (vec2<f32>(_e23.x, (_e28.y - _e31.y)) / vec2(_e38.x));
    let _e43 = coord;
    let _e47 = sceneU.v[4];
    delta = (_e43 - _e47.xy);
    let _e51 = delta;
    distance_ = length(_e51);
    let _e54 = delta;
    let _e55 = distance_;
    dir = (_e54 / vec2(max(_e55, 0.0001f)));
    let _e61 = dir;
    cosAngle = dot(_e61, uAim);
    let _e64 = cosAngle;
    let _e68 = sceneU.v[3];
    let _e72 = distance_;
    angle = (_e64 + ((uDistortion * sin(((_e68.x * 2f) + (_e72 * 0.02f)))) * 0.2f));
    let _e82 = angle;
    let _e83 = fwidth(_e82);
    slope = _e83;
    let _e85 = distance_;
    let _e89 = sceneU.v[5];
    depth = (_e85 / _e89.x);
    let _e93 = depth;
    let _e95 = depth;
    let _e102 = depth;
    source = ((exp(((-(_e93) * _e95) * 9f)) * 0.9f) + (exp((-(_e102) * 3.2f)) * 0.25f));
    let _e111 = source;
    let _e116 = cosAngle;
    glowLight = ((uGlow * _e111) * smoothstep(-0.2f, 0.6f, _e116));
    let _e120 = angle;
    spread = pow(max(_e120, 0f), 1.1111112f);
    let _e129 = distance_;
    let _e133 = sceneU.v[5];
    lengthFalloff = clamp((1f - (_e129 / (_e133.x * uLength))), 0f, 1f);
    let _e143 = distance_;
    let _e147 = sceneU.v[5];
    fadeFalloff = clamp((1f - (_e143 / (_e147.x * uFade))), 0.5f, 1f);
    let _e156 = spread;
    let _e157 = lengthFalloff;
    let _e159 = fadeFalloff;
    envelope = ((_e156 * _e157) * _e159);
    let _e176 = depth;
    reveal = (1.3f * (1f - smoothstep(2.25f, 2.6f, _e176)));
    let _e181 = envelope;
    let _e184 = glowLight;
    let _e186 = reveal;
    if ((((_e181 * 1.6f) + _e184) * _e186) < 0.0015f) {
        {
            fragColor = vec4(0f);
            return;
        }
    }
    let _e192 = angle;
    let _e199 = sceneU.v[3];
    phaseA = (((_e192 * 36.2214f) * uDensity) + (_e199.x * 1.5f));
    let _e205 = angle;
    let _e213 = sceneU.v[3];
    phaseB = (((-(_e205) * 21.11349f) * uDensity) + (_e213.x * 1.5f));
    let _e219 = angle;
    let _e226 = sceneU.v[3];
    phaseC = (((_e219 * 22.3991f) * uDensity) + (_e226.x * 1.1f));
    let _e232 = angle;
    let _e240 = sceneU.v[3];
    phaseD = (((-(_e232) * 18.0234f) * uDensity) + (_e240.x * 1.1f));
    let _e248 = phaseA;
    let _e253 = phaseB;
    strengthA = clamp(((0.75f + (0.15f * sin(_e248))) + (0.2f * cos(_e253))), 0f, 1f);
    let _e263 = phaseC;
    let _e268 = phaseD;
    strengthB = clamp(((0.75f + (0.15f * sin(_e263))) + (0.2f * cos(_e268))), 0f, 1f);
    let _e279 = phaseA;
    let _e285 = phaseB;
    let _e291 = slope;
    widthA = ((abs(((5.4332104f * cos(_e279)) + (4.2226977f * sin(_e285)))) * uDensity) * _e291);
    let _e297 = phaseC;
    let _e303 = phaseD;
    let _e309 = slope;
    widthB = ((abs(((3.359865f * cos(_e297)) + (3.6046798f * sin(_e303)))) * uDensity) * _e309);
    if false {
        let _e320 = sceneU.v[3];
        local = (0.8f + (0.2f * sin((_e320.x * 4.5f))));
    } else {
        local = 1f;
    }
    let _e329 = local;
    pulseA = _e329;
    if false {
        let _e339 = sceneU.v[3];
        local_1 = (0.8f + (0.2f * sin((_e339.x * 3.3f))));
    } else {
        local_1 = 1f;
    }
    let _e348 = local_1;
    pulseB = _e348;
    let _e350 = envelope;
    let _e352 = strengthA;
    let _e353 = widthA;
    let _e354 = shape(_e352, _e353);
    let _e356 = pulseA;
    let _e359 = strengthB;
    let _e360 = widthB;
    let _e361 = shape(_e359, _e360);
    let _e363 = pulseB;
    rayLight = (_e350 * (((0.5f * _e354) * _e356) + ((0.4f * _e361) * _e363)));
    if true {
        {
            let _e374 = dir;
            let _e380 = dir;
            let _e384 = cosAngle;
            around = atan2(((0f * _e374.y) - (1f * _e380.x)), _e384);
            let _e387 = around;
            let _e393 = sceneU.v[3];
            let _e398 = depth;
            let _e404 = sceneU.v[3];
            drift = vec2<f32>(((_e387 * 2.2f) + (_e393.x * 0.035f)), ((_e398 * 2.6f) - (_e404.x * 0.11f)));
            let _e412 = drift;
            let _e417 = valueNoise((_e412 * vec2<f32>(3f, 1f)));
            let _e420 = drift;
            let _e428 = valueNoise(((_e420 * vec2<f32>(7f, 2.3f)) + vec2(4.1f)));
            fog = ((0.65f * _e417) + (0.35f * _e428));
            let _e432 = rayLight;
            let _e436 = fog;
            rayLight = (_e432 * mix(1f, (0.25f + (1.2f * _e436)), uHaze));
        }
    }
    let _e444 = sceneU.v[6];
    if (_e444.z > 0f) {
        {
            let _e451 = sceneU.v[6];
            let _e456 = sceneU.v[4];
            toCursor = (_e451.xy - _e456.xy);
            let _e460 = toCursor;
            cursorDistance = length(_e460);
            let _e463 = delta;
            let _e464 = toCursor;
            let _e466 = cursorDistance;
            let _e467 = cursorDistance;
            along = (dot(_e463, _e464) / max((_e466 * _e467), 0.0001f));
            let _e473 = delta;
            let _e475 = toCursor;
            let _e478 = delta;
            let _e480 = toCursor;
            let _e485 = cursorDistance;
            side = (abs(((_e473.x * _e475.y) - (_e478.y * _e480.x))) / max(_e485, 0.0001f));
            let _e490 = along;
            trail = max((_e490 - 1f), 0f);
            let _e499 = sceneU.v[6];
            let _e501 = along;
            let _e504 = trail;
            let _e506 = cursorDistance;
            width_2 = ((_e499.w * _e501) + ((0.22f * _e504) * _e506));
            let _e512 = along;
            let _e514 = trail;
            behind = (smoothstep(0.97f, 1.25f, _e512) * exp((-(_e514) * 1.1f)));
            let _e522 = width_2;
            let _e525 = width_2;
            let _e528 = side;
            let _e531 = behind;
            shade = ((1f - smoothstep((_e522 * 0.3f), (_e525 * 1.6f), _e528)) * _e531);
            let _e534 = rayLight;
            let _e539 = sceneU.v[6];
            let _e543 = shade;
            rayLight = (_e534 * (1f - ((_e539.z * 0.62f) * _e543)));
        }
    }
    loop {
        let _e551 = i_1;
        if !((_e551 < 4i)) {
            break;
        }
        {
            let _e559 = i_1;
            let _e564 = sceneU.v[(7i + i32(_e559))];
            wave = _e564;
            let _e566 = wave;
            if (_e566.z <= 0f) {
                continue;
            }
            let _e570 = depth;
            let _e571 = wave;
            let _e574 = wave;
            x = ((_e570 - _e571.x) / _e574.y);
            let _e578 = boost;
            let _e579 = wave;
            let _e581 = x;
            let _e583 = x;
            boost = (_e578 + (_e579.z * exp((-(_e581) * _e583))));
        }
        continuing {
            let _e555 = i_1;
            i_1 = (_e555 + 1i);
        }
    }
    let _e588 = rayLight;
    let _e590 = boost;
    let _e593 = glowLight;
    let _e595 = reveal;
    light = (((_e588 * (1f + _e590)) + _e593) * _e595);
    if false {
        {
            let _e601 = coord;
            let _e607 = sceneU.v[3];
            n = fract((sin(dot(((_e601 * 0.02f) + vec2((_e607.x * 0.1f))), vec2<f32>(12.9898f, 78.233f))) * 43758.547f));
            let _e622 = light;
            let _e626 = n;
            light = (_e622 * (1f + (uNoise * _e626)));
        }
    }
    let _e631 = distance_;
    let _e635 = sceneU.v[1];
    let _e641 = sceneU.v[2];
    near = clamp((1.2f - (_e631 / (_e635.y / _e641.x))), 0f, 1f);
    let _e656 = near;
    tint = mix(vec3(0.9f), (vec3<f32>(0.1f, 0.3f, 0.5f) + (_e656 * vec3<f32>(0.8f, 0.6f, 0.5f))), vec3(1f));
    let _e667 = tint;
    gray = dot(_e667, vec3<f32>(0.299f, 0.587f, 0.114f));
    let _e674 = gray;
    let _e676 = tint;
    hue = (max(mix(vec3(_e674), _e676, vec3(1f)), vec3(0f)) * uColor);
    let _e686 = gl_FragCoord_1;
    grain = ((fract((52.982918f * fract(dot(_e686.xy, vec2<f32>(0.06711056f, 0.00583715f))))) - 0.5f) / 255f);
    if false {
        {
            let _e703 = hue;
            let _e704 = light;
            color = (_e703 * _e704);
            let _e707 = color;
            let _e709 = color;
            let _e711 = color;
            energy = max(_e707.x, max(_e709.y, _e711.z));
            let _e718 = hue;
            let _e719 = hue;
            let _e721 = hue;
            let _e723 = hue;
            tone = clamp((vec3(1f) - ((vec3(1f) - (_e718 / vec3(max(max(_e719.x, max(_e721.y, _e723.z)), 0.0001f)))) * 1.8f)), vec3(0f), vec3(1f));
            let _e743 = tone;
            let _e745 = tone;
            let _e748 = tone;
            warm = clamp(((min(_e743.x, _e745.y) - _e748.z) * 2f), 0f, 1f);
            let _e757 = tone;
            let _e760 = warm;
            let _e765 = energy;
            ink = (_e757 * (mix(0.66f, 0.94f, _e760) - (0.1f * smoothstep(0.4f, 1.2f, _e765))));
            let _e775 = energy;
            let _e777 = energy;
            let _e783 = grain;
            density = clamp((((0.82f * (1f - exp(((-1.5f * _e775) * _e777)))) * uOpacity) + _e783), 0f, 1f);
            let _e789 = ink;
            let _e790 = density;
            let _e791 = (_e789 * _e790);
            let _e792 = density;
            fragColor = vec4<f32>(_e791.x, _e791.y, _e791.z, _e792);
            return;
        }
    }
    let _e797 = light;
    if (_e797 < 0.75f) {
        let _e800 = light;
        local_2 = _e800;
    } else {
        let _e804 = light;
        local_2 = (0.75f + (0.25f * (1f - exp((-((_e804 - 0.75f)) / 0.25f)))));
    }
    let _e815 = local_2;
    level = _e815;
    let _e817 = hue;
    let _e819 = hue;
    let _e821 = hue;
    top = max(_e817.x, max(_e819.y, _e821.z));
    let _e826 = hue;
    let _e827 = top;
    let _e831 = level;
    hue = mix(_e826, vec3(_e827), vec3((smoothstep(0.8f, 1f, _e831) * 0.45f)));
    let _e837 = hue;
    let _e838 = level;
    let _e845 = level;
    shown = (clamp((_e837 * _e838), vec3(0f), vec3(1f)) * _e845);
    let _e848 = shown;
    let _e849 = grain;
    let _e853 = level;
    let _e857 = (clamp((_e848 + vec3(_e849)), vec3(0f), vec3(_e853)) * uOpacity);
    let _e858 = level;
    fragColor = vec4<f32>(_e857.x, _e857.y, _e857.z, (_e858 * uOpacity));
    return;
}

fn main_1() {
    var c: vec3<f32>;
    var l: f32;

    run();
    let _e23 = fragColor;
    let _e29 = sceneU.v[0];
    c = clamp((_e23.xyz * (1f + _e29.x)), vec3(0f), vec3(1f));
    let _e39 = c;
    l = dot(_e39, vec3<f32>(0.3f, 0.59f, 0.11f));
    let _e46 = c;
    let _e47 = l;
    let _e48 = l;
    let _e56 = l;
    c = (_e46 * ((_e47 - (max((_e48 - 0.42f), 0f) * 0.62f)) / max(_e56, 0.001f)));
    let _e61 = c;
    let _e62 = fragColor;
    fragColor = vec4<f32>(_e61.x, _e61.y, _e61.z, _e62.w);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e44 = fragColor;
    return FragmentOutput(_e44);
}
