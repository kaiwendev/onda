//! What makes "slowed + reverb" and "8D": a room around the music, more bass, softer highs, and a
//! circle around the head of the listener.
//!
//! The room is CloudSeed by Ghost Note Audio (MIT). The circle uses how a head and its ears change
//! a sound from each side, as measured by Bill Gardner and Keith Martin at the MIT Media Lab
//! (`ears.bin`: elevation 0 of the diffuse-field equalized "HRTF Measurements of a KEMAR Dummy-Head
//! Microphone", from 0 to 180 degrees in steps of 5).
use crate::eq::{Biquad, EqShared, State};
use cloudseedcore_rs::{ParamId, ReverbController, DARK_PLATE};
use std::sync::{Arc, Mutex};

/// Frames worked on at once. The circle moves on by as many.
const LOT: usize = 64;
const EARS: &[u8] = include_bytes!("ears.bin");
const EAR_RATE: f32 = 44_100.;
const EAR_TAPS: usize = 128;
/// Measured places on the way around the head.
const PLACES: usize = 72;
/// How far to each side of the middle of the circle the two channels stand, in degrees.
const APART: f32 = 32.;
/// Ears cannot tell where deeper tones come from. Moving them would only make them wobble.
const DEEP: f32 = 130.;

/// How the music sounds besides the equalizer. All 0 leaves it untouched.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tone {
    /// How loud the room is, from 0 to 1.
    pub reverb: f32,
    /// How large the room is, from 0 to 1, and with it how long it goes on to sound.
    pub room: f32,
    /// In dB.
    pub bass: f32,
    /// How much softer the highs are, from 0 to 1.
    pub warmth: f32,
    /// How far the circle of 8D is open, from 0 to 1, and faster the further. 0 is off.
    pub circle: f32,
    /// How much of what is in the middle goes, from 0 to 1. Mostly that is the singer.
    pub voice: f32,
}
impl Tone {
    pub const BASS: std::ops::RangeInclusive<f32> = 0. ..=9.;

    /// Seconds the music takes once around the head.
    pub fn lap(circle: f32) -> f32 {
        20. - circle.clamp(0., 1.) * 16.
    }
    pub(crate) fn to_array(self) -> [f32; 6] {
        [self.reverb, self.room, self.bass, self.warmth, self.circle, self.voice]
    }
    pub(crate) fn from_array([reverb, room, bass, warmth, circle, voice]: [f32; 6]) -> Self {
        Self { reverb, room, bass, warmth, circle, voice }
    }
    pub(crate) fn sanitized(self) -> Self {
        let [reverb, room, bass, warmth, circle, voice] = self.to_array().map(|v| if v.is_finite() { v } else { 0. });
        Self {
            reverb: reverb.clamp(0., 1.),
            room: room.clamp(0., 1.),
            bass: bass.clamp(*Self::BASS.start(), *Self::BASS.end()),
            warmth: warmth.clamp(0., 1.),
            circle: circle.clamp(0., 1.),
            voice: voice.clamp(0., 1.),
        }
    }
}

/// A shelf: everything below (`low`) or above `freq` by `db`.
fn shelf(fs: f32, freq: f32, db: f32, low: bool) -> Biquad {
    let w = std::f64::consts::TAU * (freq as f64 / fs as f64).min(0.45);
    let a = 10f64.powf(db as f64 / 40.);
    let (sin, cos) = w.sin_cos();
    let k = 2. * a.sqrt() * sin / (2. * 0.7);
    let c = if low { cos } else { -cos };
    let (up, down) = (a + 1., a - 1.);
    let norm = 1. / (up + down * c + k);
    let turn = if low { 1. } else { -1. };
    Biquad {
        b0: a * (up - down * c + k) * norm,
        b1: turn * 2. * a * (down - up * c) * norm,
        b2: a * (up - down * c - k) * norm,
        a1: turn * -2. * (down + up * c) * norm,
        a2: (up + down * c - k) * norm,
    }
}

