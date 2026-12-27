//! Big lyrics as a show: words on a vine, written in stardust, slammed down, rushing by or liquid.
//!
//! Everything follows from the time of the song, so a pause holds it still and a seek is right at
//! once. The dust of held notes and the letters of a vine were inspired by KaraokeText (WillSuo) and
//! LyricalStudio, both MIT. None of their code is used. What is in `studio` follows the latter closely.
use super::*;
use rust_glass::{
    geometry::{lerp, smoothstep},
    paint::{Feather, Loose, Painter},
    text::TextLayout,
};
use std::{collections::HashMap, f32::consts::TAU, rc::Rc};
use sung::{Row, Word};
use wording::{chance, set, sway, LyricLook, Piece, Style};

mod studio;

/// A word this long is held, in seconds.
const HELD: f32 = 0.85;

fn smooth(x: f32) -> f32 {
    smoothstep(0., 1., x)
}
fn part(x: f32) -> f32 {
    x.clamp(0., 1.)
}
/// Goes from 0 to 1 and swings past it. `w` is how fast it swings, `d` how soon it rests.
fn spring(t: f32, w: f32, d: f32) -> f32 {
    if t <= 0. { 0. } else { 1. - (-d * t).exp() * ((w * t).cos() + d / w * (w * t).sin()) }
}
/// The same without swinging.
fn glide(t: f32, k: f32) -> f32 {
    if t <= 0. { 0. } else { 1. - (-k * t).exp() * (1. + k * t) }
}
/// Letters that are joined, as in Arabic, or stand around each other, as in Hindi, stay together.
fn joined(c: char) -> bool {
    matches!(c, '\u{600}'..='\u{8ff}' | '\u{900}'..='\u{dff}' | '\u{e00}'..='\u{eff}' | '\u{1780}'..='\u{17ff}' | '\u{fb50}'..='\u{feff}')
}

/// A letter of a word.
#[derive(Clone, Debug)]
struct Unit {
    byte: usize,
    /// Its middle, from the left of the word.
    center: f32,
    /// How far into the word it is, in the direction it is read.
    along: f32,
    /// When it is sung.
    at: f32,
}
/// A word, when it is sung and where it lies, from the middle of the stage.
#[derive(Clone, Debug)]
struct Spot {
    n: usize,
    /// Tells the words of a song apart.
    id: u64,
    from: f32,
    until: f32,
    held: bool,
    laid: Rc<TextLayout>,
    units: Rc<Vec<Unit>>,
    at: Vec2,
    wide: f32,
    size: f32,
    row: usize,
}
impl Spot {
    fn new(word: &Word, n: usize, row: &Row, laid: Rc<TextLayout>, text: &str, size: f32, id: u64, line: bool, rtl: bool) -> Self {
        let own = &text[word.start..word.end];
        // Lit line by line, the words still come one after the other.
        let begin = row.from as f32 / 1000. + n as f32 * 0.07;
        let (from, until) = if line { (begin, begin + 0.3) } else { (word.from as f32 / 1000., word.until as f32 / 1000.) };
        let held = until - from >= HELD;
        let wide = laid.size.x.max(1.);
        let mut units: Vec<Unit> = Vec::new();
        let whole = own.chars().any(joined);
        for (byte, c) in own.char_indices() {
            if whole && !units.is_empty() {
                break;
            }
            let end = if whole { own.len() } else { byte + c.len_utf8() };
            let Some((a, b)) = laid.span(byte, end) else { continue };
            let center = (a + b) * 0.5;
            let x = if rtl { 1. - center / wide } else { center / wide };
            let at = if line { from } else { sung::reached(word, &laid, x) / 1000. };
            units.push(Unit { byte, center, along: x, at })
        }
        Self { n, id, from, until, held, wide, laid, units: Rc::new(units), at: Vec2::ZERO, size, row: 0 }
    }
    /// How much of a held note is there at `t`. It fades out by `fade`.
    fn hold(&self, t: f32, rise: f32, fade: f32) -> f32 {
        if !self.held || t < self.from { 0. } else { smooth((t - self.from) / rise) * (-fade * (t - self.until).max(0.)).exp() }
    }
}

/// How one letter is drawn.
#[derive(Clone, Copy, Debug)]
struct Pose {
    at: Vec2,
    scale: Vec2,
    turn: f32,
    lean: f32,
    color: Color,
    glow: f32,
}
impl Pose {
    fn new(at: Vec2, scale: f32, color: Color) -> Self {
        Self { at, scale: Vec2::splat(scale), turn: 0., lean: 0., color, glow: 0. }
    }
}
/// From the stage to the screen.
#[derive(Clone, Copy, Debug)]
struct Camera {
    screen: Vec2,
    /// What of the stage is in the middle.
    look: Vec2,
    zoom: f32,
    turn: f32,
}
impl Camera {
    fn on(&self, p: Vec2) -> Vec2 {
        let (d, (sin, cos)) = ((p - self.look) * self.zoom, self.turn.sin_cos());
        self.screen + vec2(d.x * cos - d.y * sin, d.x * sin + d.y * cos)
    }
}

/// A word on the vine. Its place is in `spot`.
#[derive(Clone, Debug)]
struct Leaf {
    spot: Spot,
    turn: f32,
    /// It hangs next to the one before, not below it.
    beside: bool,
}
thread_local! {
    /// Where the ink of a word is, by its text, font and size.
    static INK: std::cell::RefCell<HashMap<(String, Option<&'static str>, u32), Rc<Vec<(usize, Vec2)>>>> = Default::default();
}

/// What all shows need to know.
pub struct Show<'a> {
    pub laid: &'a Rc<Vec<(Row, f32)>>,
    pub lyrics: &'a lyrics::Lyrics,
    pub look: LyricLook,
    /// Lines are lit at once.
    pub line: bool,
    pub accent: Color,
    pub other: Color,
    pub halo: ImageId,
    /// The last beat, from 0 to 1.
    pub beat: f32,
    pub now: u64,
}
struct Stage<'a> {
    s: &'a Show<'a>,
    b: Rect,
    t: f32,
    base: f32,
    power: f32,
    glow: f32,
    cam: Camera,
}

