//! Large words that fill the stage, set anew for every line: stacked, sliding in, coming from close
//! by, or letter by letter. Studio gives each line another one of these.
//!
//! The layouts and how their words come follow those of LyricalStudio, Copyright (c) 2026
//! LyricalStudio contributors, MIT License: https://github.com/arijit-debug/LyricalStudio
use super::*;
use std::f32::consts::{FRAC_PI_2, PI};
use wording::Side;

/// How high a row is, in sizes of its letters.
const LEAD: f32 = 1.12;
/// Copies that follow a moving word: how late, and how much of them is seen.
const TRAIL: [(f32, f32); 2] = [(0.046, 0.16), (0.022, 0.3)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layout {
    Stack,
    Slide,
    Zoom,
    Letters,
    /// All of a line is there, and lights up. For lines that are long or fast.
    Flow,
}
use Layout::*;
impl Layout {
    /// What fits line `i` of a song, never the same for two in a row.
    fn choose(i: usize, words: usize, seconds: f32) -> Self {
        let (even, coin) = (i % 2 == 0, chance(i as u64, 21) < 0.5);
        if words > 11 || words as f32 / seconds.max(0.5) > 3.8 {
            if even { Flow } else { Slide }
        } else if words <= 2 {
            if even { Zoom } else { Letters }
        } else {
            match (even, coin) {
                (true, true) => Stack,
                (true, _) => Zoom,
                (_, true) => Slide,
                _ => Letters,
            }
        }
    }
    /// The fewest and the most rows.
    fn rows(self, words: usize) -> (usize, usize) {
        let half = words.div_ceil(2);
        match self {
            Stack => (words.min(2), half.clamp(2, 5)),
            Slide => (words.min(2), half.clamp(1, 3)),
            Flow => (1, 4),
            _ => (1, half.clamp(1, 4)),
        }
    }
}

/// Puts words of these widths into `count` rows of about the same width. Gives the first word of each.
fn rows(wide: &[f32], count: usize) -> Vec<usize> {
    let most = wide.iter().sum::<f32>() / count.max(1) as f32;
    let (mut out, mut used) = (vec![0], 0.);
    for (n, w) in wide.iter().enumerate() {
        if used > 0. && used + w * 0.5 > most && out.len() < count {
            out.push(n);
            used = 0.
        }
        used += w
    }
    out
}
/// Sizes in steps of 4%, or every line would bring letters of its own to the atlas.
fn step(size: f32) -> f32 {
    1.04f32.powf((size.max(1.).ln() / 1.04f32.ln()).floor()).round().max(10.)
}

impl Stage<'_> {
    /// The words of a line, as large as the stage lets them be.
    fn filled(&self, ui: &mut Ui, n: usize, layout: Layout) -> Vec<Spot> {
        let row = self.row(n);
        let Some(i) = row.line else { return Vec::new() };
        let text = &self.s.lyrics.lines[i].words;
        let look = &self.s.look;
        let (rtl, seed) = (self.rtl(n), i as u64);
        let words = &row.words;
        let room = vec2(self.b.width() * 0.88, self.b.height() * 0.7);
        const TRY: f32 = 40.;
        let mut lay = |w: &Word, size: f32| ui.layout_text(&text[w.start..w.end], &TextStyle::new(size).weight(Weight::Bold).family(look.family()));
        let wide: Vec<f32> = words.iter().map(|w| lay(w, TRY).size.x / TRY).collect();
        // Chinese and Japanese have no space between words.
        let gap = |n: usize| {
            let spaced = words.get(n + 1).is_none_or(|next| text[words[n].end..next.start].contains(char::is_whitespace));
            if spaced { 0.26 * look.spacing } else { 0. }
        };
        let with_gaps: Vec<f32> = wide.iter().enumerate().map(|(n, w)| w + gap(n)).collect();
        let lead = LEAD * look.spacing;
        // As many rows as make the words largest.
        let (least, most) = layout.rows(words.len());
        let (starts, size) = (least.max(1)..=most.max(1))
            .map(|count| {
                let starts = rows(&with_gaps, count);
                let widest = (0..starts.len()).map(|r| with_gaps[starts[r]..*starts.get(r + 1).unwrap_or(&words.len())].iter().sum()).fold(0.1, f32::max);
                let size = (room.x / widest).min(room.y / (lead * starts.len() as f32));
                (starts, size)
            })
            .fold((vec![0], 0.), |a, b| if b.1 > a.1 { b } else { a });
        let size = step(size.min(self.base * if layout == Flow { 1.5 } else { 2.3 }));
        let side = match look.side {
            Side::Left => -1.,
            Side::Right => 1.,
            _ if layout == Stack => if chance(seed, 5) < 0.5 { -1. } else { 1. },
            _ => 0.,
        };
        let count = starts.len();
        let turned = chance(seed, 6) < 0.5;
        let mut out = Vec::with_capacity(words.len());
        for r in 0..count {
            let range = starts[r]..*starts.get(r + 1).unwrap_or(&words.len());
            let laid: Vec<_> = range.clone().map(|n| lay(&words[n], size)).collect();
            let long = laid.iter().zip(range.clone()).map(|(l, n)| l.size.x + if n + 1 < range.end { gap(n) * size } else { 0. }).sum::<f32>();
            let free = (room.x - long).max(0.) * 0.5;
            let shift = if layout == Slide && side == 0. && count > 1 {
                // Each row stands a little further than the one above.
                (r as f32 / (count - 1) as f32 * 2. - 1.) * free.min(size * 1.1) * if turned { -1. } else { 1. }
            } else {
                side * free
            };
            let y = (r as f32 - (count - 1) as f32 * 0.5) * lead * size;
            let mut x = 0.;
            for (l, n) in laid.into_iter().zip(range) {
                let left = if rtl { long - x - l.size.x } else { x };
                x += l.size.x + gap(n) * size;
                let at = vec2(shift - long * 0.5 + left + l.size.x * 0.5, y);
                let spot = Spot::new(&words[n], n, row, l, text, size, (i * 131 + n) as u64, self.s.line, rtl);
                out.push(Spot { at, row: r, ..spot })
            }
        }
        out
    }
    /// Where a letter is at `t`, and how far it still has to go, from 1 to 0.
    fn placed(&self, layout: Layout, line: usize, w: &Spot, (u, k): (&Unit, usize), t: f32) -> (Pose, f32) {
        let (z, power, seed) = (w.size, self.power, line as u64);
        let from = |v: f32| lerp(1., v, power.min(1.4));
        let d = t - w.from + 0.06;
        let left = (w.row % 2 == 0) != (chance(seed, 7) < 0.5);
        let side = if left { -1. } else { 1. };
        let mut by = Vec2::ZERO;
        let (mut scale, mut lean, mut alpha) = (Vec2::splat(1.), 0., smooth(d / 0.16));
        let away;
        match layout {
            Stack => {
                away = 1. - glide(d, 12.2);
                by.y = 0.7 * z * power * away;
                scale = vec2(lerp(1., from(0.9), away), lerp(1., from(1.3), away))
            }
            Slide => {
                away = 1. - glide(d, 11.);
                // From the left only a little, so that it does not cross the word before.
                by.x = side * if left { 1.1 } else { 5. } * z * power * away;
                scale = vec2(lerp(1., from(if left { 1.2 } else { 1.45 }), away), lerp(1., from(0.85), away));
                lean = side * if left { 0.18 } else { 0.29 } * power * away
            }
            Zoom => {
                away = 1. - glide(d, 9.);
                scale = vec2(lerp(1., from(2.6), away), lerp(1., from(1.95), away));
                lean = -0.18 * power * away
            }
            Letters => {
                let e = d - k as f32 * (0.03f32).min(0.3 / w.units.len() as f32);
                away = 1. - spring(e, 11., 9.);
                by.y = if chance(seed, 9) < 0.5 { -0.4 } else { 0.4 } * z * power * away;
                scale.y = (away * FRAC_PI_2 * power.min(1.)).cos().max(0.02);
                alpha = smooth(e / 0.12)
            }
            Flow => {
                let comes = glide(t - self.begins(line) + 0.12, 14.);
                let on = smooth((t - u.at + 0.05) / 0.14);
                away = 0.;
                by.y = (1. - comes) * 0.5 * z * power;
                scale = Vec2::splat(1. + 0.04 * power * on * (-3. * (t - w.until).max(0.)).exp());
                alpha = comes * lerp(0.34, 1., on)
            }
        }
        // A held note grows, and its letters sway.
        let hold = w.hold(t, 0.5, 3.);
        scale = scale * (1. + 0.09 * hold * power);
        by.y += (t * 7. - k as f32 * 0.8).sin() * hold * z * 0.035 * power;
        // They leave the way they are going.
        let e = part((t - self.leaves(line)).max(0.) / 0.32);
        if e > 0. {
            let go = e * e * power;
            match layout {
                Slide => (by.x, lean) = (by.x - side * 2.2 * z * go, lean + side * 0.25 * go),
                Zoom => scale = scale * (1. + 0.7 * go),
                Letters => (scale.y, by.y) = ((scale.y * (e * FRAC_PI_2).cos()).max(0.02), by.y - 0.3 * z * go),
                _ => by.y -= 0.8 * z * go,
            }
            alpha *= 1. - smooth(e)
        }
        let at = w.at + by + vec2((u.center - w.wide * 0.5) * scale.x, 0.);
        // What flies out of the line as a whole does so from its middle.
        let at = if e > 0. && layout == Zoom { at + w.at * (0.35 * e * e * power) } else { at };
        (Pose { scale, lean, glow: 0.25 * alpha + 0.75 * hold, ..Pose::new(at, 1., WHITE.alpha(alpha.clamp(0., 1.))) }, away.clamp(0., 1.))
    }
    pub(super) fn studio(&mut self, ui: &mut Ui, n: usize) {
        let (t, power) = (self.t, self.power);
        if self.row(n).line.is_none() {
            self.dots(ui, n, self.b.center())
        }
        for i in n.saturating_sub(1)..=n {
            let Some(line) = self.row(i).line else { continue };
            if t > self.leaves(i) + 0.4 {
                continue;
            }
            let words = self.row(i).words.len();
            let sung = self.row(i).words.last().map_or(0., |w| w.from as f32 / 1000.) - self.begins(i);
            let layout = match self.s.look.style {
                Style::Stack => Stack,
                Style::Slide => Slide,
                Style::Zoom => Zoom,
                Style::Letters => Letters,
                _ => Layout::choose(line, words, sung),
            };
            let spots = self.filled(ui, i, layout);
            // One word of every line, and those that are held, have a color.
            let main = spots.iter().max_by_key(|w| (w.held, w.units.len(), w.n)).map(|w| w.n);
            // Some lines stand at an angle, and all come a little closer.
            let seed = line as u64;
            let tilt = if chance(seed, 11) < 0.35 && layout != Flow { sway(seed, 12) * 0.06 } else { 0. };
            let since = (t - self.begins(i)).clamp(0., 8.);
            self.cam = Camera { screen: self.b.center(), look: Vec2::ZERO, zoom: 1. + (0.007 * since + 0.018 * self.s.beat) * power, turn: tilt * power };
            let mut p = ui.painter();
            for w in &spots {
                if layout != Flow && t < w.from - 0.06 {
                    continue;
                }
                let hot = Some(w.n) == main || w.held;
                let color = if hot { self.s.accent } else { WHITE };
                let on = if layout == Flow { smooth((t - w.from + 0.05) / 0.2) } else { 1. };
                let ink = |q: Pose, much: f32| Pose { color: WHITE.lerp(color, on).alpha(q.color.a * much), ..q };
                if matches!(layout, Stack | Slide | Zoom) && t - w.from < 0.7 {
                    for (late, much) in TRAIL {
                        self.letters(&mut p, w, |u, k| {
                            let (q, away) = self.placed(layout, i, w, (u, k), t - late);
                            Pose { glow: 0., ..ink(q, much * (away * PI).min(1.)) }
                        })
                    }
                }
                self.letters(&mut p, w, |u, k| {
                    let q = ink(self.placed(layout, i, w, (u, k), t).0, 1.);
                    Pose { glow: if hot { q.glow * on } else { 0. }, ..q }
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lines_next_to_each_other_differ() {
        for (words, seconds) in [(1, 2.), (6, 3.), (14, 5.), (6, 1.)] {
            for i in 0..200 {
                assert_ne!(Layout::choose(i, words, seconds), Layout::choose(i + 1, words, seconds))
            }
        }
        let all: Vec<_> = (0..40).map(|i| Layout::choose(i, 6, 3.)).collect();
        assert!([Stack, Slide, Zoom, Letters].iter().all(|l| all.contains(l)));
    }
    #[test]
    fn rows_are_about_as_wide_as_each_other() {
        assert_eq!(rows(&[1.; 6], 3), [0, 2, 4]);
        assert_eq!(rows(&[5., 1., 1., 1., 1., 1.], 2), [0, 1]);
        assert_eq!(rows(&[2.], 4), [0]);
        assert_eq!(rows(&[], 2), [0])
    }
    #[test]
    fn sizes_repeat() {
        let all: std::collections::BTreeSet<u32> = (200..1200).map(|n| step(n as f32 * 0.1) as u32).collect();
        assert!(all.len() < 50, "{}", all.len());
        assert!((20..200).all(|n| step(n as f32) <= n as f32 + 0.5), "never larger than what fits")
    }
}