/// One impulse for each place and ear, at the rate of the output.
fn ears(rate: f32) -> Vec<[Vec<f32>; 2]> {
    let ratio = EAR_RATE / rate;
    let taps = (EAR_TAPS as f32 / ratio).ceil() as usize;
    let measured = |place: usize, ear: usize, n: usize| {
        let at = (place * EAR_TAPS + n) * 4 + ear * 2;
        i16::from_le_bytes([EARS[at], EARS[at + 1]]) as f32 / 32768.
    };
    let one = |place: usize, ear: usize| -> Vec<f32> {
        (0..taps)
            .map(|n| {
                let at = n as f32 * ratio;
                if ratio == 1. {
                    return measured(place, ear, n);
                }
                // Between the samples, with a window over eight on each side.
                let from = at.floor() as isize - 7;
                let edge = 1f32.min(1. / ratio);
                (from..from + 16)
                    .filter(|k| (0..EAR_TAPS as isize).contains(k))
                    .map(|k| {
                        let x = at - k as f32;
                        let y = std::f32::consts::PI * x * edge;
                        let sinc = if y.abs() < 1e-6 { 1. } else { y.sin() / y };
                        let window = 0.5 + 0.5 * (std::f32::consts::PI * x / 8.).clamp(-std::f32::consts::PI, std::f32::consts::PI).cos();
                        measured(place, ear, k as usize) * sinc * window * edge * ratio
                    })
                    .sum()
            })
            .collect()
    };
    (0..PLACES)
        .map(|n| {
            // A head is the same on both sides.
            let (place, left) = if n <= PLACES / 2 { (n, 0) } else { (PLACES - n, 1) };
            [one(place, left), one(place, 1 - left)]
        })
        .collect()
}

struct Circle {
    ears: Vec<[Vec<f32>; 2]>,
    taps: usize,
    /// Of a lap, from 0 to 1.
    at: f32,
    /// What was played last in each channel, and room for a lot behind it.
    heard: [Vec<f32>; 2],
    /// For each channel and ear, where they stand now and where they go.
    now: [[Vec<f32>; 2]; 2],
    next: [[Vec<f32>; 2]; 2],
    split: [[State; 4]; 2],
    deep: Biquad,
    rest: Biquad,
}
impl Circle {
    fn new(rate: f32) -> Self {
        let ears = ears(rate);
        let taps = ears[0][0].len();
        let none = || [0, 1].map(|_| [0, 1].map(|_| vec![0.; taps]));
        let mut new = Self {
            ears,
            taps,
            at: 0.,
            heard: [0, 1].map(|_| vec![0.; taps + LOT]),
            now: none(),
            next: none(),
            split: [[State::default(); 4]; 2],
            deep: Biquad::lowpass(rate, DEEP, 0.707),
            rest: Biquad::highpass(rate, DEEP, 0.707),
        };
        new.clear();
        new
    }
    fn clear(&mut self) {
        self.at = 0.;
        self.heard.iter_mut().for_each(|h| h.fill(0.));
        self.split = Default::default();
        self.stand();
        std::mem::swap(&mut self.now, &mut self.next)
    }
    /// Puts the weights for where the channels are by now into `next`.
    fn stand(&mut self) {
        for (channel, side) in [-APART, APART].into_iter().enumerate() {
            let place = (self.at + side / 360.).rem_euclid(1.) * PLACES as f32;
            let (n, mix) = (place as usize % PLACES, place.fract());
            for ear in 0..2 {
                let (a, b) = (&self.ears[n][ear], &self.ears[(n + 1) % PLACES][ear]);
                for (to, (a, b)) in self.next[channel][ear].iter_mut().zip(a.iter().zip(b)) {
                    *to = a + (b - a) * mix
                }
            }
        }
    }
    /// `lot` holds at most `LOT` frames. Moves on by `step` of a lap.
    fn process(&mut self, lot: &mut [[f32; 2]], step: f32) {
        self.at = (self.at + step).fract();
        self.stand();
        let mut deep = [0.; LOT];
        for (n, frame) in lot.iter().enumerate() {
            for c in 0..2 {
                let split = &mut self.split[c];
                let x = frame[c] as f64;
                let low = split[0].run(self.deep, x);
                deep[n] += split[1].run(self.deep, low) as f32 * 0.5;
                let high = split[2].run(self.rest, x);
                self.heard[c][self.taps + n] = split[3].run(self.rest, high) as f32
            }
        }
        let frames = lot.len() as f32;
        for (n, frame) in lot.iter_mut().enumerate() {
            let mix = (n + 1) as f32 / frames;
            for (ear, out) in frame.iter_mut().enumerate() {
                let (mut from, mut to) = (0., 0.);
                for c in 0..2 {
                    let heard = &self.heard[c][n + 1..self.taps + n + 1];
                    from += folded(heard, &self.now[c][ear]);
                    to += folded(heard, &self.next[c][ear]);
                }
                *out = (from + (to - from) * mix) + deep[n]
            }
        }
        for heard in &mut self.heard {
            heard.copy_within(lot.len()..lot.len() + self.taps, 0)
        }
        std::mem::swap(&mut self.now, &mut self.next)
    }
}
/// The sum of `heard`, latest last, by the weights, latest first. In lanes, so that the compiler
/// can use wide registers for it.
fn folded(heard: &[f32], weights: &[f32]) -> f32 {
    let mut lanes = [0f32; 8];
    let (a, b) = (heard.rchunks_exact(8), weights.chunks_exact(8));
    let rest: f32 = a.remainder().iter().rev().zip(b.remainder()).map(|(x, w)| x * w).sum();
    for (x, w) in a.zip(b) {
        for n in 0..8 {
            lanes[n] += x[7 - n] * w[n]
        }
    }
    lanes.iter().sum::<f32>() + rest
}