/// Draws the song at `now` into `b`. `base` is how large its words are.
pub fn show(ui: &mut Ui, b: Rect, base: f32, s: &Show) {
    // In a small box, words that leave need some room to fade.
    let edge = if b.height() < 120. { b.height() * 0.2 } else { (b.height() * 0.05).min(30.) };
    let mask = ui.painter().add_mask(b, 0., false, Feather { left: edge, right: edge, top: edge, bottom: edge });
    let (old, clip) = (std::mem::replace(&mut ui.mask, mask), ui.clip);
    ui.clip = clip.intersect(b);
    let mut stage = Stage {
        s,
        b,
        t: s.now as f32 / 1000.,
        base,
        // What the sliders are set to at first counts as 1.
        power: s.look.motion / 0.6,
        glow: s.look.glow / 0.6,
        cam: Camera { screen: b.center(), look: Vec2::ZERO, zoom: 1., turn: 0. },
    };
    let n = s.laid.partition_point(|r| r.0.from <= s.now).saturating_sub(1);
    match s.look.style {
        Style::Vine => stage.vine(ui, n),
        Style::Stardust => stage.stardust(ui, n),
        Style::Slam => stage.slam(ui, n),
        Style::Tunnel => stage.tunnel(ui, n),
        Style::Studio | Style::Stack | Style::Slide | Style::Zoom | Style::Letters => stage.studio(ui, n),
        _ => stage.liquid(ui, n),
    }
    (ui.mask, ui.clip) = (old, clip)
}

