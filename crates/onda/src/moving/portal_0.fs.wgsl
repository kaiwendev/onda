struct U {
    v: array<vec4<f32>, 5>,
}

struct FragmentOutput {
    @location(0) fragColor: vec4<f32>,
}

const uPillarRot: vec2<f32> = vec2<f32>(0.9063078f, 0.42261827f);
const uWave: vec2<f32> = vec2<f32>(0.38941833f, 0.921061f);
const uShift: f32 = 0f;
const uPillarWidth: f32 = 3f;
const uPillarHeight: f32 = 0.4f;
const uDetail: i32 = 4i;
const uTopColor: vec3<f32> = vec3<f32>(0.32156864f, 0.15294118f, 1f);
const uBottomColor: vec3<f32> = vec3<f32>(1f, 0.62352943f, 0.9882353f);
const uGlowAmount: f32 = 0.002f;
const uWidthNorm: f32 = 1f;

@group(0) @binding(0) 
var<uniform> sceneU: U;
var<private> fragColor: vec4<f32>;
var<private> gl_FragCoord_1: vec4<f32>;

fn main_1() {
    var vUv: vec2<f32>;
    var uv: vec2<f32>;
    var ro: vec3<f32> = vec3<f32>(0f, 0f, -10f);
    var rd: vec3<f32>;
    var origin: vec3<f32>;
    var dir: vec3<f32>;
    var glow: f32 = 0f;
    var lift: f32 = 0f;
    var t: f32 = 0.1f;
    var i: i32 = 0i;
    var p: vec3<f32>;
    var q: vec3<f32>;
    var freq: f32;
    var amp: f32;
    var j: i32;
    var d: f32;
    var bound: f32;
    var h: f32;
    var weight: f32;
    var col: vec3<f32>;
    var peak: f32;

    let _e15 = gl_FragCoord_1;
    let _e20 = sceneU.v[3];
    vUv = (_e15.xy / _e20.xy);
    let _e24 = vUv;
    let _e33 = sceneU.v[2];
    let _e39 = sceneU.v[2];
    uv = (((_e24 * 2f) - vec2(1f)) * vec2<f32>((_e33.x / _e39.y), 1f));
    let _e48 = uv;
    uv.x = (_e48.x - uShift);
    let _e54 = uv;
    let _e60 = uv;
    let _e67 = uv;
    let _e73 = uv;
    uv = vec2<f32>(((0.9063078f * _e54.x) - (0.42261827f * _e60.y)), ((0.42261827f * _e67.x) + (0.9063078f * _e73.y)));
    let _e84 = uv;
    rd = normalize(vec3<f32>(_e84.x, _e84.y, 1f));
    let _e94 = sceneU.v[4];
    let _e97 = ro;
    let _e103 = sceneU.v[4];
    let _e106 = ro;
    let _e110 = ro;
    let _e115 = sceneU.v[4];
    let _e118 = ro;
    let _e124 = sceneU.v[4];
    let _e127 = ro;
    origin = vec3<f32>(((_e94.x * _e97.x) - (_e103.y * _e106.z)), _e110.y, ((_e115.y * _e118.x) + (_e124.x * _e127.z)));
    let _e136 = sceneU.v[4];
    let _e139 = rd;
    let _e145 = sceneU.v[4];
    let _e148 = rd;
    let _e152 = rd;
    let _e157 = sceneU.v[4];
    let _e160 = rd;
    let _e166 = sceneU.v[4];
    let _e169 = rd;
    dir = vec3<f32>(((_e136.x * _e139.x) - (_e145.y * _e148.z)), _e152.y, ((_e157.y * _e160.x) + (_e166.x * _e169.z)));
    loop {
        let _e183 = i;
        if !((_e183 < 80i)) {
            break;
        }
        {
            let _e190 = origin;
            let _e191 = dir;
            let _e192 = t;
            p = (_e190 + (_e191 * _e192));
            let _e196 = p;
            q = _e196;
            let _e199 = p;
            let _e205 = sceneU.v[1];
            q.y = ((_e199.y * uPillarHeight) + _e205.x);
            freq = 1f;
            amp = 1f;
            j = 0i;
            loop {
                let _e214 = j;
                if !((_e214 < 6i)) {
                    break;
                }
                {
                    let _e221 = j;
                    if (_e221 >= uDetail) {
                        break;
                    }
                    let _e223 = q;
                    let _e228 = q;
                    let _e234 = q;
                    let _e241 = q;
                    let _e247 = q;
                    let _e251 = vec2<f32>(((0.921061f * _e228.x) - (0.38941833f * _e234.z)), ((0.38941833f * _e241.x) + (0.921061f * _e247.z)));
                    q.x = _e251.x;
                    q.z = _e251.y;
                    let _e256 = q;
                    let _e257 = q;
                    let _e259 = freq;
                    let _e264 = sceneU.v[1];
                    let _e266 = j;
                    let _e274 = amp;
                    q = (_e256 + (cos(((_e257.zxy * _e259) - vec3(((_e264.x * f32(_e266)) * 2f)))) * _e274));
                    let _e277 = freq;
                    freq = (_e277 * 2f);
                    let _e280 = amp;
                    amp = (_e280 * 0.5f);
                }
                continuing {
                    let _e218 = j;
                    j = (_e218 + 1i);
                }
            }
            let _e283 = q;
            d = (length(cos(_e283.xz)) - 0.2f);
            let _e290 = p;
            bound = (length(_e290.xz) - uPillarWidth);
            let _e296 = d;
            let _e297 = bound;
            h = max((4f - abs((_e296 - _e297))), 0f);
            let _e304 = d;
            let _e305 = bound;
            let _e307 = h;
            let _e308 = h;
            d = (max(_e304, _e305) + ((_e307 * _e308) * 0.015625f));
            let _e313 = d;
            d = ((abs(_e313) * 0.15f) + 0.01f);
            let _e320 = d;
            weight = (1f / _e320);
            let _e323 = glow;
            let _e324 = weight;
            glow = (_e323 + _e324);
            let _e326 = lift;
            let _e328 = p;
            let _e336 = weight;
            lift = (_e326 + (clamp(((15f - _e328.y) / 30f), 0f, 1f) * _e336));
            let _e339 = t;
            let _e340 = d;
            t = (_e339 + _e340);
            let _e342 = t;
            if (_e342 > 50f) {
                break;
            }
        }
        continuing {
            let _e187 = i;
            i = (_e187 + 1i);
        }
    }
    let _e345 = glow;
    let _e361 = lift;
    col = tanh(((((uBottomColor * _e345) + (vec3<f32>(-0.6784314f, -0.47058827f, 0.011764705f) * _e361)) * uGlowAmount) / vec3(1f)));
    let _e370 = col;
    let _e372 = col;
    let _e374 = col;
    peak = max(_e370.x, max(_e372.y, _e374.z));
    let _e379 = col;
    let _e382 = peak;
    fragColor = vec4<f32>(_e379.x, _e379.y, _e379.z, smoothstep(0.62f, 1f, _e382));
    return;
}

@fragment 
fn main(@builtin(position) gl_FragCoord: vec4<f32>) -> FragmentOutput {
    gl_FragCoord_1 = gl_FragCoord;
    main_1();
    let _e28 = fragColor;
    return FragmentOutput(_e28);
}
