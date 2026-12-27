//! Plays music slower or faster, with its pitch, like a record at another speed. It stands behind
//! everything that counts frames of a song, so positions and blends need not know about it.

/// Frames on each side of the place between two frames that a new one is made of.
const HALF: usize = 16;
const TAPS: usize = HALF * 2;
/// Places between two frames that weights are kept for. Those between them are interpolated.
const PLACES: usize = 128;
/// The speed stays the same for this many frames, and glides from one lot to the next.
const LOT: usize = 64;
/// Seconds a change of the speed takes, about.
const GLIDE: f32 = 0.05;

pub const SLOWEST: f32 = 0.5;
pub const FASTEST: f32 = 2.;

pub(crate) struct Varispeed {
    channels: usize,
    glide: f64,
    speed: f64,
    target: f32,
    /// Where the next frame lies in `heard`, in frames after the first place there.
    at: f64,
    /// The last `TAPS` frames, and room for those of one lot.
    heard: Vec<f32>,
    weights: Vec<[f32; TAPS]>,
}
impl Varispeed {
    pub fn new(channels: usize, rate: u32, target: f32) -> Self {
        let mut new = Self {
            channels,
            glide: 1. - (-(LOT as f64) / (GLIDE as f64 * rate.max(1) as f64)).exp(),
            speed: target as f64,
            target,
            at: 1.,
            heard: vec![0.; (TAPS + (LOT + 2) * FASTEST as usize) * channels],
            weights: vec![[0.; TAPS]; PLACES + 1],
        };
        new.weigh();
        new
    }
    /// Forgets what was heard, as after a seek.
    pub fn cut(&mut self) {
        self.heard.fill(0.);
        self.at = 1.
    }
    /// A low-pass for each place between two frames. Faster music has less room for high tones.
    fn weigh(&mut self) {
        let edge = 0.95 / self.target.max(1.) as f64;
        for (n, weights) in self.weights.iter_mut().enumerate() {
            let place = n as f64 / PLACES as f64;
            let exact: [f64; TAPS] = std::array::from_fn(|k| {
                let x = k as f64 - (HALF - 1) as f64 - place;
                let y = std::f64::consts::PI * x * edge;
                let sinc = if y.abs() < 1e-9 { 1. } else { y.sin() / y };
                // A Blackman window.
                let w = std::f64::consts::PI * x / HALF as f64;
                sinc * if x.abs() >= HALF as f64 { 0. } else { 0.42 + 0.5 * w.cos() + 0.08 * (2. * w).cos() }
            });
            let sum: f64 = exact.iter().sum();
            *weights = exact.map(|w| (w / sum) as f32)
        }
    }
    /// Fills `out` from what `pull` gives, which returns how many samples it had. Returns the
    /// samples written, fewer than asked when there was too little.
    pub fn fill(&mut self, out: &mut [f32], target: f32, mut pull: impl FnMut(&mut [f32]) -> usize) -> usize {
        let target = if target.is_finite() { target.clamp(SLOWEST, FASTEST) } else { 1. };
        if target != self.target {
            self.target = target;
            self.weigh()
        }
        let ch = self.channels;
        let mut done = 0;
        for lot in out.chunks_mut(LOT * ch) {
            let frames = lot.len() / ch;
            self.speed += (self.target as f64 - self.speed) * self.glide;
            if (self.speed - self.target as f64).abs() < 0.0005 {
                self.speed = self.target as f64
            }
            // Back at the usual speed it slips to whole frames, which are then passed on untouched.
            let slips = self.speed == 1. && self.at.fract() != 0. && frames == LOT;
            let step = if slips { 1. + (self.at.ceil() - self.at) / frames as f64 } else { self.speed };
            let need = (self.at + step * (frames - 1) as f64) as usize;
            let room = &mut self.heard[TAPS * ch..(TAPS + need) * ch];
            let got = if need == 0 { 0 } else { pull(room) / ch };
            let mut made = 0;
            for frame in lot.chunks_exact_mut(ch) {
                let at = self.at + step * made as f64;
                let n = at as usize;
                if n > got {
                    break;
                }
                if step == 1. && at.fract() == 0. {
                    frame.copy_from_slice(&self.heard[(n + HALF - 1) * ch..(n + HALF) * ch])
                } else {
                    let place = at.fract() * PLACES as f64;
                    let (low, mix) = (place as usize, place.fract() as f32);
                    let (a, b) = (&self.weights[low], &self.weights[low + 1]);
                    frame.fill(0.);
                    for (heard, (a, b)) in self.heard[n * ch..(n + TAPS) * ch].chunks_exact(ch).zip(a.iter().zip(b)) {
                        let weight = a + (b - a) * mix;
                        for (x, heard) in frame.iter_mut().zip(heard) {
                            *x += heard * weight
                        }
                    }
                }
                made += 1
            }
            self.at += step * made as f64 - got as f64;
            if slips && made == frames {
                self.at = self.at.round()
            }
            self.heard.copy_within(got * ch..(got + TAPS) * ch, 0);
            done += made * ch;
            if made < frames {
                break;
            }
        }
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const RATE: u32 = 48_000;

    fn tone(hz: f32) -> impl FnMut() -> f32 {
        let mut n = 0u32;
        move || {
            n += 1;
            ((n - 1) as f64 * std::f64::consts::TAU * hz as f64 / RATE as f64).sin() as f32 * 0.5
        }
    }
    /// `seconds` of a tone, stereo with the right side silent, and how many frames that took.
    fn play(fx: &mut Varispeed, speed: f32, seconds: f32, tone: &mut impl FnMut() -> f32) -> (Vec<f32>, usize) {
        let mut used = 0;
        let mut out = Vec::new();
        let mut buffer = [0.; 960];
        for _ in 0..(seconds * RATE as f32 / 480.) as usize {
            let n = fx.fill(&mut buffer, speed, |room| {
                used += room.len() / 2;
                room.chunks_exact_mut(2).for_each(|f| (f[0], f[1]) = (tone(), 0.));
                room.len()
            });
            assert_eq!(n, buffer.len());
            assert!(buffer.iter().skip(1).step_by(2).all(|x| *x == 0.));
            out.extend(buffer.iter().step_by(2));
        }
        (out, used)
    }
    fn pitch(tape: &[f32]) -> f32 {
        let rises = tape.windows(2).filter(|w| w[0] < 0. && w[1] >= 0.).count();
        rises as f32 * RATE as f32 / tape.len() as f32
    }
    fn loudness(tape: &[f32]) -> f32 {
        (tape.iter().map(|x| x * x).sum::<f32>() / tape.len() as f32).sqrt()
    }

    #[test]
    fn the_usual_speed_changes_no_sample() {
        let mut fx = Varispeed::new(2, RATE, 1.);
        let (out, _) = play(&mut fx, 1., 0.2, &mut tone(440.));
        let mut same = tone(440.);
        assert!(out[HALF..].iter().all(|x| *x == same()));
    }
    #[test]
    fn pitch_and_length_follow_the_speed() {
        for speed in [0.5, 0.85, 1.25, 2.] {
            let (out, used) = play(&mut Varispeed::new(2, RATE, speed), speed, 1., &mut tone(1000.));
            // Not where the filter begins to sound.
            assert!((pitch(&out[480..]) - 1000. * speed).abs() < 3., "{speed}: {}", pitch(&out[480..]));
            assert!((used as f32 - RATE as f32 * speed).abs() < 4., "{speed}: {used}");
            assert!((loudness(&out) - 0.3535).abs() < 0.01, "{speed}: {}", loudness(&out));
        }
    }
    #[test]
    fn tones_that_no_longer_fit_are_left_out() {
        // At 1.5 it would be 30 kHz, and fold back to 18.
        let (out, _) = play(&mut Varispeed::new(2, RATE, 1.5), 1.5, 0.5, &mut tone(20_000.));
        assert!(loudness(&out[200..]) < 0.004, "{}", loudness(&out[200..]));
    }
    #[test]
    fn it_glides_without_a_click_and_comes_back_exactly() {
        let mut fx = Varispeed::new(2, RATE, 1.);
        let mut tone = tone(220.);
        let mut tape = Vec::new();
        for speed in [1., 0.85, 1.25, 0.5, 2., 1.] {
            tape.extend(play(&mut fx, speed, 0.5, &mut tone).0)
        }
        // The steepest a tone of 440 Hz gets by itself, and a little.
        let most = 0.5 * std::f32::consts::TAU * 440. / RATE as f32 * 1.05;
        let jump = tape.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0., f32::max);
        assert!(jump < most, "a jump of {jump}");
        assert!(fx.at.fract() == 0. && fx.speed == 1., "whole frames again");
    }
    #[test]
    fn a_late_decoder_loses_nothing() {
        let mut fx = Varispeed::new(1, RATE, 1.25);
        let mut whole = Varispeed::new(1, RATE, 1.25);
        let (mut a, mut b) = (tone(300.), tone(300.));
        let mut full = vec![0.; 4000];
        whole.fill(&mut full, 1.25, |room| { room.fill_with(&mut a); room.len() });
        let (mut out, mut n) = (Vec::new(), 0);
        while out.len() < 3000 {
            let mut some = [0.; 480];
            n += 1;
            let got = fx.fill(&mut some, 1.25, |room| {
                let few = room.len().min(n * 7 % 50);
                room[..few].fill_with(&mut b);
                few
            });
            out.extend(&some[..got]);
        }
        assert!(out.iter().zip(&full).all(|(a, b)| (a - b).abs() < 1e-4));
    }
}
