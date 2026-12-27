struct U {
    v: array<vec4<f32>, 12>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uZoom: f32 = 3f;
const uRings: f32 = 5f;
const uColorCount: i32 = 3i;
const uStreakCount: i32 = 2i;
const uColumns: i32 = 1i;
const uWidth: f32 = 0.0004f;
const uTail: f32 = 19f;
const uTwinkle: f32 = 0.3f;
const uHead: f32 = 0.6f;
const uDepth: f32 = 0.5f;
const uMouse: vec4<f32> = vec4<f32>(-1f, 0.59375f, 0f, 0.45f);
const uLens: vec3<f32> = vec3<f32>(-1f, 0.59375f, 0f);
const uLightMode: f32 = 0f;
const uEncode: f32 = 1f;
const CAMERA: vec3<f32> = vec3<f32>(0f, -0.8888889f, -0.2222222f);
const TAU: f32 = 6.2831855f;
const SPACING: f32 = 0.005f;
const REACH: f32 = 0.32f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn outer3_(a: vec3<f32>, b: vec3<f32>) -> mat3x3<f32> {
    var a_1: vec3<f32>;
    var b_1: vec3<f32>;

    a_1 = a;
    b_1 = b;
    let _e22 = a_1;
    let _e23 = b_1;
    let _e25 = (_e22 * _e23.x);
    let _e26 = a_1;
    let _e27 = b_1;
    let _e29 = (_e26 * _e27.y);
    let _e30 = a_1;
    let _e31 = b_1;
    let _e33 = (_e30 * _e31.z);
    return mat3x3<f32>(vec3<f32>(_e25.x, _e25.y, _e25.z), vec3<f32>(_e29.x, _e29.y, _e29.z), vec3<f32>(_e33.x, _e33.y, _e33.z));
}

fn outer3_1(a_2: vec2<f32>, b_2: vec2<f32>) -> mat2x2<f32> {
    var a_3: vec2<f32>;
    var b_3: vec2<f32>;

    a_3 = a_2;
    b_3 = b_2;
    let _e22 = a_3;
    let _e23 = b_3;
    let _e25 = (_e22 * _e23.x);
    let _e26 = a_3;
    let _e27 = b_3;
    let _e29 = (_e26 * _e27.y);
    return mat2x2<f32>(vec2<f32>(_e25.x, _e25.y), vec2<f32>(_e29.x, _e29.y));
}

fn scramble(x: u32) -> u32 {
    var x_1: u32;

    x_1 = x;
    let _e24 = x_1;
    let _e25 = x_1;
    x_1 = (_e24 ^ (_e25 >> 16u));
    let _e30 = x_1;
    x_1 = (_e30 * 2146121005u);
    let _e33 = x_1;
    let _e34 = x_1;
    x_1 = (_e33 ^ (_e34 >> 15u));
    let _e39 = x_1;
    x_1 = (_e39 * 2221713035u);
    let _e42 = x_1;
    let _e43 = x_1;
    x_1 = (_e42 ^ (_e43 >> 16u));
    let _e48 = x_1;
    return _e48;
}

fn unit(x_2: u32) -> f32 {
    var x_3: u32;

    x_3 = x_2;
    let _e24 = x_3;
    return (f32((_e24 & 65535u)) / 65535f);
}

fn stroke(d: f32, w: f32) -> f32 {
    var d_1: f32;
    var w_1: f32;
    var s: f32;

    d_1 = d;
    w_1 = w;
    let _e27 = w_1;
    s = max((0.75f * _e27), 0.55f);
    let _e33 = w_1;
    let _e35 = s;
    let _e39 = d_1;
    let _e41 = d_1;
    let _e43 = s;
    let _e44 = s;
    return (((0.75f * _e33) / _e35) * exp((((-0.5f * _e39) * _e41) / (_e43 * _e44))));
}

fn orb(d_2: f32, r: f32) -> f32 {
    var d_3: f32;
    var r_1: f32;
    var s_1: f32;
    var e: f32;

    d_3 = d_2;
    r_1 = r;
    let _e27 = r_1;
    s_1 = max((0.6f * _e27), 0.7f);
    let _e33 = r_1;
    let _e35 = s_1;
    e = ((0.6f * _e33) / _e35);
    let _e38 = e;
    let _e39 = e;
    let _e43 = d_3;
    let _e45 = d_3;
    let _e47 = s_1;
    let _e48 = s_1;
    return ((_e38 * _e39) * exp((((-0.5f * _e43) * _e45) / (_e47 * _e48))));
}

fn main_1() {
    var frag: vec2<f32>;
    var screen: vec2<f32>;
    var p: vec2<f32>;
    var warp: mat2x2<f32> = mat2x2<f32>(vec2<f32>(1f, 0f), vec2<f32>(0f, 1f));
    var o: vec2<f32>;
    var e_1: f32;
    var dir: vec3<f32>;
    var exits: vec3<f32>;
    var u: f32;
    var i: i32 = 0i;
    var h: vec3<f32>;
    var h2_: vec3<f32>;
    var hit: vec3<f32>;
    var normal: vec3<f32>;
    var facing: f32;
    var stepX: vec3<f32>;
    var stepY: vec3<f32>;
    var ring: f32;
    var theta: f32;
    var jacobian: mat2x2<f32>;
    var gradX: vec2<f32>;
    var gradTheta: vec2<f32>;
    var scale: f32;
    var det: f32;
    var along: f32;
    var skew: f32;
    var spacing: f32;
    var detail: f32;
    var halfWidth: f32;
    var headRadius: f32;
    var headReach: f32;
    var local: f32;
    var edge: f32;
    var period: f32 = 1.2566371f;
    var fog: f32;
    var boost: f32 = 1f;
    var m: vec2<f32>;
    var count: i32 = 3i;
    var total: vec3<f32> = vec3(0f);
    var layer: i32 = 0i;
    var x_4: f32;
    var nearest: f32;
    var local_1: f32;
    var side: f32;
    var k: i32;
    var column: f32;
    var across: f32;
    var seed: u32;
    var next: u32;
    var hue: f32;
    var delta: f32;
    var ahead: f32;
    var behind: f32;
    var fall: f32;
    var reach: f32;
    var local_2: f32;
    var trail: f32;
    var glint: f32;
    var weight: f32;
    var color: vec3<f32>;
    var hot: vec3<f32>;

    let _e23 = gl_FragCoord_1;
    frag = _e23.xy;
    let _e27 = frag;
    let _e32 = sceneU.v[1];
    let _e38 = sceneU.v[1];
    screen = (((2f * _e27) - _e32.xy) / vec2(_e38.x));
    let _e44 = screen;
    p = _e44;
    if false {
        {
            let _e58 = p;
            o = (_e58 - vec2<f32>(-1f, 0.59375f));
            let _e70 = o;
            let _e71 = o;
            e_1 = (0f * exp((-(dot(_e70, _e71)) / 0.1024f)));
            let _e81 = p;
            let _e82 = o;
            let _e83 = e_1;
            p = (_e81 - (_e82 * _e83));
            let _e87 = e_1;
            let _e88 = (1f - _e87);
            let _e93 = o;
            let _e94 = o;
            let _e95 = outer3_1(_e93, _e94);
            let _e97 = e_1;
            warp = (mat2x2<f32>(vec2<f32>(_e88, 0f), vec2<f32>(0f, _e88)) + (_e95 * ((2f * _e97) / 0.1024f)));
        }
    }
    let _e105 = p;
    dir = vec3<f32>(_e105.x, _e105.y, uZoom);
    let _e111 = dir;
    let _e116 = dir;
    exits = ((vec3(1f) - (CAMERA * sign(_e111))) / max(abs(_e116), vec3(0.000001f)));
    let _e123 = exits;
    let _e125 = exits;
    let _e127 = exits;
    u = min(_e123.x, min(_e125.y, _e127.z));
    loop {
        let _e134 = i;
        if !((_e134 < 5i)) {
            break;
        }
        {
            let _e141 = u;
            let _e142 = dir;
            h = (CAMERA + (_e141 * _e142));
            let _e146 = h;
            let _e147 = h;
            h2_ = (_e146 * _e147);
            let _e150 = u;
            let _e151 = h2_;
            let _e152 = h2_;
            let _e157 = dir;
            let _e158 = h2_;
            let _e159 = h;
            u = (_e150 - ((dot(_e151, _e152) - 1f) / (4f * dot(_e157, (_e158 * _e159)))));
        }
        continuing {
            let _e138 = i;
            i = (_e138 + 1i);
        }
    }
    let _e165 = u;
    let _e166 = dir;
    hit = (CAMERA + (_e165 * _e166));
    let _e170 = hit;
    let _e171 = hit;
    let _e173 = hit;
    normal = ((_e170 * _e171) * _e173);
    let _e176 = normal;
    let _e177 = dir;
    facing = dot(_e176, _e177);
    let _e180 = u;
    let _e185 = dir;
    let _e186 = normal;
    let _e188 = facing;
    stepX = (_e180 * (vec3<f32>(1f, 0f, 0f) - (_e185 * (_e186.x / _e188))));
    let _e194 = u;
    let _e199 = dir;
    let _e200 = normal;
    let _e202 = facing;
    stepY = (_e194 * (vec3<f32>(0f, 1f, 0f) - (_e199 * (_e200.y / _e202))));
    let _e208 = hit;
    let _e210 = hit;
    let _e213 = hit;
    let _e215 = hit;
    ring = ((_e208.y * _e210.y) + (_e213.z * _e215.z));
    let _e220 = hit;
    let _e222 = hit;
    theta = atan2(_e220.z, _e222.y);
    let _e226 = stepX;
    let _e228 = hit;
    let _e230 = stepX;
    let _e233 = hit;
    let _e235 = stepX;
    let _e239 = ring;
    let _e241 = stepY;
    let _e243 = hit;
    let _e245 = stepY;
    let _e248 = hit;
    let _e250 = stepY;
    let _e254 = ring;
    let _e259 = warp;
    let _e265 = sceneU.v[1];
    jacobian = ((mat2x2<f32>(vec2<f32>(_e226.x, (((_e228.y * _e230.z) - (_e233.z * _e235.y)) / _e239)), vec2<f32>(_e241.x, (((_e243.y * _e245.z) - (_e248.z * _e250.y)) / _e254))) * _e259) * (2f / _e265.x));
    let _e275 = jacobian[0][0];
    let _e280 = jacobian[1][0];
    gradX = vec2<f32>(_e275, _e280);
    let _e287 = jacobian[0][1];
    let _e292 = jacobian[1][1];
    gradTheta = vec2<f32>(_e287, _e292);
    let _e295 = gradX;
    scale = max(length(_e295), 0.00000001f);
    let _e300 = gradX;
    let _e302 = gradTheta;
    let _e305 = gradX;
    let _e307 = gradTheta;
    det = max(abs(((_e300.x * _e302.y) - (_e305.y * _e307.x))), 0.000000000001f);
    let _e315 = scale;
    let _e316 = det;
    along = (_e315 / _e316);
    let _e319 = gradX;
    let _e320 = gradTheta;
    let _e322 = det;
    skew = (dot(_e319, _e320) / _e322);
    let _e325 = scale;
    spacing = (SPACING / _e325);
    let _e330 = spacing;
    detail = smoothstep(1.6f, 3.2f, _e330);
    let _e333 = detail;
    if (_e333 <= 0f) {
        {
            fragColor = vec4<f32>(0f, 0f, 0f, 1f);
            return;
        }
    }
    let _e341 = scale;
    let _e344 = spacing;
    halfWidth = min((uWidth / _e341), (0.2f * _e344));
    let _e351 = scale;
    let _e354 = spacing;
    headRadius = min((0.0008f / _e351), (0.35f * _e354));
    let _e360 = headRadius;
    headReach = (4f * max((0.6f * _e360), 0.7f));
    if false {
        local = 1f;
    } else {
        local = 0.5f;
    }
    let _e372 = local;
    edge = _e372;
    let _e378 = u;
    let _e379 = dir;
    fog = exp(((-(max(((_e378 * length(_e379)) - 0.6f), 0f)) * 1.6f) * uDepth));
    if false {
        {
            let _e401 = screen;
            m = (_e401 - vec2<f32>(-1f, 0.59375f));
            let _e410 = boost;
            let _e418 = m;
            let _e419 = m;
            boost = (_e410 + (0f * exp((-(dot(_e418, _e419)) / 0.20249999f))));
        }
    }
    loop {
        let _e448 = layer;
        if !((_e448 < 16i)) {
            break;
        }
        {
            let _e455 = layer;
            if (_e455 >= uStreakCount) {
                break;
            }
            let _e457 = hit;
            let _e459 = layer;
            x_4 = (_e457.x + ((f32(_e459) * SPACING) / 8f));
            let _e466 = x_4;
            nearest = floor(((_e466 / SPACING) + 0.5f));
            let _e472 = x_4;
            let _e473 = nearest;
            if (_e472 >= (_e473 * SPACING)) {
                local_1 = 1f;
            } else {
                local_1 = -1f;
            }
            let _e480 = local_1;
            side = _e480;
            k = 0i;
            loop {
                let _e484 = k;
                if !((_e484 < 2i)) {
                    break;
                }
                {
                    let _e491 = k;
                    if (_e491 >= uColumns) {
                        break;
                    }
                    let _e493 = nearest;
                    let _e494 = side;
                    let _e495 = k;
                    column = (_e493 + (_e494 * f32(_e495)));
                    let _e500 = x_4;
                    let _e501 = column;
                    let _e504 = scale;
                    across = ((_e500 - (_e501 * SPACING)) / _e504);
                    let _e507 = column;
                    let _e512 = layer;
                    let _e517 = scramble((u32((i32(_e507) + 65536i)) + (u32(_e512) * 2654435769u)));
                    seed = _e517;
                    let _e519 = seed;
                    let _e520 = scramble(_e519);
                    next = _e520;
                    let _e522 = seed;
                    let _e526 = unit((_e522 >> 16u));
                    hue = _e526;
                    let _e528 = theta;
                    let _e532 = sceneU.v[2];
                    let _e535 = seed;
                    let _e536 = unit(_e535);
                    let _e545 = next;
                    let _e546 = unit(_e545);
                    let _e547 = period;
                    delta = ((_e528 - (_e532.x * (1f + (floor((_e536 * 16f)) / 16f)))) - (_e546 * _e547));
                    let _e551 = delta;
                    let _e552 = period;
                    let _e553 = delta;
                    let _e554 = period;
                    delta = (_e551 - (_e552 * floor(((_e553 / _e554) + 0.5f))));
                    let _e561 = delta;
                    let _e562 = along;
                    let _e564 = across;
                    let _e565 = skew;
                    ahead = ((_e561 * _e562) - (_e564 * _e565));
                    let _e569 = ahead;
                    let _e571 = headReach;
                    let _e573 = delta;
                    let _e576 = delta;
                    if ((abs(_e569) > _e571) && ((_e573 > 0f) || ((-(_e576) * uTail) > 3.2f))) {
                        continue;
                    }
                    let _e583 = delta;
                    behind = max(-(_e583), 0f);
                    let _e590 = behind;
                    let _e596 = behind;
                    let _e598 = period;
                    fall = (exp((-19f * _e590)) * (1f - smoothstep(0.5f, 0.95f, (_e596 / (0.5f * _e598)))));
                    let _e605 = fall;
                    let _e609 = behind;
                    fall = (_e605 * (1f - smoothstep(1.2f, 3.2f, (uTail * _e609))));
                    let _e614 = across;
                    let _e615 = ahead;
                    reach = length(vec2<f32>(_e614, _e615));
                    let _e619 = ahead;
                    if (_e619 > 0f) {
                        let _e622 = reach;
                        local_2 = _e622;
                    } else {
                        let _e623 = across;
                        local_2 = abs(_e623);
                    }
                    let _e626 = local_2;
                    let _e627 = halfWidth;
                    let _e630 = fall;
                    let _e633 = stroke(_e626, (_e627 * mix(0.4f, 1f, _e630)));
                    let _e634 = fall;
                    trail = (_e633 * _e634);
                    let _e637 = reach;
                    let _e638 = headRadius;
                    let _e639 = orb(_e637, _e638);
                    glint = (_e639 * mix(3f, 1.8f, uLightMode));
                    let _e651 = sceneU.v[3];
                    let _e654 = hue;
                    weight = mix(1.5f, (1f + sin(((_e651.x + (7f * _e654)) + 4f))), uTwinkle);
                    let _e663 = weight;
                    let _e666 = edge;
                    let _e668 = edge;
                    let _e669 = across;
                    let _e671 = spacing;
                    weight = (_e663 * (1f - smoothstep((0.72f * _e666), _e668, (abs(_e669) / _e671))));
                    let _e677 = hue;
                    let _e678 = count;
                    let _e682 = count;
                    let _e690 = sceneU.v[(4i + i32(min(i32((_e677 * f32(_e678))), (_e682 - 1i))))];
                    color = _e690.xyz;
                    let _e693 = color;
                    hot = mix(_e693, vec3(1f), vec3(0.6f));
                    let _e704 = total;
                    let _e705 = trail;
                    let _e706 = color;
                    let _e708 = glint;
                    let _e709 = hot;
                    let _e712 = weight;
                    total = (_e704 + (((_e705 * _e706) + (_e708 * _e709)) * _e712));
                }
                continuing {
                    let _e488 = k;
                    k = (_e488 + 1i);
                }
            }
        }
        continuing {
            let _e452 = layer;
            layer = (_e452 + 1i);
        }
    }
    let _e715 = total;
    let _e716 = fog;
    let _e718 = boost;
    let _e720 = detail;
    let _e722 = ((((_e715 * _e716) * _e718) * _e720) * uEncode);
    fragColor = vec4<f32>(_e722.x, _e722.y, _e722.z, 1f);
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e44 = fragColor;
    return FragmentOutput(_e44);
}
