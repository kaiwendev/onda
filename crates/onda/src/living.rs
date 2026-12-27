//! The background of the glass version while music plays: soft lights in the colors of the cover
//! that drift, and swell with the bass.
use super::*;
use onda_player::Spectrum;

/// Between two pictures of it. All glass over it is drawn again each time, so not more than needed.
const FRAME: f64 = 1. / 30.;
/// Where a kick drum and a bass are, in Hz.
const BASS: [f32; 2] = [35., 140.];

#[derive(Default)]
pub struct Living {
    phase: f32,
    at: f64,
    sampled: f64,
    spectrum: Option<Spectrum>,
    level: [f32; 1],
    usual: f32,
    beat: f32,
}
/// How far the lights have drifted, and how hard the last beat was, from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drift {
    pub phase: f32,
    pub beat: f32,
}
impl Living {
    #[cfg(all(test, feature = "lab"))]
    pub fn drift(&self) -> Drift {
        Drift { phase: self.phase, beat: self.beat }
    }
    /// The last beat, from 0 to 1.
    pub fn pulse(&self) -> f32 {
        self.beat
    }
    /// A beat is what stands out from the last second, so loud and quiet songs move it the same.
    fn hear(&mut self) {
        let level = self.level[0];
        let kick = ((level - self.usual) * 6.).clamp(0., 1.);
        self.usual += (level - self.usual) * 0.06;
        self.beat = kick.max(self.beat * 0.86)
    }
}

impl Desk {
    /// Moves the lights on. `None` when the listener does not want them.
    pub fn living(&mut self, ctx: &mut Context) -> Option<Drift> {
        if self.extra.still_background {
            return None;
        }
        // Nobody watches a window behind others, and the energy saver saves this first.
        let still = ctx.theme.reduce_motion || ctx.quality == Quality::Low;
        let runs = !still && self.audio.is_playing() && ctx.input.focused;
        let local = self.remote_target().is_none();
        let speed = ctx.animate_bool(Id::new("living"), runs, Tuning::new(1.2, 1.)).clamp(0., 1.);
        let live = &mut self.v.living;
        live.phase = (live.phase + (ctx.time - live.at).clamp(0., 0.1) as f32 * speed) % 10_000.;
        live.at = ctx.time;
        if runs {
            if ctx.time - live.sampled >= FRAME * 0.9 {
                live.sampled = ctx.time;
                // Another device tells how far it is, but not how it sounds.
                if local {
                    live.spectrum.get_or_insert_default().read(self.player.equalizer(), &BASS, &mut live.level)
                } else {
                    live.level = [0.]
                }
                live.hear()
            }
            ctx.request_repaint_after(Duration::from_secs_f64(FRAME))
        }
        Some(Drift { phase: live.phase, beat: live.beat * speed })
    }
}

/// Makes a color of a cover fit for a light. Grey ones stay grey.
fn light(c: Color) -> Color {
    let (hue, sat, value) = c.to_hsv();
    Color::from_hsv(hue, if sat < 0.12 { sat } else { sat.max(0.5) }, value.clamp(0.5, 0.86))
}
/// The colors of the four corners of a square picture.
pub fn tones(rgba: &[u8]) -> [Color; 4] {
    let edge = (rgba.len() as f32 / 4.).sqrt() as usize;
    let mut sums = [[0f32; 4]; 4];
    for (n, p) in rgba.chunks_exact(4).take(edge * edge).enumerate() {
        let sum = &mut sums[(n % edge * 2 / edge) + 2 * (n / edge * 2 / edge)];
        for c in 0..3 {
            sum[c] += p[c] as f32
        }
        sum[3] += 255.
    }
    sums.map(|[r, g, b, all]| light(Color { r: r / all.max(1.), g: g / all.max(1.), b: b / all.max(1.), a: 1. }))
}
/// Relatives of one color, for a background without a picture.
pub fn relatives(c: Color) -> [Color; 4] {
    let (hue, sat, value) = c.to_hsv();
    [0., 0.07, -0.08, 0.03].map(|by| Color::from_hsv(hue + by, sat, value))
}
/// The four lights on a screen: the corner each belongs to, how far and how fast it wanders.
pub fn lights(s: Rect, drift: Drift) -> [Rect; 4] {
    let size = s.width().max(s.height()) * 0.95;
    [(0.2, 0.2, 0.19, 0.), (0.82, 0.16, 0.15, 1.9), (0.2, 0.86, 0.13, 3.7), (0.8, 0.82, 0.17, 5.2)].map(|(x, y, speed, from)| {
        let t = drift.phase * speed + from;
        let at = vec2(x + 0.13 * t.sin() + 0.05 * (t * 2.3).cos(), y + 0.14 * (t * 0.8).cos() + 0.05 * (t * 1.7).sin());
        let breath = 1. + 0.06 * (t * 1.3).sin() + 0.13 * drift.beat;
        Rect::from_center_size(s.min + vec2(at.x * s.width(), at.y * s.height()), Vec2::splat(size * breath))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corners_of_a_cover_become_lights() {
        let mut rgba = Vec::new();
        for y in 0..8 {
            for x in 0..8 {
                rgba.extend_from_slice(match (x < 4, y < 4) {
                    (true, true) => &[200, 20, 20, 255],
                    (false, true) => &[20, 200, 20, 255],
                    (true, false) => &[20, 20, 200, 255],
                    _ => &[90, 90, 90, 255],
                })
            }
        }
        let [red, green, blue, grey] = tones(&rgba);
        assert!(red.r > 2. * red.g && green.g > 2. * green.r && blue.b > 2. * blue.r);
        assert!((grey.r - grey.b).abs() < 0.01, "a grey cover gets no color of its own: {grey:?}");
        // A placeholder of one pixel, or none, is not a reason to stop.
        assert!(tones(&[10, 20, 30, 255]).iter().chain(&tones(&[])).all(|c| c.r.is_finite()));
    }
    #[test]
    fn a_kick_stands_out_and_a_steady_tone_does_not() {
        let mut live = Living::default();
        for _ in 0..200 {
            live.level = [0.7];
            live.hear()
        }
        assert!(live.beat < 0.02, "{}", live.beat);
        live.level = [0.85];
        live.hear();
        assert!(live.beat > 0.6);
        live.level = [0.7];
        for _ in 0..30 {
            live.hear()
        }
        assert!(live.beat < 0.05);
    }
}