pub(crate) struct Space {
    channels: usize,
    rate: f32,
    now: Tone,
    /// How much a lot takes a value towards where it should be.
    glide: f32,
    shelves: [Biquad; 2],
    shaped: [f32; 2],
    states: [[State; 4]; 2],
    /// What stays of the middle: the bass and the air, each filtered twice.
    middle: [Biquad; 2],
    kept: [[State; 2]; 2],
    room: ReverbController,
    decay: f32,
    send: [Biquad; 2],
    circle: Circle,
    /// How much of the circle is heard.
    open: f32,
}
impl Space {
    /// Allocates, so not in the callback.
    pub fn new(channels: usize, rate: u32, tone: Tone) -> Self {
        let rate = rate.max(8000) as f32;
        let mut room = ReverbController::new(rate, LOT as u32);
        let mut program = DARK_PLATE;
        program.dry_out = 0.;
        program.input_mix = 0.15;
        program.late_line_decay = Self::decay(tone.sanitized().room);
        room.set_program(&program);
        let tone = tone.sanitized();
        let mut new = Self {
            channels,
            rate,
            now: tone,
            glide: 1. - (-(LOT as f32) / (0.06 * rate)).exp(),
            shelves: [Biquad::default(); 2],
            shaped: [f32::NAN; 2],
            states: [[State::default(); 4]; 2],
            middle: [Biquad::lowpass(rate, 150., 0.7), Biquad::highpass(rate, 9000f32.min(rate * 0.4), 0.7)],
            kept: Default::default(),
            room,
            decay: tone.room,
            send: [Biquad::highpass(rate, 180., 0.7), Biquad::lowpass(rate, 7000., 0.6)],
            circle: Circle::new(rate),
            open: (tone.circle > 0.) as u8 as f32,
        };
        new.shape();
        new
    }
    /// The setting of the reverb for a room. Beyond the largest one a chord runs into the next.
    fn decay(room: f32) -> f32 {
        0.3 + room * 0.46
    }
    /// A longer room is a louder one, which this makes up for.
    fn even(room: f32) -> f32 {
        10f32.powf((0.61 - Self::decay(room)) * 1.5)
    }
    /// As new, for the next song.
    fn clear(&mut self, tone: Tone) {
        let tone = tone.sanitized();
        self.now = tone;
        self.decay = tone.room;
        self.room.set_parameter(ParamId::LateLineDecay, Self::decay(tone.room));
        self.room.reset();
        self.states = Default::default();
        self.kept = Default::default();
        self.circle.clear();
        self.open = (tone.circle > 0.) as u8 as f32;
        self.shape()
    }
    fn shape(&mut self) {
        let wanted = [self.now.bass, self.now.warmth];
        if self.shaped != wanted {
            self.shaped = wanted;
            self.shelves = [shelf(self.rate, 95., wanted[0], true), shelf(self.rate, 7000., wanted[1] * -6.5, false)]
        }
    }
    pub fn process(&mut self, out: &mut [f32], tone: Tone) {
        let idle = |t: &Tone| t.reverb == 0. && t.bass == 0. && t.warmth == 0. && t.circle == 0. && t.voice == 0.;
        if self.channels < 2 || idle(&tone) && idle(&self.now) && self.open == 0. {
            return;
        }
        if tone.room != self.decay {
            self.decay = tone.room;
            self.room.set_parameter(ParamId::LateLineDecay, Self::decay(tone.room))
        }
        for lot in out.chunks_mut(LOT * self.channels) {
            self.lot(lot, tone)
        }
    }
    fn lot(&mut self, lot: &mut [f32], tone: Tone) {
        let frames = lot.len() / self.channels;
        let glide = self.glide;
        let to = |now: f32, to: f32, near: f32| if (to - now).abs() < near { to } else { now + (to - now) * glide };
        let (wet, open, room_was) = (self.now.reverb, self.open, self.now.room);
        let voice_was = self.now.voice;
        self.now = Tone {
            reverb: to(wet, tone.reverb, 0.0005),
            room: to(self.now.room, tone.room, 0.002),
            bass: to(self.now.bass, tone.bass, 0.01),
            warmth: to(self.now.warmth, tone.warmth, 0.002),
            circle: tone.circle,
            voice: to(voice_was, tone.voice, 0.0005),
        };
        self.open = to(open, (tone.circle > 0.) as u8 as f32, 0.0005);
        self.shape();
        let mut dry = [[0f32; 2]; LOT];
        let mut room = [[0f32; LOT]; 2];
        let mut send = [[0f32; LOT]; 2];
        let shapes = self.now.bass != 0. || self.now.warmth != 0.;
        for (n, frame) in lot.chunks_exact(self.channels).enumerate() {
            // A broken file can hold anything, and a room would repeat it for good.
            let mut x = [frame[0], frame[1]].map(|x| if x.is_finite() { x.clamp(-16., 16.) } else { 0. });
            if voice_was > 0. || self.now.voice > 0. {
                let much = voice_was + (self.now.voice - voice_was) * (n + 1) as f32 / frames as f32;
                let middle = (x[0] + x[1]) * 0.5;
                let kept: f64 = (0..2)
                    .map(|k| {
                        let once = self.kept[k][0].run(self.middle[k], middle as f64);
                        self.kept[k][1].run(self.middle[k], once)
                    })
                    .sum();
                x = x.map(|x| x + (kept as f32 - middle) * much)
            }
            for (c, x) in x.into_iter().enumerate() {
                let states = &mut self.states[c];
                dry[n][c] = if shapes {
                    let low = states[0].run(self.shelves[0], x as f64);
                    states[1].run(self.shelves[1], low) as f32
                } else {
                    x
                };
                let high = states[2].run(self.send[0], x as f64);
                send[c][n] = states[3].run(self.send[1], high) as f32
            }
        }
        if wet > 0. || self.now.reverb > 0. {
            let [left, right] = &mut room;
            self.room.process(&send[0], &send[1], left, right, frames as u32)
        }
        let mut around = dry;
        if open > 0. || self.open > 0. {
            let step = frames as f32 / self.rate / Tone::lap(self.now.circle);
            self.circle.process(&mut around[..frames], step)
        }
        // What is added makes it louder, and the limiter would pump.
        let level = |wet: f32, bass: f32| 1. / (1. + wet * wet * 0.8).sqrt() * 10f32.powf(bass * -0.4 / 20.);
        let (from, to) = (level(wet, self.now.bass), level(self.now.reverb, self.now.bass));
        let gain = [room_was, self.now.room].map(|room| Self::ROOM_GAIN * Self::even(room));
        for (n, frame) in lot.chunks_exact_mut(self.channels).enumerate() {
            let mix = (n + 1) as f32 / frames as f32;
            let (wet, open, level) = (wet + (self.now.reverb - wet) * mix, open + (self.open - open) * mix, from + (to - from) * mix);
            for c in 0..2 {
                let song = dry[n][c] + (around[n][c] - dry[n][c]) * open;
                frame[c] = (song + room[c][n] * (gain[0] + (gain[1] - gain[0]) * mix) * wet) * level
            }
        }
    }
    /// Makes the room as loud as the song when all of it is wanted.
    const ROOM_GAIN: f32 = 2.7;
}