impl Stage<'_> {
    fn row(&self, n: usize) -> &Row {
        &self.s.laid[n].0
    }
    fn begins(&self, n: usize) -> f32 {
        self.row(n).from as f32 / 1000.
    }
    /// When a line has to go, so that the next one finds the stage empty.
    fn leaves(&self, n: usize) -> f32 {
        let row = self.row(n);
        let last = row.words.last();
        let (sung, until) = last.map_or((self.begins(n), row.until as f32 / 1000.), |w| (w.from as f32 / 1000., w.until as f32 / 1000.));
        let next = self.s.laid.get(n + 1).map_or(f32::MAX, |r| r.0.from as f32 / 1000.);
        (next - ((next - sung) * 0.35).clamp(0.02, 0.3)).min(until + 1.5)
    }
    /// Whether a line is read from the right. A song can have lines of both kinds.
    fn rtl(&self, n: usize) -> bool {
        let first = self.row(n).line.and_then(|i| self.s.lyrics.lines[i].words.chars().find(|c| c.is_alphabetic()));
        first.map_or(self.s.lyrics.is_rtl, |c| matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}'))
    }
    /// The words of a line, as large as fits.
    fn spots(&self, ui: &mut Ui, n: usize, size: f32) -> Vec<Spot> {
        let row = self.row(n);
        let Some(i) = row.line else { return Vec::new() };
        let text = &self.s.lyrics.lines[i].words;
        let rtl = self.rtl(n);
        let room = vec2(self.b.width() * 0.9, self.b.height() * 0.68);
        // Sizes in steps, or every line would bring letters of its own to the atlas.
        let (pieces, size): (Vec<Piece>, f32) = set(ui, &row.words, text, room, size.round(), i as u64, &self.s.look, rtl);
        pieces
            .into_iter()
            .map(|p| {
                let at = p.at + p.laid.size * 0.5;
                let spot = Spot::new(&row.words[p.word], p.word, row, p.laid, text, size, (i * 131 + p.word) as u64, self.s.line, rtl);
                Spot { at, row: p.row, ..spot }
            })
            .collect()
    }
    fn dots(&self, ui: &mut Ui, n: usize, at: Vec2) {
        let row = self.row(n);
        let part = self.s.now.saturating_sub(row.from) as f32 / (row.until - row.from).max(1) as f32;
        let comes = spring(self.t - self.begins(n), 11., 7.);
        let breath = 1. + 0.12 * self.power * (self.t * 3.).sin();
        verse::dots(ui, at, self.base * breath, part, comes.max(0.) * (1. - smooth((part - 0.96) / 0.04)), Color::white(0.35), false)
    }
    /// Draws a word, each letter as `pose` wants it.
    fn letters(&self, p: &mut Painter, w: &Spot, pose: impl Fn(&Unit, usize) -> Pose) {
        let poses: Vec<Pose> = w.units.iter().enumerate().map(|(k, u)| pose(u, k)).collect();
        let cam = self.cam;
        let mut pass = |by: Vec2, tint: &dyn Fn(&Pose) -> Color| {
            p.text_loose(&w.laid, |byte| {
                let k = w.units.partition_point(|u| u.byte <= byte).checked_sub(1)?;
                let (u, q) = (&w.units[k], &poses[k]);
                let scale = q.scale * cam.zoom;
                Some(Loose { center: u.center, at: cam.on(q.at) + by * (w.size * scale.y), scale, turn: q.turn + cam.turn, lean: q.lean, color: tint(q) })
            })
        };
        // Light around letters is the letters again, faint and moved a little to all sides.
        if poses.iter().any(|q| q.glow > 0.02) {
            for (count, far, much) in [(10, 0.13, 0.05), (8, 0.07, 0.085), (6, 0.03, 0.12)] {
                for k in 0..count {
                    let (sin, cos) = (k as f32 / count as f32 * TAU + far * 9.).sin_cos();
                    pass(vec2(cos, sin) * far, &|q| self.s.accent.lerp(WHITE, 0.25).alpha((much * q.glow * self.glow).min(0.5) * q.color.a))
                }
            }
        }
        pass(Vec2::ZERO, &|q| q.color)
    }
    /// Soft light around a place on the stage.
    fn light(&self, p: &mut Painter, at: Vec2, size: Vec2, color: Color) {
        p.image(Rect::from_center_size(self.cam.on(at), size * self.cam.zoom), 0., self.s.halo, UV, color)
    }
    /// A star with four rays.
    fn glint(&self, p: &mut Painter, at: Vec2, r: f32, color: Color) {
        if color.a < 0.01 || r < 0.4 {
            return;
        }
        let c = self.cam.on(at);
        for (long, wide, much) in [(1., 0.02, 0.5), (0.62, 0.055, 0.6), (0.3, 0.11, 0.9)] {
            let color = color.fade(much);
            p.line(c - vec2(r * long, 0.), c + vec2(r * long, 0.), (r * wide).max(0.6), color);
            p.line(c - vec2(0., r * long), c + vec2(0., r * long), (r * wide).max(0.6), color)
        }
    }

    // ----- vine -----

    /// Where every word of the song grows.
    fn plant(&self, ui: &mut Ui) -> Rc<Vec<Leaf>> {
        let s = self.s;
        let id = Id::new(("vine", Rc::as_ptr(s.laid) as usize, self.base.to_bits(), (self.b.width().to_bits(), self.b.height().to_bits()), (s.look.family(), s.look.spacing.to_bits(), s.line)));
        if let Some(found) = ui.ctx.try_get::<Rc<Vec<Leaf>>>(id) {
            return found;
        }
        let u = self.base.min(self.b.height() * 0.3) * 0.95;
        let mut out: Vec<Leaf> = Vec::new();
        let mut dir = 1.;
        for (line, (row, _)) in s.laid.iter().enumerate() {
            let Some(i) = row.line else { continue };
            let text = &s.lyrics.lines[i].words;
            // Single signs, as in Chinese, make longer rows.
            let rtl = self.rtl(line);
            let short = row.words.iter().map(|w| text[w.start..w.end].chars().count()).sum::<usize>() < row.words.len() * 2;
            let each = if short { 7 } else { 3 };
            for (n, w) in row.words.iter().enumerate() {
                let seed = (line * 131 + n) as u64;
                let held = !s.line && (w.until - w.from) as f32 / 1000. >= HELD;
                let mut size = (u * if held { 1.5 } else { 0.74 + 0.46 * chance(seed, 1) }).round();
                let style = |size| TextStyle::new(size).weight(Weight::Bold).family(s.look.family());
                let mut laid = ui.layout_text(&text[w.start..w.end], &style(size));
                if laid.size.x > self.b.width() * 0.8 {
                    size = (size * self.b.width() * 0.8 / laid.size.x).floor().max(10.);
                    laid = ui.layout_text(&text[w.start..w.end], &style(size))
                }
                let mut spot = Spot::new(w, n, row, laid, text, size, seed, s.line, rtl);
                let mut beside = false;
                if let Some(p) = out.last().map(|l| &l.spot) {
                    beside = n % each != 0;
                    spot.at = if beside {
                        p.at + vec2(dir * ((p.wide + spot.wide) * 0.5 + u * 1.05 * s.look.spacing), u * (0.22 + 0.5 * chance(seed, 2)))
                    } else {
                        dir = if rtl { -1. } else { 1. } * if (n / each + line) % 2 == 0 { 1. } else { -1. };
                        p.at + vec2(dir * (p.wide * 0.3 + spot.wide * 0.35 + u * 0.4), (p.size + spot.size) * 0.62 + u * 0.95 * s.look.spacing)
                    }
                }
                out.push(Leaf { spot, turn: sway(seed, 4) * 0.14, beside })
            }
        }
        let out = Rc::new(out);
        ui.ctx.set(id, out.clone());
        out
    }
    fn vine(&mut self, ui: &mut Ui, n: usize) {
        let vine = self.plant(ui);
        let (t, power, base) = (self.t, self.power, self.base);
        let Some(first) = vine.first() else { return self.dots(ui, n, Vec2::ZERO) };
        let now = vine.partition_point(|l| l.spot.from <= t).saturating_sub(1);
        // The view glides from word to word. Those long gone have moved it already.
        let start = now.saturating_sub(14);
        let zoom = |l: &Leaf| if l.spot.held { 1.12 } else { 0.98 };
        let (mut look, mut turn, mut near) = (vine[start].spot.at, vine[start].turn, zoom(&vine[start]));
        for k in start + 1..vine.len().min(now + 4) {
            let (a, c) = (&vine[k - 1], &vine[k]);
            let go = glide(t - c.spot.from + 0.16, 7.5);
            look += (c.spot.at - a.spot.at) * go;
            turn += (c.turn - a.turn) * go;
            near += (zoom(c) - zoom(a)) * go
        }
        look += vec2((t * 0.9).sin() * 0.12, (t * 0.7).cos() * 0.1) * (base * power);
        self.cam = Camera { screen: self.b.center(), look, zoom: near * (1. + 0.05 * self.s.beat * power), turn: -turn * power * 0.8 };
        if self.row(n).line.is_none() {
            let at = if t < first.spot.from { first.spot.at } else { vine[now].spot.at + vec2(0., vine[now].spot.size * 1.5) };
            self.dots(ui, n, self.cam.on(at))
        }
        let accent = self.s.accent;
        let mut p = ui.painter();
        for k in now.saturating_sub(10)..vine.len().min(now + 3) {
            let (leaf, w) = (&vine[k], &vine[k].spot);
            let d = t - w.from + 0.1;
            if d < -0.25 {
                break;
            }
            let age = now as f32 - k as f32;
            let dim = if age <= 0. { 1. } else { (1. - age * 0.13).max(0.12) } * (1. - smooth(age - 9.));
            if let Some(q) = k.checked_sub(1).map(|k| &vine[k].spot) {
                let grown = smooth((d + 0.25) / 0.38);
                let side = if leaf.beside { (w.at.x - q.at.x).signum() } else { 0. };
                let (a, c, bend) = if leaf.beside {
                    (q.at + vec2(side * (q.wide * 0.5 + base * 0.12), 0.), w.at - vec2(side * (w.wide * 0.5 + base * 0.14), 0.), vec2(side * base * 0.3, -base * 0.25))
                } else {
                    (q.at + vec2(0., q.size * 0.66), w.at - vec2(0., w.size * 0.7), vec2(sway(w.id, 6) * base * 0.7, base * 0.75))
                };
                self.branch(&mut p, [a, a + bend, c - bend, c], grown, dim);
                let bud = spring(d - 0.02, 16., 7.) * base * 0.075 * self.cam.zoom;
                if grown > 0.98 && bud > 0. {
                    let c = Rect::from_center_size(self.cam.on(c), Vec2::splat(bud * 2.));
                    p.fill(c, bud, self.s.other.lerp(WHITE, 0.15).fade(dim))
                }
            }
            if d < 0. {
                continue;
            }
            let hold = w.hold(t, 0.4, 4.);
            let (sin, cos) = (leaf.turn * power).sin_cos();
            let (count, mid) = (w.units.len(), w.units.len() as f32 * 0.5 - 0.5);
            if hold > 0.02 {
                self.light(&mut p, w.at, vec2(w.wide * 1.7, w.size * 3.4), accent.fade(0.34 * hold * self.glow))
            }
            self.letters(&mut p, w, |u, i| {
                let e = d - i as f32 * (0.028f32).min(0.25 / count as f32);
                let s = spring(e, 17., 8.).max(0.);
                let y = (1. - s) * w.size * 0.7 + (t * 7. - i as f32 * 0.8).sin() * hold * w.size * 0.07 * power;
                let x = u.center - w.wide * 0.5 + (i as f32 - mid) * hold * w.size * 0.035;
                let color = if age <= 0. && w.held { accent.lerp(WHITE, 0.2) } else { WHITE };
                Pose {
                    turn: leaf.turn * power + (-4. * e).exp() * (13. * e).sin() * 0.5 * power,
                    glow: if age <= 0. { 0.4 + 0.6 * hold } else { 0. },
                    ..Pose::new(w.at + vec2(x * cos - y * sin, x * sin + y * cos), s * (1. + 0.08 * hold), color.alpha(dim * smooth(e / 0.07)))
                }
            })
        }
    }
    /// A curved branch, drawn up to `grown`. It is many round dabs close together: lines with round
    /// ends would show where they meet once they are faint.
    fn branch(&self, p: &mut Painter, [a, b, c, d]: [Vec2; 4], grown: f32, dim: f32) {
        if grown <= 0. {
            return;
        }
        let r = (self.base * 0.024).max(0.9);
        let long = ((b - a).length() + (c - b).length() + (d - c).length() + (d - a).length()) * 0.5;
        let count = (long / (r * 0.7)).clamp(8., 420.) as usize;
        // Three dabs lie on each other everywhere.
        let color = self.s.accent.lerp(WHITE, 0.15).fade(1. - (1. - 0.85 * dim).powf(1. / 3.));
        for k in 0..=(count as f32 * grown) as usize {
            let t = k as f32 / count as f32;
            let u = 1. - t;
            let at = a * (u * u * u) + b * (3. * u * u * t) + c * (3. * u * t * t) + d * (t * t * t);
            let r = r * (0.65 + 0.7 * (t * std::f32::consts::PI).sin()) * self.cam.zoom;
            p.fill(Rect::from_center_size(self.cam.on(at), Vec2::splat(r * 2.)), r, color)
        }
    }

    // ----- stardust -----

    fn ink(&self, ui: &mut Ui, n: usize, w: &Spot) -> Rc<Vec<(usize, Vec2)>> {
        let Some(i) = self.row(n).line else { return Default::default() };
        let word = &self.row(n).words[w.n];
        let key = (self.s.lyrics.lines[i].words[word.start..word.end].to_owned(), self.s.look.family(), w.size.to_bits());
        INK.with_borrow_mut(|all| {
            if all.len() > 300 {
                all.clear()
            }
            all.entry(key).or_insert_with(|| Rc::new(ui.ctx.text.ink(&w.laid, 0.055))).clone()
        })
    }
    fn stardust(&mut self, ui: &mut Ui, n: usize) {
        let (t, power, b) = (self.t, self.power, self.b);
        let (accent, other) = (self.s.accent, self.s.other);
        let pale = accent.lerp(WHITE, 0.55);
        let mut p = ui.painter();
        for i in 0..170u64 {
            let far = 0.3 + 0.7 * chance(i, 23);
            let x = (chance(i, 21) + t * 0.007 * far * power).fract() - 0.5;
            let at = vec2(x * b.width() * 1.05, (chance(i, 22) - 0.5) * b.height() * 1.05 + (t * 0.4 + i as f32).sin() * 4.);
            let light = 0.35 + 0.65 * (0.5 + 0.5 * (t * (1. + chance(i, 24) * 2.) + i as f32).sin());
            let c = Rect::from_center_size(self.cam.on(at), Vec2::splat(far * 1.8));
            p.fill(c, far * 0.9, if i % 4 == 0 { other } else { pale }.fade(light * 0.7 * far));
            if i % 23 == 0 {
                self.glint(&mut p, at, 8. * far * light, pale.fade(light * 0.8))
            }
        }
        drop(p);
        if self.row(n).line.is_none() {
            self.dots(ui, n, b.center())
        }
        let mut comet = None;
        for i in n.saturating_sub(1)..(n + 2).min(self.s.laid.len()) {
            let (begins, leaves) = (self.begins(i), self.leaves(i));
            if t < begins - 0.9 || t > leaves + 1.7 {
                continue;
            }
            let spots = self.spots(ui, i, self.base * 1.12);
            let mut before: Option<Vec2> = None;
            for w in &spots {
                let ink = self.ink(ui, i, w);
                let (size, born) = (w.size, t - w.from);
                let hold = w.hold(t, 0.4, 3.5);
                let there = 1. - smooth((t - leaves) / 0.4);
                let mut p = ui.painter();
                // The words are also stars of a constellation.
                let node = w.at + vec2(w.wide * (chance(w.id, 7) - 0.5), -size * (0.55 + 0.45 * chance(w.id, 8)));
                if let Some(from) = before.filter(|_| there > 0.) {
                    let to = from.lerp(node, smooth((born + 0.12) / 0.3));
                    if born > -0.12 {
                        p.line(self.cam.on(from), self.cam.on(to), 0.9, pale.fade(0.38 * there))
                    }
                }
                before = Some(node);
                if born > 0. {
                    let flare = (-4. * born).exp();
                    self.glint(&mut p, node, size * (0.14 + 0.4 * flare), WHITE.fade(there * (0.6 + 0.4 * (t * 4. + w.id as f32).sin())))
                }
                if born >= 0. && t < w.until + 0.04 {
                    let on = w.units.iter().rev().find(|u| u.at <= t);
                    let next = w.units.iter().find(|u| u.at > t);
                    let edge = |x: f32| (x, if x == 0. { w.from } else { w.until });
                    let (a, c) = (on.map_or(edge(0.), |u| (u.along, u.at)), next.map_or(edge(1.), |u| (u.along, u.at)));
                    let x = lerp(a.0, c.0, part((t - a.1) / (c.1 - a.1).max(0.01)));
                    let x = if self.rtl(i) { 0.5 - x } else { x - 0.5 };
                    comet = Some((w.at + vec2(x * w.wide, (t * 9.).sin() * size * 0.12), size, self.rtl(i)))
                }
                for (k, (byte, dot)) in ink.iter().enumerate() {
                    let k = k as u64 + w.id * 997;
                    let come = (begins - 0.75).max(w.from - 1.15) + chance(k, 1) * 0.55;
                    let d = t - come;
                    if d < 0. {
                        continue;
                    }
                    let to = w.at + *dot - vec2(w.wide * 0.5, 0.);
                    let go = glide(d, 6.5);
                    let (sin, cos) = (chance(k, 2) * TAU).sin_cos();
                    let far = (0.25 + 0.75 * chance(k, 3)) * b.width() * 0.42;
                    let from = vec2(cos * far + b.width() * 0.1 * sway(w.id, 1), sin * far * 0.55);
                    let way = (to - from).normalized();
                    let bow = (go * std::f32::consts::PI).sin() * size * 2.2 * power * if k % 2 == 0 { 1. } else { -1. };
                    let mut at = from.lerp(to, go) + vec2(-way.y, way.x) * bow;
                    let sung = w.units[..w.units.partition_point(|u| u.byte <= *byte)].last().map_or(w.from, |u| u.at);
                    let e = t - sung;
                    let flash = if e > 0. { (-5. * e).exp() } else { 0. };
                    let twinkle = 0.55 + 0.45 * (t * (3. + chance(k, 5) * 5.) + k as f32).sin();
                    let mut a = smooth(d / 0.3) * lerp(0.8, if e > 0. { 0.35 } else { 0.8 }, go) * twinkle + flash * 0.7;
                    let r = size * lerp(0.02, 0.036, chance(k, 6)) * (1. + flash * 1.3);
                    if hold > 0. && k % 4 == 0 {
                        // Sparks rise from a held note as long as it is held.
                        let cycle = (t * 0.75 + chance(k, 8)).fract();
                        let q = (1. - (1. - cycle).powi(2)) * hold * power;
                        at += vec2((dot.x / w.wide - 0.5) * 1.6 + sway(k, 9) * 0.5, dot.y / size + sway(k, 10) * 0.7) * (size * 1.8 * q);
                        a = lerp(a, 1.1 * (1. - cycle), hold);
                        if k % 48 == 0 {
                            self.glint(&mut p, at, size * 0.18 * (1. - cycle), pale.fade(part(a * hold)))
                        }
                    }
                    let out = t - leaves - (w.at.x / b.width() + 0.42) * 0.35 - chance(k, 11) * 0.3;
                    if out > 0. {
                        let q = out * (1. + chance(k, 12));
                        at += vec2(q * b.width() * 0.13 + (q * 4. + dot.y / size * 5. + (k % 7) as f32).sin() * size * 0.5 * q, -q * q * b.height() * 0.17 + (q * 3.4 + dot.x / size * 4.).cos() * size * 0.7 * q);
                        a = (a + 0.35 * (-3. * out).exp()) * (1. - smooth(out / 1.15))
                    }
                    if a > 0.02 {
                        let color = if k % 7 == 0 { other } else if k % 3 == 0 { accent } else { WHITE };
                        p.fill(Rect::from_center_size(self.cam.on(at), Vec2::splat(r)), r * 0.5, color.fade(part(a)))
                    }
                }
                let mid = w.units.len() as f32 * 0.5 - 0.5;
                if hold > 0.02 && there > 0. {
                    self.light(&mut p, w.at, vec2(w.wide * 1.8, size * 3.6), accent.fade(0.3 * hold * there * self.glow))
                }
                self.letters(&mut p, w, |u, k| {
                    let e = t - u.at;
                    let out = t - leaves - (w.at.x / b.width() + 0.42) * 0.35;
                    let flash = (-4.5 * e.max(0.)).exp();
                    let hop = -(part(e / 0.45) * std::f32::consts::PI).sin() * 0.07 * power + (t * 5. - k as f32 * 0.8).sin() * 0.05 * hold * power;
                    let at = w.at + vec2(u.center - w.wide * 0.5 + (k as f32 - mid) * size * 0.045 * hold, hop * size);
                    let color = if w.held { WHITE.lerp(accent, 0.25) } else { WHITE };
                    let a = if e < -0.02 { 0. } else { smooth((e + 0.02) / 0.14) * (1. - smooth(out / 0.3)) };
                    Pose { glow: flash.max(hold * 0.9), ..Pose::new(at, 1. + hold * 0.1 + flash * 0.06, color.alpha(a)) }
                })
            }
        }
        if let Some((at, size, rtl)) = comet {
            let mut p = ui.painter();
            let back = if rtl { 1. } else { -1. };
            for i in (1..15).rev() {
                let i = i as f32;
                let r = size * 0.07 * (1. - i / 16.);
                let c = self.cam.on(at + vec2(back * i * size * 0.085, (i * 0.5 + t * 9.).sin() * size * 0.03));
                p.fill(Rect::from_center_size(c, Vec2::splat(r * 2.)), r, if i as u32 % 2 == 0 { WHITE } else { pale }.fade((1. - i / 15.) * 0.5))
            }
            self.light(&mut p, at, Vec2::splat(size * 2.), pale.fade(0.75));
            self.glint(&mut p, at, size * (0.5 + 0.1 * (t * 30.).sin()), WHITE)
        }
    }

    // ----- slam -----

    fn slam(&mut self, ui: &mut Ui, n: usize) {
        let (t, power, b) = (self.t, self.power, self.b);
        let first = n.saturating_sub(1);
        let lines: Vec<(usize, Vec<Spot>)> = (first..=n).map(|i| (i, self.spots(ui, i, self.base * 1.22))).collect();
        // Every word that lands shakes the view.
        let mut jolt = 0.;
        for w in lines.iter().flat_map(|l| &l.1) {
            let d = t - w.from - 0.07;
            if d > 0. && d < 0.5 {
                jolt += (-11. * d).exp() * if w.held { 1.6 } else { 0.7 }
            }
        }
        let shake = vec2((t * 91.).sin(), (t * 77.).cos()) * (jolt * self.base * 0.08 * power);
        self.cam = Camera { screen: b.center() + shake, look: Vec2::ZERO, zoom: 1. + (jolt * 0.03 + self.s.beat * 0.02) * power, turn: (t * 63.).sin() * jolt * 0.012 * power };
        if self.row(n).line.is_none() {
            self.dots(ui, n, b.center())
        }
        let accent = self.s.accent;
        let mut p = ui.painter();
        for (i, spots) in &lines {
            let gone = (t - self.leaves(*i)).max(0.);
            if gone > 0.9 {
                continue;
            }
            for w in spots {
                let d = t - w.from + 0.07;
                if d < 0. {
                    continue;
                }
                let (z, land) = (w.size, d - 0.13);
                let drop = part(d / 0.13);
                let squash = if land > 0. { (-9. * land).exp() * (24. * land).cos() * 0.22 * power } else { 0. };
                let (mut at, mut turn) = (w.at, sway(w.id, 3) * 0.05 * power);
                for q in spots.iter().filter(|q| q.n > w.n) {
                    let e = t - q.from - 0.06;
                    if e > 0. && e < 1. {
                        let away = w.at - q.at;
                        let swing = (-7. * e).exp() * (15. * e).sin();
                        at += away.normalized() * (swing * z * 0.24 * power * (z * 2.4 / (away.length() + z)));
                        turn += sway(w.id, q.id) * swing * 0.12 * power
                    }
                }
                let time = w.until - w.from;
                let hold = if w.held && t < w.until { part((t - w.from - 0.2) / time) } else { 0. };
                let mut scale = lerp(1. + 2.6 * power, 1., drop * drop);
                if w.held {
                    scale *= 1. + 0.16 * power * if t < w.until { smooth(hold) } else { (-8. * (t - w.until)).exp() }
                }
                let mut a = smooth(d / 0.08);
                if gone > 0. {
                    let e = (gone - w.n as f32 * 0.02).max(0.);
                    at += vec2(sway(w.id, 8) * e * b.width() * 0.35, e * e * b.height() * 1.9 - e * z * 1.6);
                    turn += sway(w.id, 9) * e * 3.2;
                    a *= 1. - smooth((e - 0.18) / 0.3)
                }
                let hot = if t < w.until { 1. } else { (-5. * (t - w.until)).exp() };
                let color = if w.held || w.n % 4 == 2 { accent } else { WHITE };
                if land > 0. && land < 0.55 && gone == 0. {
                    let q = land / 0.55;
                    let ring = vec2(w.wide * (1. + q * 1.1), z * (0.9 + q * 2.2)) * self.cam.zoom;
                    let c = self.cam.on(w.at);
                    p.stroke(Rect::from_center_size(c, ring), ring.y * 0.5, z * 0.07 * (1. - q) + 0.5, color.fade((1. - q) * 0.7));
                    for k in 0..16u64 {
                        let (sin, cos) = (chance(w.id, 50 + k) * TAU).sin_cos();
                        let far = (w.wide * 0.5 + z * 2.2 * chance(k, w.id)) * (1. - (1. - q).powi(3)) * power;
                        let r = z * 0.05 * (1. - q) + 0.5;
                        let at = w.at + vec2(cos * far, sin * far * 0.7 + q * q * z);
                        p.fill(Rect::from_center_size(self.cam.on(at), Vec2::splat(r * 2.)), r, if k % 3 == 0 { self.s.other } else { color }.fade(1. - q))
                    }
                }
                let (sin, cos) = turn.sin_cos();
                let scale = vec2(scale * (1. + squash), scale * (1. - squash));
                self.letters(&mut p, w, |u, k| {
                    let tremble = (t * 46. + k as f32 * 2.).sin() * z * 0.022 * hold * power;
                    let (x, y) = ((u.center - w.wide * 0.5) * scale.x, tremble);
                    Pose {
                        scale,
                        turn,
                        glow: hot * if w.held { 1. } else { 0.4 },
                        ..Pose::new(at + vec2(x * cos - y * sin, x * sin + y * cos), 1., color.alpha(a))
                    }
                })
            }
        }
    }

    // ----- tunnel -----

    fn tunnel(&mut self, ui: &mut Ui, n: usize) {
        let (t, power, b) = (self.t, self.power, self.b);
        let last = self.s.laid.len();
        // One word at a time, as large as fits.
        let mut words: Vec<Spot> = Vec::new();
        for i in n.saturating_sub(1)..(n + 3).min(last) {
            let row = self.row(i);
            let Some(line) = row.line else { continue };
            let text = &self.s.lyrics.lines[line].words;
            for (k, w) in row.words.iter().enumerate() {
                let (from, until) = (w.from as f32 / 1000., w.until as f32 / 1000.);
                if from > t + 2.4 || until < t - 3. && k + 1 < row.words.len() {
                    continue;
                }
                let style = |size: f32| TextStyle::new(size.round()).weight(Weight::Bold).family(self.s.look.family());
                let mut size = (self.base * 1.6).min(b.height() * 0.42).round();
                let mut laid = ui.layout_text(&text[w.start..w.end], &style(size));
                if laid.size.x > b.width() * 0.72 {
                    size = (size * b.width() * 0.72 / laid.size.x).floor().max(10.);
                    laid = ui.layout_text(&text[w.start..w.end], &style(size))
                }
                words.push(Spot::new(w, k, row, laid, text, size, (line * 131 + k) as u64, self.s.line, self.rtl(i)))
            }
        }
        if self.row(n).line.is_none() {
            self.dots(ui, n, b.center())
        }
        self.cam.turn = (t * 0.8).sin() * 0.035 * power;
        let rush = words.iter().filter(|w| w.from < t && t < w.from + 0.6).map(|w| (-7. * (t - w.from)).exp()).sum::<f32>() + self.s.beat * 0.6;
        let accent = self.s.accent;
        let mut p = ui.painter();
        for i in 0..150u64 {
            let (sin, cos) = (chance(i, 31) * TAU).sin_cos();
            let z = (chance(i, 32) - t * 0.34 * power).rem_euclid(1.);
            let far = (0.12 + chance(i, 33) * 0.5) * b.width().max(b.height()) * 0.22;
            let at = |z: f32| self.cam.on(vec2(cos, sin) * (far / (z + 0.06)));
            let color = if i % 5 == 0 { self.s.other } else { accent.lerp(WHITE, 0.6) };
            p.line(at(z), at(z + 0.035 * (1. + rush * 1.4) * power), (1. - z) * 2.4 + 0.3, color.fade((1. - z) * 0.7))
        }
        for i in (0..words.len()).rev() {
            let w = &words[i];
            let lead = w.from - t;
            let next = words.get(i + 1).map_or(f32::MAX, |w| w.from + 0.1);
            let leave = t - w.until.max(w.from + 0.3).min(next);
            if lead > 1.7 || leave > 0.6 {
                continue;
            }
            let hold = if lead < 0. { w.hold(t, 0.5, 6.) } else { 0. };
            let (mut depth, mut a) = if lead > 0. {
                (1. + (lead * lead * 2.2 + lead * 2.6) * power, smooth((1.7 - lead) / 0.7) * lerp(0.85, 0.3, part(lead / 1.2)))
            } else {
                let closer = 0.1 * (1. - (3. * lead).exp()) + if w.held { 0.2 * smooth(-lead / (w.until - w.from)) } else { 0. };
                (1. / (1. + closer), 1.)
            };
            if leave > 0. {
                depth /= 1. + leave * leave * 26. * power + leave * 2.;
                a *= 1. - smooth((leave + 0.03) / 0.36)
            }
            // Those that wait keep clear of the middle.
            let angle = w.id as f32 * 2.4 + 0.6;
            let side = if b.width() > b.height() * 2.5 {
                // Too low for words above each other.
                vec2(if w.n % 2 == 0 { 1. } else { -1. } * b.width() * 0.55, angle.sin() * b.height() * 0.2)
            } else {
                vec2(angle.cos() * b.width() * 0.46, angle.sin() * b.height() * 0.46)
            };
            let off = if lead > 0. { 1. - (-lead * 7.).exp() } else { 0. };
            let go = if leave > 0. { leave * leave * 3. } else { 0. };
            let at = side * (off * 0.75 + go * 2.);
            let turn = sway(w.id, 5) * (off * 0.8 + go) * power;
            let pop = if lead < 0. { (8. * lead).exp() * (-lead * 20.).sin() * 0.14 * power } else { 0. };
            let scale = (1. + pop) / depth;
            let (sin, cos) = turn.sin_cos();
            let place = |u: &Unit, k: usize, shrink: f32| {
                let y = (t * 8. - k as f32 * 0.8).sin() * w.size * 0.05 * hold * power;
                let (x, y) = ((u.center - w.wide * 0.5) * scale * shrink, y * scale * shrink);
                at + vec2(x * cos - y * sin, x * sin + y * cos)
            };
            if leave > 0.02 || lead > 0. && lead < 0.5 {
                for q in 1..4 {
                    let shrink = 1. - q as f32 * 0.05;
                    let color = if q % 2 == 0 { self.s.other } else { accent };
                    self.letters(&mut p, w, |u, k| Pose { turn, ..Pose::new(place(u, k, shrink), scale * shrink, color.alpha(a * 0.18)) })
                }
            }
            if lead < 0. {
                self.light(&mut p, at, vec2(w.wide * 1.7, w.size * 3.2) * scale.min(3.), accent.fade((0.16 + 0.2 * hold) * a * self.glow))
            }
            let color = if w.held { accent.lerp(WHITE, 0.15) } else { WHITE };
            self.letters(&mut p, w, |u, k| {
                let on = if lead > 0. { 1. } else { lerp(0.5, 1., smooth((t - u.at + 0.05) / 0.12)) };
                Pose { turn, glow: if lead < 0. && leave < 0.1 { 0.45 + 0.5 * hold } else { 0. }, ..Pose::new(place(u, k, 1.), scale, color.alpha(a * on)) }
            })
        }
    }

    // ----- liquid -----

    fn liquid(&mut self, ui: &mut Ui, n: usize) {
        let (t, power, b, beat) = (self.t, self.power, self.b, self.s.beat);
        if self.row(n).line.is_none() {
            self.dots(ui, n, b.center())
        }
        let (accent, other) = (self.s.accent, self.s.other);
        let (hue, sat, _) = accent.to_hsv();
        let third = Color::from_hsv(hue + 0.36, sat.max(0.55), 0.95);
        for i in n.saturating_sub(1)..=n {
            let (begins, leaves) = (self.begins(i), self.leaves(i));
            if t > leaves + 0.75 {
                continue;
            }
            let spots = self.spots(ui, i, self.base * 1.15);
            // A letter `ago` seconds ago, and how much it swells.
            let pose = |w: &Spot, u: &Unit, k: usize, ago: f32| {
                let t = t - ago;
                let z = w.size;
                let x = w.at.x + u.center - w.wide * 0.5;
                let across = x / b.width() + 0.42;
                let come = spring(t - begins - across * 0.3 - w.row as f32 * 0.07 + 0.12, 10., 6.5);
                let e = t - u.at;
                let swell = if e < -0.15 { 0. } else { smooth((e + 0.15) / 0.25) * (-4.5 * (t - w.until - 0.05).max(0.)).exp() };
                let long = w.held as u8 as f32;
                let wave = x / z * 1.15 - t * 3.6;
                let mut at = vec2(
                    x + (u.center / w.wide - 0.5) * z * 0.35 * swell * long,
                    w.at.y + (1. - come) * z * 1.5 + (wave + w.row as f32).sin() * z * (0.05 + 0.045 * beat) * power
                        - (part((e + 0.15) / 0.5) * std::f32::consts::PI).sin() * z * 0.17 * power
                        + (t * 9. - k as f32 * 0.95).sin() * z * 0.12 * swell * long * power,
                );
                let big = 0.6 + 0.75 * long;
                let mut scale = vec2(1. + swell * 0.1 * big * power, 1. + swell * 0.26 * big * power + (1. - come) * 0.6);
                let mut a = smooth((t - begins - across * 0.3 - w.row as f32 * 0.07 + 0.12) / 0.18);
                let q = t - leaves - across * 0.14;
                if q > 0. {
                    at.y -= q * q * b.height() * 1.5 + (q * 14. + x / z).sin() * z * q * 1.2;
                    scale = vec2(scale.x * (1. - q * 0.6), scale.y + q * 3. * power);
                    a *= 1. - smooth(q / 0.3)
                }
                scale = scale.max(Vec2::splat(0.05));
                let lean = (1. - come) * -0.7 + wave.cos() * 0.1 * power;
                (Pose { scale, lean, ..Pose::new(at, 1., WHITE.alpha(a)) }, swell, smooth((e + 0.05) / 0.14))
            };
            let mut p = ui.painter();
            for (late, color) in [(0.13, other), (0.075, third), (0.035, accent)] {
                for w in &spots {
                    self.letters(&mut p, w, |u, k| {
                        let (mut q, swell, _) = pose(w, u, k, late * power);
                        q.at.x -= late * w.size * 0.5 * swell;
                        q.color = color.alpha(q.color.a * (0.14 + 0.56 * swell));
                        q
                    })
                }
            }
            for w in &spots {
                self.letters(&mut p, w, |u, k| {
                    let (mut q, swell, on) = pose(w, u, k, 0.);
                    (q.color, q.glow) = (q.color.fade(lerp(0.4, 1., on)), swell * 0.55);
                    q
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn springs_start_at_rest_and_arrive() {
        for f in [|t| spring(t, 14., 8.), |t| glide(t, 7.)] {
            assert_eq!((f(-1.), f(0.)), (0., 0.));
            assert!(f(0.01) < 0.05, "it does not jump");
            assert!((f(3.) - 1.).abs() < 1e-3)
        }
        assert!((0..100).any(|n| spring(n as f32 * 0.01, 14., 8.) > 1.02), "it swings past its end");
    }
    #[test]
    fn the_camera_keeps_what_it_looks_at_in_the_middle() {
        let cam = Camera { screen: vec2(300., 200.), look: vec2(5000., 900.), zoom: 1.4, turn: 0.3 };
        assert_eq!(cam.on(vec2(5000., 900.)), vec2(300., 200.));
        let away = (cam.on(vec2(5010., 900.)) - vec2(300., 200.)).length();
        assert!((away - 14.).abs() < 0.01, "{away}");
    }
}
