//! The sound of the song as bars or a wave along the bottom of the big player, in the colors of the
//! cover.
use super::*;
use onda_player::Spectrum;

const BANDS: usize = 56;
/// From the lowest to the highest band, in Hz.
const RANGE: (f32, f32) = (38., 14_000.);
/// How often the sound is measured. What is drawn follows in between.
const SAMPLE: f64 = 1. / 30.;
/// The most a quiet song is lifted by. More would make noise dance.
const LIFT: f32 = 0.3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Style {
    Off,
    #[default]
    Bars,
    Wave,
    /// Rays around the cover.
    Halo,
    /// Curtains of light over the whole window.
    Aurora,
}
impl Style {
    fn next(self) -> Self {
        match self {
            Self::Off => Self::Bars,
            Self::Bars => Self::Wave,
            Self::Wave => Self::Halo,
            Self::Halo => Self::Aurora,
            Self::Aurora => Self::Off,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Off => "Visualizer: off",
            Self::Bars => "Visualizer: bars",
            Self::Wave => "Visualizer: wave",
            Self::Halo => "Visualizer: halo",
            Self::Aurora => "Visualizer: northern lights",
        }
    }
}

#[derive(Default)]
pub struct Visualizer {
    spectrum: Option<Spectrum>,
    levels: Vec<f32>,
    shown: Vec<f32>,
    /// The loudest band of the last seconds, which quiet songs are lifted by.
    peak: f32,
    sampled: f64,
    at: f64,
    colors: Option<[Color; 2]>,
}
#[cfg(feature = "lab")]
impl Visualizer {
    /// Shows a made-up sound with all tones, and listens to nothing else.
    pub fn pretend(&mut self) {
        self.levels = (0..BANDS).map(|n| {
            let x = n as f32 / BANDS as f32;
            0.86 - 0.3 * x + 0.12 * (x * 23.).sin() + 0.08 * (x * 61.).cos()
        }).collect();
        self.sampled = f64::MAX
    }
}
impl Visualizer {
    /// Lets what is drawn follow the sound, or sink without one. Returns whether anything is left
    /// to see.
    fn follow(&mut self, live: bool, dt: f32) -> bool {
        self.levels.resize(BANDS, 0.);
        self.shown.resize(BANDS, 0.);
        if !live {
            self.levels.fill(0.)
        }
        let now = self.levels.iter().copied().fold(0., f32::max);
        if live && now > 0. {
            // Up at once, down over some ten seconds, so that a quiet part still looks quiet.
            self.peak = if now > self.peak { now } else { self.peak + (now - self.peak) * (1. - (-dt * 0.12).exp()) }
        }
        let lift = (0.9 - self.peak).clamp(0., LIFT);
        let step = 1. - (-dt * if live { 24. } else { 7. }).exp();
        let mut top = 0f32;
        for (n, (shown, level)) in self.shown.iter_mut().zip(&self.levels).enumerate() {
            *shown += (height(if *level > 0. { *level + lift } else { 0. }, n as f32 / (BANDS - 1) as f32) - *shown) * step;
            top = top.max(*shown)
        }
        top > 0.004
    }
    /// The height at `x` from 0 to 1, along a smooth line through all bands.
    fn wave(&self, x: f32) -> f32 {
        let at = x.clamp(0., 1.) * (BANDS - 1) as f32;
        let n = at as usize;
        let near = |by: isize| self.shown[n.saturating_add_signed(by).min(BANDS - 1)];
        let (a, b, c, d, t) = (near(-1), near(0), near(1), near(2), at - n as f32);
        // Weights of a cubic B-spline. It rounds the peaks off instead of shooting past them.
        let u = 1. - t;
        (a * u * u * u + b * (3. * t * t * t - 6. * t * t + 4.) + c * (3. * u * u * u - 6. * u * u + 4.) + d * t * t * t) / 6.
    }
}
/// How high a band of this level stands. `x` is its place from low to high: high tones carry less
/// power, so they get some help.
fn height(level: f32, x: f32) -> f32 {
    if level <= 0. {
        return 0.;
    }
    ((level + 0.2 * x - 0.38) / 0.58).clamp(0., 1.).powf(1.4)
}
/// The point `part` of the way around a rectangle with round corners, from the middle of its lower
/// edge to the right, and the direction out of it.
fn around(a: Rect, corner: f32, part: f32) -> (Vec2, Vec2) {
    let r = corner.min(a.width() * 0.5).min(a.height() * 0.5);
    let (w, h, bow) = (a.width() - 2. * r, a.height() - 2. * r, std::f32::consts::FRAC_PI_2 * r);
    let mut at = part.rem_euclid(1.) * 2. * (w + h + 2. * bow);
    // Half of the lower edge, then three times a corner and an edge, and the rest of it.
    let c = a.center();
    let sides = [(vec2(0., 1.), vec2(1., 0.), w), (vec2(1., 0.), vec2(0., -1.), h), (vec2(0., -1.), vec2(-1., 0.), w), (vec2(-1., 0.), vec2(0., 1.), h)];
    let half = vec2(w * 0.5, h * 0.5);
    at += w * 0.5;
    for n in 0..5 {
        let (out, along, long) = sides[n % 4];
        let middle = c + vec2(out.x * (half.x + r), out.y * (half.y + r));
        if at <= long {
            return (middle + along * (at - long * 0.5), out);
        }
        at -= long;
        if at <= bow {
            let turn = at / r.max(0.001);
            let dir = out * turn.cos() + along * turn.sin();
            let corner = c + vec2((out.x + along.x) * half.x, (out.y + along.y) * half.y);
            return (corner + dir * r, dir);
        }
        at -= bow;
    }
    (c, vec2(0., 1.))
}
fn edges() -> [f32; BANDS + 1] {
    std::array::from_fn(|n| RANGE.0 * (RANGE.1 / RANGE.0).powf(n as f32 / BANDS as f32))
}

