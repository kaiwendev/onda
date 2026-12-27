//! How the big lyrics look: their styles besides the usual list, what is behind them, and the panel
//! where the listener chooses.
use super::*;
use rust_glass::{
    geometry::{lerp, smoothstep},
    paint::{Feather, Lit, Painter, Sung},
    text::TextLayout,
    widgets::popup::popup_at,
};
use onda_core::readings::LineReading;
use std::rc::Rc;
use sung::{look_of, looks, Row, Word};

const BLACK: Color = Color::hex(0);
/// How long a line takes to come and to go, in ms.
const COMES: f32 = 240.;
const GOES: f32 = 300.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Style {
    /// All lines below each other.
    #[default]
    Classic,
    /// Words grow on a branch, and the view follows. This and the next ones are in `kinetic`.
    Vine,
    /// Stars gather into words that a comet writes.
    Stardust,
    /// Words crash down and push the others away.
    Slam,
    /// Words come out of the distance and fly by.
    Tunnel,
    /// Letters ride a wave and leave color behind.
    Liquid,
    /// Large words that fill the stage, every line in another of the next four ways.
    Studio,
    /// Rows that build up from below.
    Stack,
    /// Rows that shoot in from the sides.
    Slide,
    /// Words that come from close by.
    Zoom,
    /// Letters that flip over one by one.
    Letters,
    /// One line, its letters at odds with each other, and light around what is sung.
    Glow,
    /// A few words in each row, the rows moved against each other.
    Steps,
    /// Words here and there, in the order they are read.
    Scatter,
    /// Two colors, and some words lean.
    Tilt,
    /// Every line is a message.
    Chat,
}
impl Style {
    const ALL: [(Self, &'static str); 16] = [
        (Self::Classic, "Classic"),
        (Self::Vine, "Vine"),
        (Self::Studio, "Studio"),
        (Self::Stardust, "Stardust"),
        (Self::Slam, "Slam"),
        (Self::Tunnel, "Tunnel"),
        (Self::Liquid, "Liquid"),
        (Self::Stack, "Stack"),
        (Self::Slide, "Slide"),
        (Self::Zoom, "Zoom"),
        (Self::Letters, "Letters"),
        (Self::Glow, "Glow"),
        (Self::Steps, "Steps"),
        (Self::Scatter, "Scatter"),
        (Self::Tilt, "Tilt"),
        (Self::Chat, "Chat"),
    ];
    /// Whether the style is a show of its own.
    pub fn is_show(self) -> bool {
        matches!(self, Self::Vine | Self::Stardust | Self::Slam | Self::Tunnel | Self::Liquid | Self::Studio | Self::Stack | Self::Slide | Self::Zoom | Self::Letters)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Side {
    #[default]
    Auto,
    Left,
    Center,
    Right,
}
impl Side {
    const ALL: [(Self, &'static str); 4] = [(Self::Auto, "Automatic"), (Self::Left, "Left"), (Self::Center, "Center"), (Self::Right, "Right")];
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Back {
    /// What is there without lyrics, too.
    #[default]
    Usual,
    Cover,
    Shapes,
    Stars,
    Plain,
}
impl Back {
    const ALL: [(Self, &'static str); 5] =
        [(Self::Usual, "Usual"), (Self::Cover, "Blurred cover"), (Self::Shapes, "Floating shapes"), (Self::Stars, "Stars"), (Self::Plain, "Plain")];
}
/// What a font is called here, and the fonts of the systems that are like it. The first one there is
/// used.
const FONTS: [(&str, &[&str]); 6] = [
    ("Normal", &[]),
    ("Book", &["Georgia", "New York", "Noto Serif", "DejaVu Serif"]),
    ("Typewriter", &["Consolas", "Menlo", "DejaVu Sans Mono", "Noto Sans Mono"]),
    ("Handwriting", &["Segoe Print", "Bradley Hand", "Comic Neue", "Z003"]),
    ("Poster", &["Impact", "Oswald", "Anton"]),
    ("Narrow", &["Bahnschrift", "Avenir Next Condensed", "Ubuntu Condensed", "DejaVu Sans Condensed"]),
];
const COLORS: [u32; 7] = [0xffffff, 0xffc83d, 0xff7a59, 0xff6fae, 0xb48cff, 0x62b5ff, 0x5fe0b0];

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct LyricLook {
    pub style: Style,
    /// A place in [`FONTS`].
    pub font: usize,
    pub size: f32,
    pub spacing: f32,
    pub opacity: f32,
    pub side: Side,
    /// `None` takes one of the cover.
    pub color: Option<u32>,
    pub glow: f32,
    pub motion: f32,
    pub back: Back,
    /// How far letters are turned in Glow, rows are moved in Steps, words are apart in Scatter, and
    /// how many of them lean in Tilt.
    pub tilt: f32,
    pub stagger: f32,
    pub spread: f32,
    pub lean: f32,
    /// The lines of Steps, the rings of Scatter and the times of Chat.
    pub marks: bool,
}
impl Default for LyricLook {
    fn default() -> Self {
        Self {
            style: Style::Classic,
            font: 0,
            size: 1.,
            spacing: 1.,
            opacity: 1.,
            side: Side::Auto,
            color: None,
            glow: 0.6,
            motion: 0.6,
            back: Back::Usual,
            tilt: 0.5,
            stagger: 0.6,
            spread: 0.5,
            lean: 0.45,
            marks: true,
        }
    }
}
thread_local! {
    /// The fonts of [`FONTS`] this system has. They are looked up once.
    static FOUND: std::cell::RefCell<Option<[Option<&'static str>; FONTS.len()]>> = const { std::cell::RefCell::new(None) };
}
pub fn find_fonts(ctx: &Context) -> [Option<&'static str>; FONTS.len()] {
    FOUND.with_borrow_mut(|f| *f.get_or_insert_with(|| FONTS.map(|(_, names)| names.iter().copied().find(|n| ctx.text.has(n)))))
}
impl LyricLook {
    pub fn centered(&self, usual: bool) -> bool {
        match self.side {
            Side::Auto => usual,
            side => side == Side::Center,
        }
    }
    pub fn family(&self) -> Option<&'static str> {
        FOUND.with_borrow(|f| f.as_ref().and_then(|f| *f.get(self.font)?))
    }
}

/// The same number from 0 to 1 for the same place, whenever it is drawn.
pub fn chance(a: u64, b: u64) -> f32 {
    let mut x = a.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ b.wrapping_add(0x51_7c_c1).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 31)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((x ^ (x >> 29)) & 0xffff) as f32 / 65535.
}
/// From -1 to 1.
pub fn sway(a: u64, b: u64) -> f32 {
    chance(a, b) * 2. - 1.
}
fn smooth(x: f32) -> f32 {
    smoothstep(0., 1., x)
}

/// A word and where it goes, from the middle of the whole line.
#[derive(Clone, Debug)]
pub struct Piece {
    pub word: usize,
    pub at: Vec2,
    pub laid: Rc<TextLayout>,
    pub row: usize,
    leans: bool,
}
/// The words of a line, set as `look` wants it, as large as fits into `room`.
#[allow(clippy::too_many_arguments)]
pub fn set(ui: &mut Ui, words: &[Word], text: &str, room: Vec2, size: f32, seed: u64, look: &LyricLook, rtl: bool) -> (Vec<Piece>, f32) {
    let mut size = size;
    loop {
        let (out, used) = set_at(ui, words, text, room.x, size, seed, look, rtl);
        if used.x <= room.x + 0.5 && used.y <= room.y || size <= 13. {
            return (out, size);
        }
        size = (size * 0.92).max(13.)
    }
}
#[allow(clippy::too_many_arguments)]
fn set_at(ui: &mut Ui, words: &[Word], text: &str, room: f32, size: f32, seed: u64, look: &LyricLook, rtl: bool) -> (Vec<Piece>, Vec2) {
    let scatter = look.style == Style::Scatter;
    let mut laid = Vec::with_capacity(words.len());
    for (n, w) in words.iter().enumerate() {
        let size = if scatter { size * (0.82 + 0.5 * chance(seed, n as u64)) } else { size };
        let style = TextStyle::new(size).weight(Weight::Bold).family(look.family());
        laid.push(ui.layout_text(&text[w.start..w.end], &style))
    }
    // Chinese and Japanese have no space between words.
    let gap = |n: usize| {
        let spaced = words.get(n + 1).is_none_or(|next| text[words[n].end..next.start].contains(char::is_whitespace));
        size * match (scatter, spaced) {
            (true, _) => 0.3 + 0.9 * look.spread,
            (_, true) => 0.27 * look.spacing,
            _ => 0.,
        }
    };
    let (most, count) = match look.style {
        Style::Steps => (room * 0.62, 3),
        Style::Scatter => (room * 0.94, usize::MAX),
        Style::Tilt => (room * 0.8, usize::MAX),
        _ => (room * 0.96, usize::MAX),
    };
    // First and last word, and the width of each row.
    let mut rows: Vec<(usize, usize, f32)> = Vec::new();
    for (n, l) in laid.iter().enumerate() {
        match rows.last_mut() {
            Some((from, to, w)) if *w + gap(n - 1) + l.size.x <= most && n - *from < count => (*to, *w) = (n, *w + gap(n - 1) + l.size.x),
            _ => rows.push((n, n, l.size.x)),
        }
    }
    let step = size * look.spacing * match look.style {
        Style::Scatter => 1.5 + 0.7 * look.spread,
        Style::Steps => 1.42,
        _ => 1.24,
    };
    let widest = rows.iter().map(|r| r.2).fold(0., f32::max);
    let used = vec2(widest, step * rows.len() as f32);
    let mut out = Vec::with_capacity(words.len());
    for (row, &(from, to, w)) in rows.iter().enumerate() {
        let free = (room - w).max(0.) * 0.5;
        let shift = match (look.style, look.side) {
            (Style::Steps, _) => (if row % 2 == 0 { -1. } else { 1. }) * free.min(size * 3.2) * look.stagger * (0.45 + 0.55 * chance(seed, 900 + row as u64)),
            (Style::Scatter, _) => sway(seed, 900 + row as u64) * free * look.spread,
            (_, Side::Left) => -free,
            (_, Side::Right) => free,
            _ => 0.,
        };
        let y = (row as f32 - (rows.len() - 1) as f32 * 0.5) * step;
        let mut x = 0.;
        for n in from..=to {
            let l = &laid[n];
            let left = if rtl { w - x - l.size.x } else { x };
            // Never so far that two words touch.
            let loose = if scatter { vec2(sway(seed, 300 + n as u64) * 0.4 * gap(n), sway(seed, 600 + n as u64) * size * 0.34 * look.spread) } else { Vec2::ZERO };
            let at = vec2(shift - w * 0.5 + left, y - l.size.y * 0.5) + loose;
            let leans = look.style == Style::Tilt && chance(seed, 40 + n as u64 / 2) < look.lean;
            out.push(Piece { word: n, at, laid: l.clone(), row, leans });
            x += l.size.x + gap(n)
        }
    }
    (out, used)
}
/// How much of a word is lit up at `now`: it comes fast and goes slowly.
fn heat(w: &Word, now: f32) -> f32 {
    let (from, until) = (w.from as f32, w.until as f32);
    if now < from { 0. } else { smooth((now - from) / 140.) * (1. - smooth((now - until) / 420.)) }
}

/// What a line is drawn with.
struct Ink<'a> {
    look: &'a LyricLook,
    accent: Color,
    mode: LyricMode,
    still: bool,
    now: f32,
    seed: u64,
    rtl: bool,
}
impl Ink<'_> {
    fn line(&self, ui: &mut Ui, middle: Vec2, words: &[Word], text: &str, pieces: &[Piece], size: f32) {
        let Ink { look, accent, now, seed, .. } = *self;
        let motion = if self.still { 0. } else { look.motion };
        let whole = self.mode == LyricMode::Line;
        if look.style == Style::Steps && look.marks {
            self.guides(ui, middle, words, pieces, size)
        }
        for p in pieces {
            let w = &words[p.word];
            let n = p.word as u64;
            let hot = if whole { 0. } else { heat(w, now) };
            // These come only when they are sung, but leave a hint where.
            let pops = matches!(look.style, Style::Scatter | Style::Tilt) && !whole && !self.still;
            let there = if pops { smooth((now - w.from as f32 + 170.) / 280.) } else { 1. };
            let float = (now / 1000. * (0.7 + 0.5 * chance(seed, 70 + n)) + chance(seed, 90 + n) * 6.3).sin() * size * 0.05 * motion;
            let at = middle + p.at + vec2(0., float + (1. - there) * size * 0.25 * motion);
            let mid = at + p.laid.size * 0.5;
            let grow = match look.style {
                Style::Steps | Style::Scatter => 0.3,
                Style::Tilt => 0.08,
                _ => 0.14,
            };
            let scale = (1. + grow * hot * motion) * lerp(1. - 0.25 * motion, 1., there);
            if look.glow > 0. && hot > 0.01 {
                let b = Rect::from_center_size(mid, p.laid.size * scale).shrink2(vec2(size * 0.1, size * 0.36));
                let mut q = ui.painter();
                q.shadow(b, b.height() * 0.5, size * 0.42, accent.fade(0.55 * look.glow * hot));
                q.shadow(b, b.height() * 0.5, size * 1.05, accent.fade(0.3 * look.glow * hot))
            }
            if look.style == Style::Scatter && look.marks && !self.still && !whole {
                let t = (now - w.from as f32) / 1100.;
                if t > 0. && t < 1. {
                    let r = size * (0.7 + 1.1 * (1. - (1. - t).powi(3)));
                    ui.painter().stroke(Rect::from_center_size(mid, Vec2::splat(r * 2.)), r, 1.5, accent.fade(0.55 * (1. - t)))
                }
            }
            let rest = if p.leans { accent.lerp(WHITE, 0.2) } else { WHITE }.fade(if pops { lerp(0.1, 0.4, there) } else { 0.3 });
            let done = if p.leans { accent } else { WHITE.fade(0.94) };
            let full = done.lerp(accent, hot);
            let word = w.alone();
            let own = &text[w.start..w.end];
            let mut parts = if whole {
                vec![(0, Sung { lit: Lit::Part(1.), ..Default::default() })]
            } else {
                looks(std::slice::from_ref(&word), own, &p.laid, now as u64, self.rtl, self.mode == LyricMode::Word || pops)
            };
            // Every letter moves on its own.
            let turned = match look.style {
                Style::Glow => 0.3 * look.tilt,
                _ => 0.,
            };
            let lean = if p.leans { 0.24 } else { 0. };
            let whirl = if matches!(look.style, Style::Scatter) { sway(seed, 120 + n) * 0.12 * look.motion } else { 0. };
            if turned > 0. || lean > 0. || whirl != 0. || self.still {
                parts = own
                    .char_indices()
                    .filter_map(|(at, c)| {
                        let (a, b) = p.laid.span(at, at + c.len_utf8())?;
                        let k = n * 64 + at as u64;
                        let mut s = look_of(&parts, at);
                        if self.still {
                            (s.lift, s.grow) = (0., 0.)
                        }
                        s.center = (a + b) * 0.5;
                        s.lean = lean;
                        s.turn = sway(seed, 2000 + k) * turned;
                        s.lift += sway(seed, 3000 + k) * turned * 0.28;
                        if p.leans {
                            s.lift += (at as f32 * 1.7 + now / 700. * motion).sin() * 0.07 * look.motion
                        }
                        if whirl != 0. {
                            // The word as a whole: letters further out are also higher or lower.
                            s.turn = whirl;
                            s.lift -= (s.center - p.laid.size.x * 0.5) * whirl.sin() / p.laid.font_size
                        }
                        Some((at, s))
                    })
                    .collect()
            }
            ui.painter().text_sung(at, &p.laid, [rest, full], scale, mid, |byte| look_of(&parts, byte))
        }
    }
    /// A thin line below each row of Steps, which is drawn as its first word begins.
    fn guides(&self, ui: &mut Ui, middle: Vec2, words: &[Word], pieces: &[Piece], size: f32) {
        let rows = pieces.last().map_or(0, |p| p.row + 1);
        for row in 0..rows {
            let mut own = pieces.iter().filter(|p| p.row == row);
            let Some(first) = own.next() else { continue };
            let last = own.next_back().unwrap_or(first);
            let (from, until) = (words[first.word].from as f32, words[last.word].until as f32);
            let grown = if self.still || self.mode == LyricMode::Line { 1. } else { smooth((self.now - from + 200.) / 500.) };
            let on = if self.now >= from && self.now < until { 1. } else { 0.25 };
            let color = WHITE.lerp(self.accent, if on == 1. { 1. } else { 0. }).fade(0.2 + 0.5 * (on - 0.25) / 0.75);
            let (left, right) = (first.at.x.min(last.at.x), (first.at.x + first.laid.size.x).max(last.at.x + last.laid.size.x));
            let y = middle.y + first.at.y + first.laid.size.y + size * 0.03;
            let (a, b) = (middle.x + left - size * 0.35, middle.x + right + size * 0.35);
            // The tick stands on the side the row was moved to.
            let away = left + right > 0.;
            let (tick, end) = if away { (b, lerp(b, a, grown)) } else { (a, lerp(a, b, grown)) };
            let mut p = ui.painter();
            p.line(vec2(tick, y), vec2(end, y), 0.6, color);
            p.line(vec2(tick, y - size * 0.18), vec2(tick, y + size * 0.1), 0.6, color)
        }
    }
}

/// Who says line `n` in Chat. Some say two in a row.
fn mine(n: usize) -> bool {
    n * 7 / 10 % 2 == 1
}

impl Desk {
    pub fn wording_id() -> Id {
        Id::new("lyric-look")
    }
    /// What a song is lit with: the color that was chosen, or one of its cover.
    fn lyric_accent(&self) -> Color {
        self.extra.lyric_look.color.map_or_else(|| self.visualizer_colors()[0], Color::hex)
    }
    /// The lyrics in any style but the usual one. Everything follows from `now`, so nothing moves
    /// while the song stands still.
    #[allow(clippy::too_many_arguments)]
    pub fn staged(&mut self, ui: &mut Ui, b: Rect, song: &Track, l: &lyrics::Lyrics, laid: &Rc<Vec<(Row, f32)>>, found: Option<&Vec<LineReading>>, now: u64, playing: bool) {
        let look = self.extra.lyric_look;
        let still = self.extra.reduce || ui.ctx.theme.reduce_motion;
        let mode = if self.extra.reduce { LyricMode::Line } else { self.extra.lyric_mode };
        let accent = self.lyric_accent();
        if playing {
            let next = laid.iter().map(|r| r.0.from).find(|ms| *ms > now).map_or(1000, |ms| ms - now);
            let pause = if still { next.clamp(16, 1000) } else if self.eco() { 33 } else { 8 };
            ui.ctx.request_repaint_after(Duration::from_millis(pause))
        }
        let active = laid.partition_point(|r| r.0.from <= now).checked_sub(1);
        if look.style == Style::Chat {
            return self.chat(ui, b, song, l, laid, active, now, accent, mode, still);
        }
        // Before the first line it waits there already.
        let n = active.unwrap_or(0);
        let since = now as f32 - laid[n].0.from as f32;
        let size = (b.width() * 0.082).clamp(26., 84.) * look.size * [0.85, 1., 1.16][self.extra.lyric_size.min(2)];
        let below = (size * 0.4).clamp(14., 24.);
        let room = vec2(b.width() - size * 0.7, b.height() - below * 3.6);
        let middle = vec2(b.center().x, b.top() + (b.height() - below * 2.4) * 0.5);
        let shown = ui.opacity;
        if look.style.is_show() && !still {
            let halo = *self.v.card_glow.get_or_insert_with(|| glow(ui.ctx));
            let other = self.visualizer_colors()[1];
            let beat = if playing { self.v.living.pulse() } else { 0. };
            let show = kinetic::Show { laid, lyrics: l, look, line: mode == LyricMode::Line, accent, other, halo, beat, now };
            kinetic::show(ui, rect(b.left(), b.top(), b.width(), b.height() - below * 1.7), size, &show);
            self.beneath(ui, b, &laid[n].0, l, found, below, accent);
            self.back_to(ui, b, &laid[n].0, l);
            return;
        }
        let (comes, goes) = if still { (1., 1.) } else { (COMES, GOES) };
        let show = |desk: &mut Self, ui: &mut Ui, n: usize, part: f32, shift: f32| {
            let row = &laid[n].0;
            ui.opacity = shown * part;
            let Some(i) = row.line else {
                let part = now.saturating_sub(row.from) as f32 / (row.until - row.from).max(1) as f32;
                verse::dots(ui, middle, size, part, 1., Color::white(0.4), still);
                return;
            };
            let text = &l.lines[i].words;
            let seed = i as u64 * 7919 + 13;
            let (pieces, size) = set(ui, &row.words, text, room, size, seed, &look, l.is_rtl);
            let ink = Ink { look: &look, accent, mode, still, now: now as f32, seed, rtl: l.is_rtl };
            ink.line(ui, middle + vec2(0., shift * size * 0.5 * look.motion), &row.words, text, &pieces, size);
            desk.beneath(ui, b, row, l, found, below, accent)
        };
        if let Some(last) = n.checked_sub(1).filter(|_| since < goes && !still) {
            let t = (since / goes).clamp(0., 1.);
            show(self, ui, last, 1. - smooth(t), -t)
        }
        let t = if active.is_none() { 1. } else { (since / comes).clamp(0., 1.) };
        show(self, ui, n, smooth(t), if still { 0. } else { 1. - smooth(t) });
        ui.opacity = shown;
        self.back_to(ui, b, &laid[n].0, l)
    }
    /// Below a line what others sing meanwhile, and how it is read.
    #[allow(clippy::too_many_arguments)]
    fn beneath(&self, ui: &mut Ui, b: Rect, row: &Row, l: &lyrics::Lyrics, found: Option<&Vec<LineReading>>, below: f32, accent: Color) {
        let Some(i) = row.line else { return };
        let said = self.said(l, i);
        let latin = found.filter(|_| self.extra.lyric_latin).and_then(|r| r.get(i)).map(|r| r.roman.as_str()).filter(|r| !r.is_empty());
        let mut y = b.bottom() - below * 1.5;
        for (words, color) in said.as_deref().map(|s| (s, WHITE)).into_iter().chain(row.also.iter().map(|(j, _)| (l.lines[*j].words.as_str(), accent.lerp(WHITE, 0.4)))).chain(latin.map(|r| (r, WHITE))).take(2) {
            center(ui, rect(b.left(), y, b.width(), below * 1.4), words, below, Weight::Semibold, color.fade(0.72));
            y -= below * 1.5
        }
    }
    /// A click goes back to the beginning of the line.
    fn back_to(&mut self, ui: &mut Ui, b: Rect, row: &Row, l: &lyrics::Lyrics) {
        if let Some(i) = row.line {
            let line = &l.lines[i];
            if hit(ui, "staged", b, &line.words).0.clicked() {
                self.seek_active(line.start_ms.saturating_add_signed(-(self.extra.offset as i64)))
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn chat(&mut self, ui: &mut Ui, b: Rect, song: &Track, l: &lyrics::Lyrics, laid: &Rc<Vec<(Row, f32)>>, active: Option<usize>, now: u64, accent: Color, mode: LyricMode, still: bool) {
        let look = self.extra.lyric_look;
        let Some(active) = active else { return };
        let size = (b.width() * 0.034).clamp(15., 27.) * look.size * [0.85, 1., 1.16][self.extra.lyric_size.min(2)];
        let (pad, gap) = (vec2(size * 0.85, size * 0.5), size * 0.55 * look.spacing);
        let face = size * 2.1;
        let times = if look.marks { size * 2.8 } else { 0. };
        let style = TextStyle::new(size).weight(Weight::Semibold).family(look.family()).wrap((b.width() - face - times - pad.x * 2. - size * 2.).max(80.));
        let mask = ui.painter().add_mask(b, 0., false, Feather { top: size * 3., ..Default::default() });
        let (old, clip) = (std::mem::replace(&mut ui.mask, mask), ui.clip);
        ui.clip = clip.intersect(b);
        let shown = ui.opacity;
        let dark_words = accent.luma() > 0.55;
        let came = if still { 1. } else { smooth((now as f32 - laid[active].0.from as f32) / 280.) };
        let mut y = b.bottom() - size * 0.4;
        'rows: for n in (0..=active).rev() {
            let row = &laid[n].0;
            if row.line.is_none() && n != active {
                continue;
            }
            let part = if n == active { came } else { 1. };
            // The voices of one row, the last one lowest.
            let voices: Vec<(Option<usize>, &[Word], bool)> = row
                .also
                .iter()
                .rev()
                .map(|(j, w)| (Some(*j), &w[..], !mine(n)))
                .chain([(row.line, &row.words[..], mine(n))])
                .collect();
            for (k, (line, words, right)) in voices.into_iter().enumerate() {
                let main = line.map(|i| ui.layout_text(&l.lines[i].words, &style));
                let inner = main.as_ref().map_or(vec2(size * 1.6, size * 1.28), |m| m.size);
                let tall = inner.y + pad.y * 2.;
                let wide = inner.x + pad.x * 2.;
                // New ones push the others up.
                y -= tall * part;
                let x = if right { b.right() - wide - size * 0.3 } else { b.left() + face + size * 0.6 };
                let a = rect(x, y, wide, tall);
                y -= gap * part;
                if a.bottom() < b.top() {
                    break 'rows;
                }
                ui.opacity = shown * part;
                let corner = (size * 1.28 + pad.y * 2.) * 0.5;
                let fill = if right { accent } else { Color::white(0.16) };
                if n == active && look.glow > 0. {
                    ui.painter().shadow(a, corner, size * 0.9, accent.fade(0.4 * look.glow))
                }
                ui.painter().fill(a, corner, fill);
                if !right {
                    self.cover(ui, rect(b.left() + size * 0.1, a.bottom() - face, face, face), &song.art, true, Icon::Music)
                }
                let ink = if right && dark_words { Color::hex(0x10131c) } else { WHITE };
                let (Some(i), Some(main)) = (line, main) else {
                    let part = now.saturating_sub(row.from) as f32 / (row.until - row.from).max(1) as f32;
                    verse::dots(ui, a.center(), size, part, 1., ink.fade(0.45), still);
                    continue;
                };
                let text = &l.lines[i].words;
                let at = a.min + pad;
                if n == active && mode != LyricMode::Line {
                    let mut looks = looks(words, text, &main, now, l.is_rtl, mode == LyricMode::Word);
                    if still {
                        for s in &mut looks {
                            (s.1.lift, s.1.grow) = (0., 0.)
                        }
                    }
                    ui.painter().text_sung(at, &main, [ink.fade(0.5), ink], 1., at, |byte| look_of(&looks, byte))
                } else {
                    ui.painter().text(at, &main, ink.fade(if n == active { 1. } else { 0.86 }))
                }
                if look.marks {
                    let time = format_ms(l.lines[i].start_ms);
                    let b = rect(if right { a.left() - times } else { a.right() }, a.bottom() - size * 1.7, times, size * 1.4);
                    center(ui, b, &time, (size * 0.62).max(11.), Weight::Medium, Color::white(0.55))
                }
                if hit(ui, ("said", n, k), a, text).0.clicked() {
                    self.seek_active(l.lines[i].start_ms.saturating_add_signed(-(self.extra.offset as i64)))
                }
            }
        }
        ui.opacity = shown;
        (ui.mask, ui.clip) = (old, clip)
    }

    // ----- behind the lyrics -----

    /// How far things have drifted. They stop with the music.
    fn drifted(&mut self, ctx: &mut Context) -> f32 {
        let moves = self.audio.is_playing() && !self.extra.reduce && !ctx.theme.reduce_motion;
        let eco = self.eco();
        let (phase, at) = &mut self.v.drifted;
        if moves {
            *phase = (*phase + (ctx.time - *at).clamp(0., 0.1) as f32) % 100_000.;
            let slow = eco || ctx.quality == Quality::Low;
            ctx.request_repaint_after(Duration::from_millis(if slow { 66 } else { 33 }))
        }
        *at = ctx.time;
        *phase
    }
    /// Over the usual background of the window, as far as the lyrics are there.
    pub fn lyric_backdrop(&mut self, ctx: &mut Context, shown: f32) {
        if self.extra.lyric_look.back == Back::Usual || shown < 0.002 {
            return;
        }
        let drift = self.drifted(ctx);
        let (soft, tones) = self.backdrop_of();
        let glow = *self.v.card_glow.get_or_insert_with(|| glow(ctx));
        let a = ctx.screen;
        let mut p = ctx.background();
        p.opacity *= shown;
        backdrop(&mut p, a, self.extra.lyric_look, tones, soft, glow, drift)
    }
    /// On the page that has the color of the cover otherwise.
    pub fn lyric_page_backdrop(&mut self, ui: &mut Ui, a: Rect, corner: f32) {
        let look = self.extra.lyric_look;
        if look.back == Back::Usual {
            if self.wall_page(ui, a, corner) {
                return;
            }
            if look.style != Style::Classic {
                // Their colors need a darker page.
                ui.painter().fill(a, corner, Color::black(0.5))
            }
            return;
        }
        let drift = self.drifted(ui.ctx);
        let (soft, tones) = self.backdrop_of();
        let glow = *self.v.card_glow.get_or_insert_with(|| glow(ui.ctx));
        let mask = ui.painter().add_mask(a, corner, false, Default::default());
        let old = std::mem::replace(&mut ui.mask, mask);
        backdrop(&mut ui.painter(), a, look, tones, soft, glow, drift);
        ui.mask = old
    }
    fn backdrop_of(&self) -> (Option<ImageId>, [Color; 4]) {
        let song = self.audio.now_playing.as_ref();
        let color = song.and_then(|t| t.color.or_else(|| self.art.color(&t.art))).unwrap_or(0x7048e8);
        let tones = song.and_then(|t| self.art.tones_of(&t.art)).unwrap_or_else(|| living::relatives(glow_color(color)));
        (song.and_then(|t| self.art.soft_of(&t.art)), tones)
    }

    // ----- the panel -----

    /// Where the listener chooses all this. It lies next to the lyrics if there is room, so that they
    /// can be seen as they change.
    pub fn lyric_panel(&mut self, ctx: &mut Context) {
        find_fonts(ctx);
        let id = Self::wording_id();
        let there = self.v.expanded && self.v.stage.mode == 1 || css::spotify() && self.v.pane == Pane::Lyrics;
        if !there && ctx.popup_open(id) {
            ctx.set_popup(id, false)
        }
        let at = self.beside_lyrics();
        let (tall, room) = (id.with("tall"), ctx.screen.height() - 32. - at.map_or(0., |p| p.y - 8.));
        let height = ctx.try_get::<f32>(tall).unwrap_or(room).min(room);
        let width = (ctx.screen.width() - 32.).min(380.);
        popup_at(ctx, id, self.v.wording, at, width, |ui| {
            ScrollArea::new().id("wording").height(height).fade(0., 20.).show(ui, |ui| {
                ui.spacing = 0.;
                self.look_rows(ui);
                let used = ui.used().height();
                if ui.ctx.try_get::<f32>(tall) != Some(used) {
                    ui.ctx.set(tall, used);
                    ui.ctx.request_repaint()
                }
            })
        })
    }
    fn look_rows(&mut self, ui: &mut Ui) {
        let was = self.extra.lyric_look;
        let (mode, mut new) = (self.extra.lyric_mode, was);
        let a = row(ui, 40.);
        mark_heading(ui, a, tr("Customize lyrics"));
        let w = button_width(ui, tr("Reset"), 13., 26., 0.);
        text(ui, sub(a, 10., 0., a.width() - w - 30., 40.), tr("Customize lyrics"), 17., Weight::Bold, WHITE);
        if was != LyricLook::default() && chip(ui, "look-reset", sub(a, a.width() - w - 8., 6., w, 28.), tr("Reset"), 13., false) {
            new = LyricLook::default()
        }
        if let Some(n) = chips(ui, "Style", Style::ALL.iter().map(|s| s.1), Style::ALL.iter().position(|s| s.0 == was.style)) {
            new.style = Style::ALL[n].0
        }
        let song = self.audio.now_playing.as_ref().map(|t| Route::Lyrics(t.uri.clone()));
        let loose = song.and_then(|r| self.pages.get(&r)).is_some_and(|p| matches!(&**p, Page::Lyrics(l) if l.sync_type == "UNSYNCED"));
        if loose && was.style != Style::Classic {
            let l = ui.layout_text(tr("This song has no timed lyrics, so it is shown in Classic."), &TextStyle::new(12.5).wrap(ui.available_width() - 20.));
            let a = row(ui, l.size.y + 8.);
            ui.painter().text(a.min + vec2(10., 0.), &l, muted_color())
        }
        let mark = match was.style {
            Style::Steps => Some(("Shift", "Guide lines")),
            Style::Scatter => Some(("Spread", "Rings")),
            Style::Chat => Some(("", "Times")),
            Style::Glow => Some(("Letter tilt", "")),
            Style::Tilt => Some(("Slanted words", "")),
            _ => None,
        };
        let percent = |v: f32| format!("{:.0}%", v * 100.);
        if let Some((name, marks)) = mark {
            let value = match was.style {
                Style::Steps => &mut new.stagger,
                Style::Scatter => &mut new.spread,
                Style::Tilt => &mut new.lean,
                _ => &mut new.tilt,
            };
            if !name.is_empty() {
                *value = self.sound_slider(ui, name, *value, 0. ..=1., 0.01, percent(*value), true).unwrap_or(*value)
            }
            if !marks.is_empty() {
                new.marks = chips(ui, marks, ["On", "Off"].into_iter(), Some(!was.marks as usize)).map_or(was.marks, |n| n == 0)
            }
        }
        let fonts = find_fonts(ui.ctx);
        let there: Vec<usize> = (0..FONTS.len()).filter(|n| *n == 0 || fonts[*n].is_some()).collect();
        if let Some(n) = chips(ui, "Font", there.iter().map(|n| FONTS[*n].0), there.iter().position(|n| *n == was.font)) {
            new.font = there[n]
        }
        for (name, value, range) in [("Size", &mut new.size, 0.6..=1.6), ("Spacing", &mut new.spacing, 0.8..=1.6), ("Opacity", &mut new.opacity, 0.3..=1.)] {
            if let Some(v) = self.sound_slider(ui, name, *value, range, 0.01, percent(*value), true) {
                *value = v
            }
        }
        if matches!(was.style, Style::Classic | Style::Glow | Style::Tilt) {
            if let Some(n) = chips(ui, "Alignment", Side::ALL.iter().map(|s| s.1), Side::ALL.iter().position(|s| s.0 == was.side)) {
                new.side = Side::ALL[n].0
            }
        }
        self.color_rows(ui, &mut new);
        if let Some(n) = chips(ui, "Highlight", LyricMode::ALL.iter().map(|m| m.1), Some(mode as usize)) {
            self.extra.lyric_mode = LyricMode::ALL[n].0;
            self.save()
        }
        {
            for (name, value) in [("Glow strength", &mut new.glow), ("Movement", &mut new.motion)] {
                if let Some(v) = self.sound_slider(ui, name, *value, 0. ..=1., 0.01, percent(*value), true) {
                    *value = v
                }
            }
        }
        if let Some(n) = chips(ui, "Background", Back::ALL.iter().map(|s| s.1), Back::ALL.iter().position(|s| s.0 == was.back)) {
            new.back = Back::ALL[n].0
        }
        if cfg!(windows) {
            let a = row(ui, 40.);
            let on = self.extra.wallpaper.place != wallpaper::Place::Off && was.back == Back::Usual;
            let w = button_width(ui, tr("Live wallpaper"), 13., 26., 0.);
            if chip(ui, "wallpaper", sub(a, 8., 2., w, 30.), tr("Live wallpaper"), 13., on) {
                self.choose_wallpaper(ui.ctx)
            }
        }
        ui.space(6.);
        // A slider that is held is saved once it is let go.
        let slid = std::mem::take(&mut self.v.sound_unsaved);
        let sliders = |l: LyricLook| (l.size, l.spacing, l.opacity, l.glow, l.motion, (l.tilt, l.stagger, l.spread, l.lean));
        let chosen = new != was && (sliders(new) == sliders(was) || new == LyricLook::default());
        self.extra.lyric_look = new;
        if slid || chosen && !ui.ctx.input.down {
            self.save()
        }
        if new != was {
            ui.ctx.request_repaint()
        }
    }
    /// The color of the cover, a few others, and any other one by its hue.
    fn color_rows(&mut self, ui: &mut Ui, new: &mut LyricLook) {
        label_row(ui, "Color");
        let (each, w) = (30., ui.available_width());
        let auto = button_width(ui, tr("From cover"), 13., 26., 0.);
        let widths: Vec<f32> = std::iter::once(auto).chain(COLORS.iter().map(|_| each)).collect();
        let at = flow(&widths, 6., w - 16.);
        let a = row(ui, 38. * (at.last().map_or(0, |p| p.1) + 1) as f32);
        for (n, (x, line)) in at.iter().enumerate() {
            let b = sub(a, 8. + x, 2. + 38. * *line as f32, widths[n], each);
            if n == 0 {
                if chip(ui, "from-cover", b, tr("From cover"), 13., new.color.is_none()) {
                    new.color = None
                }
                continue;
            }
            let hex = COLORS[n - 1];
            let (r, h) = hit(ui, ("swatch", hex), b, &format!("#{hex:06X}"));
            let on = new.color == Some(hex);
            let c = b.shrink(3. - h);
            ui.painter().fill(c, c.width() * 0.5, Color::hex(hex));
            if on {
                ui.painter().stroke(b.expand(1.), b.width() * 0.5 + 1., 2., WHITE)
            }
            if r.clicked() {
                new.color = Some(hex)
            }
        }
        let now = self.lyric_accent();
        let hue = now.to_hsv().0.rem_euclid(1.);
        if let Some(v) = self.sound_slider(ui, "Hue", hue, 0. ..=1., 0.01, format!("#{:06X}", now.to_hex() & 0xffffff), new.color.is_some()) {
            new.color = Some(Color::from_hsv(v, 0.62, 1.).to_hex() & 0xffffff)
        }
    }
}
fn label_row(ui: &mut Ui, label: &str) {
    let a = row(ui, 27.);
    text(ui, sub(a, 10., 5., a.width() - 20., 20.), tr(label), 12.5, Weight::Semibold, muted_color())
}
/// A name and below it the choices. Returns the one that was pressed.
fn chips(ui: &mut Ui, name: &'static str, labels: impl Iterator<Item = &'static str>, on: Option<usize>) -> Option<usize> {
    label_row(ui, name);
    let labels: Vec<&str> = labels.map(tr).collect();
    let widths: Vec<f32> = labels.iter().map(|l| button_width(ui, l, 13., 26., 0.)).collect();
    let at = flow(&widths, 6., ui.available_width() - 16.);
    let a = row(ui, 36. * (at.last().map_or(0, |p| p.1) + 1) as f32);
    let mut out = None;
    for (n, l) in labels.iter().enumerate() {
        if chip(ui, (name, n), sub(a, 8. + at[n].0, 2. + 36. * at[n].1 as f32, widths[n], 30.), l, 13., on == Some(n)) {
            out = Some(n)
        }
    }
    out
}

/// Draws what is behind the lyrics into `a`.
fn backdrop(p: &mut Painter, a: Rect, look: LyricLook, tones: [Color; 4], soft: Option<ImageId>, glow: ImageId, drift: f32) {
    let dark = |c: Color, value: f32| {
        let (hue, sat, _) = c.to_hsv();
        Color::from_hsv(hue, sat.min(0.75), value)
    };
    let drift = drift * (0.3 + look.motion);
    let (base, low) = (dark(tones[0], 0.17), dark(tones[2], 0.08));
    let unit = a.width().min(a.height());
    match look.back {
        Back::Usual => (),
        Back::Cover => match soft {
            Some(id) => {
                p.fill(a, 0., BLACK);
                p.image(a, 0., id, fill_uv(1., a), Color { r: 0.62, g: 0.62, b: 0.62, a: 1. });
                p.gradient(a, 0., Color::black(0.12), Color::black(0.4), vec2(0., 1.))
            }
            None => p.gradient(a, 0., base, low, vec2(0.3, 1.)),
        },
        Back::Plain => p.fill(a, 0., dark(tones[0], 0.13)),
        Back::Stars => {
            p.gradient(a, 0., low.lerp(BLACK, 0.45), base.lerp(BLACK, 0.2), vec2(0., 1.));
            p.image(Rect::from_center_size(vec2(a.left() + a.width() * 0.75, a.bottom()), Vec2::splat(unit * 1.6)), 0., glow, UV, tones[1].fade(0.22));
            for n in 0..150u64 {
                let far = chance(n, 1);
                let x = (chance(n, 2) + drift * 0.0016 * (0.3 + far)).fract();
                let at = a.min + vec2(x * a.width(), chance(n, 3) * a.height());
                let light = 0.35 + 0.65 * (0.5 + 0.5 * (drift * (0.5 + chance(n, 4)) + chance(n, 5) * 6.3).sin());
                let r = 0.5 + 1.3 * far * far;
                let c = WHITE.lerp(tones[(n % 4) as usize], 0.35);
                if n % 12 == 0 {
                    p.image(Rect::from_center_size(at, Vec2::splat(r * 14.)), 0., glow, UV, c.fade(0.5 * light))
                }
                p.fill(Rect::from_center_size(at, Vec2::splat(r * 2.)), r, c.fade(light))
            }
        }
        Back::Shapes => {
            p.gradient(a, 0., base, low, vec2(0.3, 1.));
            for n in 0..16u64 {
                let size = unit * (0.05 + 0.1 * chance(n, 11));
                // They leave on one side and come back on the other, out of sight in between.
                let wide = a.expand(size * 1.5);
                let go = |axis: u64| (chance(n, 12 + axis) + drift * 0.006 * sway(n, 14 + axis)).rem_euclid(1.);
                let at = wide.min + vec2(go(0) * wide.width(), go(1) * wide.height());
                // No transparent colors, or lines that cross would show where.
                let back = base.lerp(low, ((at.y - a.top()) / a.height()).clamp(0., 1.));
                let c = back.lerp(dark(tones[(n % 4) as usize], 0.75), 0.24 + 0.2 * chance(n, 16));
                let turn = chance(n, 17) * 6.3 + drift * 0.12 * sway(n, 18);
                let arm = |angle: f32, r: f32| at + vec2(angle.cos(), angle.sin()) * r;
                match n % 5 {
                    0 => p.fill(Rect::from_center_size(at, Vec2::splat(size * 1.3)), size * 0.65, c),
                    1 => p.stroke(Rect::from_center_size(at, Vec2::splat(size * 1.8)), size * 0.9, 1.5, c),
                    2 => {
                        for k in 0..2 {
                            let angle = turn + k as f32 * std::f32::consts::FRAC_PI_2;
                            p.line(arm(angle, size * 0.7), arm(angle, -size * 0.7), size * 0.17, c)
                        }
                    }
                    k => {
                        let sides = k as usize;
                        let at = |i: usize| arm(turn + i as f32 / sides as f32 * std::f32::consts::TAU, size * 0.9);
                        for i in 0..sides {
                            p.line(at(i), at(i + 1), if n % 2 == 0 { 0.9 } else { 2.2 }, c)
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_settings_and_new_ones_are_read() {
        assert_eq!(serde_json::from_str::<LyricLook>("{}").unwrap(), LyricLook::default());
        let own = LyricLook { style: Style::Scatter, color: Some(0x5fe0b0), back: Back::Stars, ..Default::default() };
        assert_eq!(serde_json::from_str::<LyricLook>(&serde_json::to_string(&own).unwrap()).unwrap(), own);
    }
    #[test]
    fn chance_is_even_and_stays_the_same() {
        let all: Vec<f32> = (0..2000).map(|n| chance(n, 7)).collect();
        assert!(all.iter().all(|c| (0. ..=1.).contains(c)));
        let mean = all.iter().sum::<f32>() / 2000.;
        assert!((mean - 0.5).abs() < 0.03, "{mean}");
        assert_eq!(chance(5, 6), chance(5, 6));
    }
    #[test]
    fn a_word_lights_up_and_goes_out() {
        let line = lyrics::LyricLine { start_ms: 1000, words: "one two".into(), ..Default::default() };
        let words = sung::words(&line, 2000);
        assert_eq!(words.len(), 2);
        let first = &words[0];
        assert_eq!(heat(first, 900.), 0.);
        assert!(heat(first, first.from as f32 + 200.) > 0.95);
        assert_eq!(heat(first, first.until as f32 + 500.), 0.);
        let second = words[1].alone();
        assert_eq!((second.start, second.end), (0, 3));
    }
}