/// Making a room takes about as long as three frames on the screen, and every song has a stream of
/// its own. So the room goes on from one to the next.
#[derive(Default)]
pub(crate) struct Spare(Mutex<Option<Space>>);
impl std::fmt::Debug for Spare {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Spare")
    }
}
/// The room of one stream.
pub(crate) struct Seat {
    space: Option<Space>,
    eq: Arc<EqShared>,
}
impl Seat {
    pub fn new(channels: usize, rate: u32, eq: Arc<EqShared>) -> Self {
        let tone = eq.whole_tone();
        let kept = eq.spare.0.lock().unwrap_or_else(|e| e.into_inner()).take();
        let space = match kept.filter(|s| s.channels == channels && s.rate == rate.max(8000) as f32) {
            Some(mut space) => {
                space.clear(tone);
                space
            }
            None => Space::new(channels, rate, tone),
        };
        Self { space: Some(space), eq }
    }
    pub fn process(&mut self, out: &mut [f32]) {
        if let Some(space) = &mut self.space {
            space.process(out, self.eq.whole_tone())
        }
    }
}
impl Drop for Seat {
    fn drop(&mut self) {
        *self.eq.spare.0.lock().unwrap_or_else(|e| e.into_inner()) = self.space.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is in the middle goes, what is at one side and the deep tones stay.
    #[test]
    fn the_singer_gets_quiet() {
        let rate = 48_000;
        let wave = |freq: f32, left: f32, right: f32| -> Vec<f32> {
            (0..rate).flat_map(|n| { let x = (std::f32::consts::TAU * freq * n as f32 / rate as f32).sin() * 0.3; [x * left, x * right] }).collect()
        };
        let loud = |x: &[f32]| (x[rate..].iter().map(|v| v * v).sum::<f32>() / rate as f32).sqrt();
        let tone = Tone { voice: 1., ..Default::default() };
        let left = |freq, l, r| { let input = wave(freq, l, r); loud(&play(rate as u32, tone, &input)) / loud(&input) };
        assert!(left(800., 1., 1.) < 0.12, "{}", left(800., 1., 1.));
        assert!(left(60., 1., 1.) > 0.85, "{}", left(60., 1., 1.));
        assert!(left(800., 1., -1.) > 0.95 && left(800., 1., 0.) > 0.6);
    }

    /// Noise like music: less of it the higher it gets, the same at every rate.
    fn noise(rate: usize, frames: usize) -> Vec<f32> {
        let mut seed = 77u32;
        let mut last = [0f32; 2];
        let near = 1. - (-std::f32::consts::TAU * 1500. / rate as f32).exp();
        (0..frames * 2)
            .map(|n| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let x = seed as f32 / u32::MAX as f32 * 2. - 1.;
                last[n % 2] += (x - last[n % 2]) * near;
                last[n % 2] * 0.6
            })
            .collect()
    }
    fn loud(x: &[f32]) -> f32 {
        (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()
    }
    fn play(rate: u32, tone: Tone, input: &[f32]) -> Vec<f32> {
        let mut out = input.to_vec();
        let mut space = Space::new(2, rate, tone);
        // Buffers of an odd size, as some devices ask for.
        out.chunks_mut(2 * 441).for_each(|b| space.process(b, tone));
        out
    }

    #[test]
    fn nothing_wanted_changes_nothing() {
        let input = noise(48_000, 10_000);
        assert!(play(48_000, Tone { room: 0.67, ..Default::default() }, &input) == input);
    }
    #[test]
    fn every_look_stays_about_as_loud_at_every_rate() {
        for rate in [44_100, 48_000, 96_000, 192_000] {
            let input = noise(rate as usize, rate as usize * 3);
            for tone in [
                Tone { reverb: 0.36, room: 0.67, bass: 3., warmth: 0.4, circle: 0., voice: 0. },
                Tone { reverb: 0.42, room: 0., ..Default::default() },
                Tone { reverb: 0.6, room: 0.85, bass: 4., warmth: 0.6, circle: 0., voice: 0. },
                Tone { reverb: 0.15, room: 0.43, circle: 0.6, ..Default::default() },
                Tone { reverb: 1., room: 1., bass: 9., warmth: 1., circle: 1., voice: 0. },
            ] {
                let out = play(rate, tone, &input);
                let half = input.len() / 2;
                let change = 20. * (loud(&out[half..]) / loud(&input[half..])).log10();
                assert!(out.iter().all(|x| x.is_finite()));
                assert!((-4.5..=3.5).contains(&change), "{rate} {tone:?}: {change} dB");
            }
        }
    }
    #[test]
    fn a_larger_room_sounds_for_longer() {
        let rate = 44_100;
        let mut input = noise(rate, rate / 2);
        input.resize(rate * 2 * 5, 0.);
        let level = |secs: f32, at: f32| {
            let out = play(rate as u32, Tone { reverb: 1., room: secs, ..Default::default() }, &input);
            let from = (at * rate as f32) as usize * 2;
            loud(&out[from..from + rate / 2])
        };
        let (start, later) = (level(0.2, 0.6), level(0.2, 3.6));
        assert!(start > 0.005 && later < start * 0.01, "{start} {later}");
        assert!(level(0.9, 3.6) > later * 5., "a bigger room still sounds then");
    }
    #[test]
    fn the_circle_goes_around_and_leaves_the_bass() {
        let rate = 48_000;
        let tone = Tone { circle: 1., room: 1., ..Default::default() };
        let out = play(rate, tone, &noise(rate as usize, rate as usize * 4));
        let side = |quarter: usize| {
            let part = &out[rate as usize * 2 * quarter + 40_000..rate as usize * 2 * quarter + 60_000];
            let ear = |c: usize| loud(&part.iter().skip(c).step_by(2).copied().collect::<Vec<_>>());
            ear(1) / ear(0)
        };
        // A lap takes four seconds, clockwise from the front.
        let (right, left) = (side(1) .max(side(0)), side(3).min(side(2)));
        assert!(right > 1.25 && left < 0.8, "{right} {left}");
        let deep: Vec<f32> = (0..rate * 2).flat_map(|n| [(n as f32 * 50. * std::f32::consts::TAU / rate as f32).sin() * 0.5; 2]).collect();
        let out = play(rate, tone, &deep);
        let gone = 20. * (loud(&out[40_000..]) / loud(&deep[40_000..])).log10();
        assert!(gone.abs() < 1.5, "{gone} dB");
        assert!(out[40_000..].chunks_exact(2).all(|f| (f[0] - f[1]).abs() < 0.05), "in the middle");
    }
    #[test]
    fn switching_a_look_does_not_click() {
        let rate = 48_000;
        let mut tape: Vec<f32> = (0..rate * 3).flat_map(|n| [(n as f32 * 220. * std::f32::consts::TAU / rate as f32).sin() * 0.4; 2]).collect();
        let mut space = Space::new(2, rate as u32, Tone::default().sanitized());
        let looks = [Tone::default(), Tone { reverb: 0.4, room: 0.67, bass: 4., warmth: 0.5, circle: 0., voice: 0. }, Tone { circle: 0.5, ..Default::default() }, Tone::default()];
        for (n, part) in tape.chunks_mut(960).enumerate() {
            space.process(part, looks[n / 80 % 4].sanitized())
        }
        let jump = tape.chunks_exact(2).collect::<Vec<_>>().windows(2).map(|w| (w[1][0] - w[0][0]).abs()).fold(0., f32::max);
        // The tone itself makes steps of 0.0115.
        assert!(jump < 0.035, "a jump of {jump}");
    }
    #[test]
    #[ignore = "a measurement"]
    fn rooms() {
        let rate = 44_100;
        let mut input = noise(rate, rate / 2);
        input.resize(rate * 2 * 14, 0.);
        for secs in [0., 0.25, 0.43, 0.67, 0.85, 1.] {
            let out = play(rate as u32, Tone { reverb: 1., room: secs, ..Default::default() }, &input);
            let db = |at: f32| 20. * loud(&out[(at * rate as f32) as usize * 2..][..rate / 5]).log10();
            println!("{secs}: {:?}", [0.4, 0.6, 1., 1.5, 2.5, 4.5, 6.5, 8.5, 10.5, 13.5].map(|t| (t, db(t).round())));
        }
    }
    #[test]
    fn a_kept_room_is_as_new() {
        let input = noise(48_000, 48_000);
        let tone = Tone { reverb: 0.5, room: 0.6, bass: 3., warmth: 0.3, circle: 0.5, voice: 0. };
        let eq = Arc::new(EqShared::new());
        eq.set_tone(tone);
        let play = || {
            let mut out = input.clone();
            let mut seat = Seat::new(2, 48_000, eq.clone());
            out.chunks_mut(960).for_each(|b| seat.process(b));
            out
        };
        let first = play();
        assert!(eq.spare.0.lock().unwrap().is_some());
        let mut hall = crate::eq::EqConfig { enabled: true, effect: crate::eq::EqEffect::Reverb, ..Default::default() };
        eq.configure(hall);
        assert_eq!(eq.whole_tone().room, 0.7, "the reverb of the equalizer is the same room");
        hall.enabled = false;
        eq.configure(hall);
        assert_eq!(eq.whole_tone(), tone);
        let second = play();
        // The room breathes a little, which does not begin anew. All else is the same.
        assert!((loud(&first) / loud(&second) - 1.).abs() < 0.03);
        assert!(second[..200].iter().zip(&first).all(|(a, b)| (a - b).abs() < 0.02), "nothing of the song before is left");
    }
    /// How much of the time of a song it takes. Run in a release build.
    #[test]
    #[ignore = "a measurement"]
    fn cost() {
        for rate in [48_000usize, 192_000] {
            let input = noise(rate, rate * 10);
            let start = std::time::Instant::now();
            for _ in 0..20 {
                std::hint::black_box(Space::new(2, rate as u32, Tone::default()));
            }
            println!("{rate} Hz: made in {:?}", start.elapsed() / 20);
            for (name, tone) in [("room", Tone { reverb: 0.5, room: 0.67, ..Default::default() }), ("circle", Tone { circle: 0.5, room: 0.67, ..Default::default() })] {
                let start = std::time::Instant::now();
                let out = play(rate as u32, tone, &input);
                println!("  {name}: {:.2}% of a core, {:+.1} dB", start.elapsed().as_secs_f32() * 10., 20. * (loud(&out[100_000..]) / loud(&input[100_000..])).log10());
            }
            let mut silent = input[..rate as usize * 2].to_vec();
            silent.resize(input.len() * 2, 0.);
            let start = std::time::Instant::now();
            play(rate as u32, Tone { reverb: 0.5, room: 1., ..Default::default() }, &silent);
            println!("  into silence: {:.2}%", start.elapsed().as_secs_f32() * 5.);
        }
    }
}