impl Desk {
    /// Draws it behind the big player, which is as far open as `t` says. `dim` steps back for lyrics.
    pub fn visualizer(&mut self, ctx: &mut Context, t: f32, dim: f32) {
        // It is nothing but motion.
        if self.extra.visualizer == Style::Off || ctx.theme.reduce_motion {
            return;
        }
        // Another device tells how far it is, but not how it sounds.
        let live = self.audio.is_playing() && self.remote_target().is_none();
        let to = self.visualizer_colors();
        let v = &mut self.v.visualizer;
        let dt = (ctx.time - v.at).clamp(0., 0.1) as f32;
        v.at = ctx.time;
        if live && ctx.time - v.sampled >= SAMPLE * 0.9 {
            v.sampled = ctx.time;
            v.levels.resize(BANDS, 0.);
            v.spectrum.get_or_insert_default().read(self.player.equalizer(), &edges(), &mut v.levels)
        }
        let colors = v.colors.get_or_insert(to);
        for (c, to) in colors.iter_mut().zip(to) {
            *c = c.lerp(to, 1. - (-3. * dt).exp())
        }
        let [low, high] = *colors;
        let some = v.follow(live, dt);
        if live || some {
            let pause = if ctx.quality == Quality::Low { 1. / 15. } else { 1. / 60. };
            ctx.request_repaint_after(Duration::from_secs_f64(pause))
        }
        if !some {
            return;
        }
        let (s, ppp) = (ctx.screen, ctx.pixels_per_point);
        let tall = (s.height() * 0.34).min(340.);
        let alpha = t * dim;
        let whole = |v: f32| (v * ppp).round() / ppp;
        let now = ctx.time;
        let mut p = ctx.background();
        if self.extra.visualizer == Style::Halo {
            // The lowest tones are below the cover, the highest above it, the same on both sides.
            let Some((a, corner, _)) = self.v.sleeve.place.filter(|(.., at)| now - at < 0.2) else { return };
            const RAYS: usize = 144;
            let reach = a.width() * 0.15;
            let gap = 7.;
            let a = a.expand(gap);
            let width = (a.width() * 0.0085).clamp(1.6, 4.5);
            for n in 0..RAYS {
                let part = (n as f32 + 0.5) / RAYS as f32;
                let x = 1. - (part * 2. - 1.).abs();
                let level = v.wave(x);
                let (from, out) = around(a, corner + gap, part);
                let color = low.lerp(high, x).lerp(WHITE, 0.12 * level);
                let to = from + out * (2. + level * reach);
                p.line(from, to, width * 2.6, color.fade(0.13 * t * level));
                p.line(from, to, width, color.fade((0.3 + 0.6 * level) * t))
            }
        } else if self.extra.visualizer == Style::Aurora {
            let step = whole(3.).max(1. / ppp);
            let count = (s.width() / step).ceil() as usize;
            let time = now as f32;
            for (layer, (up, tall, speed)) in [(0.3f32, 0.46f32, 0.11f32), (0.42, 0.38, -0.16), (0.55, 0.3, 0.23)].into_iter().enumerate() {
                let own = layer as f32 * 2.1;
                for n in 0..count {
                    let x = n as f32 / count as f32;
                    // Each curtain hears other tones, and folds as it drifts.
                    let level = v.wave((x * 0.5 + layer as f32 * 0.22 + 0.06 * (time * speed * 2. + own).sin()).clamp(0., 1.));
                    let fold = (x * 7. + time * speed * 4. + own).sin() * 0.5 + (x * 17. - time * speed * 6. + own).sin() * 0.25;
                    let light = (0.35 + 0.65 * (0.5 + 0.5 * (x * 31. + fold * 5. + time * speed * 5.).sin())) * (0.25 + level);
                    let foot = s.top() + s.height() * (up + 0.07 * fold);
                    let high_up = s.height() * tall * (0.35 + 0.75 * level);
                    let color = low.lerp(high, 0.5 + 0.5 * (x * 5. + own + 0.7 * fold).sin());
                    let left = s.left() + n as f32 * step;
                    p.gradient(rect(left, foot - high_up, step, high_up), 0., color.fade(0.), color.fade(0.3 * light * alpha), vec2(0., 1.));
                    p.gradient(rect(left, foot, step, s.height() * 0.05), 0., color.fade(0.3 * light * alpha), color.fade(0.), vec2(0., 1.))
                }
            }
        } else if self.extra.visualizer == Style::Bars {
            let pitch = s.width() / BANDS as f32;
            let w = whole((pitch * 0.62).min(26.));
            for (n, level) in v.shown.iter().enumerate() {
                let h = level * tall;
                if h < 1. {
                    continue;
                }
                let color = low.lerp(high, n as f32 / (BANDS - 1) as f32);
                let x = whole(s.left() + (n as f32 + 0.5) * pitch - w * 0.5);
                // The lower end is out of sight, so only the upper one is round.
                let bar = rect(x, s.bottom() - h, w, h + w);
                p.gradient(bar, w * 0.5, color.fade(0.78 * alpha), color.fade(0.16 * alpha), vec2(0., 1.))
            }
        } else {
            // Columns on whole pixels, or their soft edges would show as stripes. The line on top is
            // made of them too: pieces of a line would overlap at their ends and show as beads.
            let step = whole(2.).max(1. / ppp);
            let count = (s.width() / step).ceil() as usize;
            let top = |n: usize| s.bottom() - 2. - v.wave(n as f32 / count as f32) * tall;
            for n in 0..count {
                let (from, to) = (top(n), top(n + 1));
                let (x, y, color) = (s.left() + n as f32 * step, from.min(to), low.lerp(high, n as f32 / count as f32));
                p.gradient(rect(x, whole(y), step, s.bottom() - whole(y)), 0., color.fade(0.46 * alpha), color.fade(0.05 * alpha), vec2(0., 1.));
                p.fill(rect(x, y - 1., step, (from - to).abs() + 2.), 0., color.lerp(WHITE, 0.25).fade(0.8 * alpha))
            }
        }
    }
    /// Two colors of the cover, light enough to stand out from the background it gives.
    pub fn visualizer_colors(&self) -> [Color; 2] {
        self.v.song_colors.unwrap_or_else(|| self.song_colors())
    }
    /// The same without the way there.
    pub fn song_colors(&self) -> [Color; 2] {
        let song = self.audio.now_playing.as_ref();
        let tones = song.and_then(|t| self.art.tones_of(&t.art)).filter(|_| !css::spotify());
        let [a, b, c, _] = tones.unwrap_or_else(|| {
            living::relatives(song.and_then(|t| t.color.or_else(|| self.art.color(&t.art))).map_or(accent_color(), glow_color))
        });
        // The two that differ most, so that the colors change from one end to the other.
        let far = |x: Color, y: Color| (x.r - y.r).abs() + (x.g - y.g).abs() + (x.b - y.b).abs();
        let pair = if far(a, b) >= far(a, c) { [a, b] } else { [a, c] };
        pair.map(|c| {
            let (hue, sat, value) = c.to_hsv();
            Color::from_hsv(hue, sat * 0.9, value.max(0.92))
        })
    }
    /// The button that goes from one look to the next.
    pub fn visualizer_button(&mut self, ui: &mut Ui, a: Rect) {
        let now = self.extra.visualizer;
        let label = if self.remote_target().is_some() { tr("Play on Onda to see the spectrum") } else { tr(now.label()) };
        if icon(ui, "stage-visualizer", a, Icon::Wave, label, now != Style::Off) {
            self.extra.visualizer = now.next();
            self.save()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_rises_with_the_sound_and_sinks_without() {
        let mut v = Visualizer { levels: vec![0.9; BANDS], ..Default::default() };
        for _ in 0..30 {
            assert!(v.follow(true, 1. / 60.))
        }
        assert!(v.shown.iter().all(|h| (0.5..=1.).contains(h)));
        assert!((0..=100).all(|n| (0.5..=1.001).contains(&v.wave(n as f32 / 100.))));
        let frames = (0..600).take_while(|_| v.follow(false, 1. / 60.)).count();
        assert!((10..200).contains(&frames), "{frames}: it comes to rest, and then nothing is drawn again");
    }
    #[test]
    fn quiet_songs_move_too() {
        let rise = |level| {
            let mut v = Visualizer { levels: vec![level; BANDS], ..Default::default() };
            for _ in 0..60 {
                v.follow(true, 1. / 60.);
            }
            v.shown[0]
        };
        assert!(rise(0.6) > 0.6 && (rise(0.6) - rise(0.85)).abs() < 0.1);
        assert!(rise(0.07) == 0., "the noise of a silent recording stays down");
    }
    #[test]
    fn quiet_noise_stays_down() {
        assert_eq!(height(0., 1.), 0.);
        assert_eq!(height(0.15, 0.5), 0.);
        assert!(height(0.7, 0.) > 0.3 && height(1., 0.) == 1.);
    }
    #[test]
    fn rays_stand_on_the_edge_of_the_cover() {
        let a = rect(10., 20., 200., 200.);
        for corner in [0., 24., 100.] {
            for n in 0..200 {
                let (p, out) = around(a, corner, n as f32 / 200.);
                assert!(a.expand(0.01).contains(p), "{corner} {n}: {p:?}");
                assert!((out.length() - 1.).abs() < 0.001 && !a.contains(p + out * 60.) || corner == 0. || corner == 24.);
                if corner == 100. {
                    assert!(((p - a.center()).length() - 100.).abs() < 0.01, "a record is a circle")
                }
            }
            let (low, high) = (around(a, corner, 0.).0, around(a, corner, 0.5).0);
            assert!((low - vec2(110., 220.)).length() < 0.01 && (high - vec2(110., 20.)).length() < 0.01, "{low:?} {high:?}");
        }
    }
    #[test]
    fn the_button_comes_around() {
        let s = Style::default();
        assert!(s != Style::Off && (0..5).fold(s, |s, _| s.next()) == s);
    }
}
