//! What the box looks like. It is drawn into a picture that has room for its largest size and shadow.
use super::*;
use rust_glass::{geometry::{lerp, smoothstep}, paint::Feather, text::TextLayout, widgets::panel::region};
use std::rc::Rc;
use sung::{look_of, looks, Row};

/// How wide the box is, but for the looks that are wider.
pub const WIDE: f32 = 372.;
/// The widest box there is.
const WIDEST: f32 = 404.;
/// Room around it for its shadow, and for the box itself while it stretches.
pub const ROOM: f32 = 54.;
/// The highest box there is.
pub const MOST: f32 = 192.;
pub const PICTURE: Vec2 = vec2(WIDEST + 2. * ROOM, MOST + 2. * ROOM);
impl Look {
    /// How large the box is, from small to open.
    pub fn high(self, open: f32) -> f32 {
        match self {
            Look::Island => lerp(44., MOST, open),
            Look::Pop => lerp(68., MOST, open),
            Look::Cover => lerp(104., 172., open),
            Look::Words => 108.,
            Look::Glass => lerp(66., 162., open),
        }
    }
    pub fn wide(self, open: f32) -> f32 {
        match self {
            Look::Island => lerp(356., WIDEST, open),
            Look::Pop => lerp(320., WIDEST, open),
            Look::Words => WIDEST,
            _ => WIDE,
        }
    }
    pub fn corner(self, open: f32) -> f32 {
        let open = open.clamp(0., 1.);
        match self {
            Look::Island => lerp(22., 34., open),
            Look::Pop => lerp(28., 34., open),
            Look::Glass => lerp(33., 36., open),
            _ => 24.,
        }
    }
    /// Whether it is part of the edge of the screen.
    pub fn hangs(self) -> bool {
        matches!(self, Look::Island | Look::Pop)
    }
    fn size(self) -> f32 {
        match self {
            Look::Island | Look::Pop => 15.,
            Look::Cover => 22.,
            Look::Words => 28.,
            Look::Glass => 19.,
        }
    }
}
fn part(x: f32) -> f32 {
    smoothstep(0., 1., x)
}

/// A cover so soft that only its colors are left, which turns slowly under the words.
struct Cloth {
    px: Vec<[f32; 3]>,
}
impl Cloth {
    /// The cover is made as small as this, and drawn from as few pixels as `SHOWN`.
    const SIDE: usize = 32;
    const SHOWN: (usize, usize) = (64, 32);
    /// The picture reaches further than the box, which may stretch.
    const REACH: Vec2 = vec2(WIDE * 1.25, MOST * 1.25);

    fn of(cover: &Pixels) -> Option<Self> {
        let image = image::RgbaImage::from_raw(cover.0, cover.1, cover.2.clone())?;
        let small = image::imageops::resize(&image, Self::SIDE as u32, Self::SIDE as u32, image::imageops::FilterType::Triangle);
        let soft = image::imageops::blur(&small, 2.6);
        Some(Self { px: soft.pixels().map(|p| Self::dye([p[0], p[1], p[2]].map(|c| c as f32 / 255.))).collect() })
    }
    /// For a song without a cover.
    fn dyed(a: Color, b: Color) -> Self {
        let last = (Self::SIDE - 1) as f32;
        let px = (0..Self::SIDE * Self::SIDE).map(|i| {
            let c = a.lerp(b, part(((i % Self::SIDE) as f32 + (i / Self::SIDE) as f32) / last * 0.5));
            Self::dye([c.r, c.g, c.b])
        });
        Self { px: px.collect() }
    }
    /// Stronger colors, and never so bright that white words get lost.
    fn dye(c: [f32; 3]) -> [f32; 3] {
        let light = |c: [f32; 3]| c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11;
        let grey = light(c);
        let c = c.map(|v| ((grey + (v - grey) * 1.75) * 0.72).clamp(0., 1.));
        let less = (0.38 / light(c).max(0.001)).min(1.);
        c.map(|v| v * less)
    }
    fn at(&self, x: f32, y: f32) -> [f32; 3] {
        let last = (Self::SIDE - 1) as f32;
        let (x, y) = ((x * last).clamp(0., last), (y * last).clamp(0., last));
        let (a, b) = (x as usize, y as usize);
        let (c, d) = ((a + 1).min(Self::SIDE - 1), (b + 1).min(Self::SIDE - 1));
        let (u, v) = (x - a as f32, y - b as f32);
        let px = |x: usize, y: usize| self.px[y * Self::SIDE + x];
        std::array::from_fn(|i| lerp(lerp(px(a, b)[i], px(c, b)[i], u), lerp(px(a, d)[i], px(c, d)[i], u), v))
    }
    /// The part under the box after some `turns`.
    fn picture(&self, turns: f32) -> Vec<u8> {
        let (sin, cos) = (turns * std::f32::consts::TAU).sin_cos();
        // It comes closer on the far side of a turn. The corners of the box stay on it.
        let side = 492. * (1.175 - 0.175 * cos);
        let (w, h) = Self::SHOWN;
        let mut out = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                let p = vec2((x as f32 + 0.5) / w as f32 - 0.5, (y as f32 + 0.5) / h as f32 - 0.5);
                let p = vec2(p.x * Self::REACH.x, p.y * Self::REACH.y);
                let c = self.at((p.x * cos + p.y * sin) / side + 0.5, (p.y * cos - p.x * sin) / side + 0.5);
                let [r, g, b] = c.map(|v| (v * 255. + 0.5) as u8);
                out.extend([b, g, r, 255])
            }
        }
        out
    }
}

/// Draws the box. The window says where it is, and the song what is in it.
pub struct Face {
    pub tune: Arc<Tune>,
    pub extra: Extra,
    /// Where the box is in the picture.
    pub at: Rect,
    /// From small to open.
    pub open: f32,
    /// The screen behind the whole picture, and how far it has to move to fit. Without it, Windows lets the screen through.
    pub behind: Option<ImageId>,
    pub shift: Vec2,
    /// Whether that is so bright that dark words are easier to read.
    pub bright: bool,
    /// Where the song is, in milliseconds.
    pub now: f64,
    pub pressed: Vec<Press>,
    /// How high the bars of the island are, if the sound can be heard here.
    pub heard: Option<ear::Bars>,
    halo: Option<ImageId>,
    cover: Option<(usize, ImageId)>,
    cloth: Option<(usize, Color, Cloth)>,
    shown: Option<ImageId>,
    turns: f32,
    last: f64,
    /// From white words to dark ones.
    ink: f32,
    rows: Rc<Vec<(Row, f32)>>,
    /// The lyrics, length and size `rows` were made of.
    of: (usize, u64, f32),
    /// When the song on show began to be shown.
    since: (String, f64),
}
impl Face {
    pub fn new(tune: Arc<Tune>) -> Self {
        let look = tune.set.look;
        Self {
            tune,
            extra: Extra::default(),
            at: Rect::from_min_size(vec2(ROOM, ROOM), vec2(look.wide(0.), look.high(0.))),
            open: 0.,
            behind: None,
            shift: Vec2::ZERO,
            bright: false,
            now: 0.,
            pressed: Vec::new(),
            heard: None,
            halo: None,
            cover: None,
            cloth: None,
            shown: None,
            turns: 0.,
            last: 0.,
            ink: 0.,
            rows: Default::default(),
            of: (0, 0, 0.),
            since: (String::new(), -9.),
        }
    }
    /// Must be called once, before the first picture.
    pub fn ready(&mut self, ctx: &mut Context) {
        ctx.theme.dark = true;
        ctx.theme.body_size = 15.;
        fonts(ctx);
        wording::find_fonts(ctx);
        self.halo = Some(glow(ctx))
    }
    fn look(&self) -> Look {
        self.tune.set.look
    }
    /// One of the styles that move. The island is too low for them.
    fn moving(&self) -> bool {
        self.tune.look.style != Style::Classic && !self.tune.still && !self.look().hangs()
    }
    /// The color of the words, as strong as `a`.
    fn ink(&self, a: f32) -> Color {
        WHITE.lerp(Color::hex(0x111114), self.ink).fade(a)
    }
    /// The lyrics, if they tell when they are sung.
    fn lyrics(&self) -> Option<Arc<Page>> {
        let page = self.extra.lyrics.clone()??;
        matches!(page.as_ref(), Page::Lyrics(l) if l.sync_type != "UNSYNCED" && !l.lines.is_empty()).then_some(page)
    }
    fn load(&mut self, ctx: &mut Context) {
        let picture = self.extra.cover.clone().flatten();
        let key = picture.as_ref().map_or(0, |p| Arc::as_ptr(p) as usize);
        if self.cloth.as_ref().is_none_or(|c| c.0 != key || key == 0 && c.1 != self.tune.accent) {
            let cloth = picture.as_deref().and_then(Cloth::of).unwrap_or_else(|| Cloth::dyed(self.tune.accent, self.tune.other));
            self.cloth = Some((key, self.tune.accent, cloth))
        }
        if self.cover.map_or(0, |c| c.0) != key {
            if let Some((_, old)) = self.cover.take() {
                ctx.remove_image(old)
            }
            self.cover = picture.map(|p| (key, ctx.add_image(p.0, p.1, p.2.clone())))
        }
        let (page, size) = (self.lyrics(), self.look().size());
        let of = (page.as_ref().map_or(0, |p| Arc::as_ptr(p) as usize), self.tune.duration, size);
        if self.of != of {
            self.of = of;
            self.rows = Rc::new(match page.as_deref() {
                Some(Page::Lyrics(l)) => sung::rows(l, self.tune.duration).into_iter().map(|r| (r, size)).collect(),
                _ => Vec::new(),
            })
        }
    }
    /// What the box is made of.
    fn ground(&mut self, ctx: &mut Context) {
        let gone = (ctx.time - self.last).clamp(0., 0.1) as f32;
        self.last = ctx.time;
        let glass = self.look() == Look::Glass;
        if self.look() != Look::Cover && !(glass && self.behind.is_some()) {
            // An island is black. For words and glass, black counts as nothing.
            self.ink = 0.;
            let s = ctx.screen;
            return ctx.background().fill(s, 0., Color::BLACK);
        }
        // The moving styles have colors of their own, made for a dark ground.
        let ink = (glass && self.bright && !self.moving()) as u8 as f32;
        self.ink = if self.tune.still { ink } else { self.ink + (ink - self.ink).clamp(-gone * 5., gone * 5.) };
        if self.ink != ink {
            ctx.request_repaint()
        }
        if let Some(behind) = self.behind.filter(|_| glass) {
            return self.glass(ctx, behind);
        }
        if self.tune.playing && !self.tune.still && !self.tune.eco {
            self.turns = (self.turns + gone / 38.).fract();
            ctx.request_repaint_after(Duration::from_millis(60))
        }
        let all = Rect::from_center_size(self.at.center(), Cloth::REACH);
        if let Some((_, _, cloth)) = &self.cloth {
            let (w, h) = Cloth::SHOWN;
            self.shown = ctx.upload_bgra(self.shown, w as u32, h as u32, cloth.picture(self.turns))
        }
        let s = ctx.screen;
        let mut p = ctx.background();
        p.fill(s, 0., self.tune.accent.lerp(Color::BLACK, 0.65));
        if let Some(id) = self.shown {
            p.image(all, 0., id, rect(0., 0., 1., 1.), WHITE)
        }
    }
    fn glass(&self, ctx: &mut Context, behind: ImageId) {
        let (s, dark) = (ctx.screen, self.tune.set.dark.clamp(0., 1.));
        let mut p = ctx.background();
        p.image(s.translate(self.shift), 0., behind, rect(0., 0., 1., 1.), WHITE);
        let material = Material {
            refraction: 34.,
            depth: 22.,
            outer_refraction: 0.,
            blur: lerp(1.1, 3., self.ink),
            dispersion: 0.12,
            saturation: 1.25,
            dark_range: (0., lerp(1., 0.75, dark)),
            light_range: (0.05, 1.),
            rim: 0.,
            inner_glow: 0.,
            shadow: 0.,
            glass_tint_response: 0.,
            ..Material::THICK
        };
        let corner = self.look().corner(self.open);
        p.glass(&Glass::new(self.at, corner, material).darkness(1. - self.ink));
        p.fill(self.at, corner, Color::hex(0x08080a).fade(0.5 * dark * (1. - self.ink)));
        p.fill(self.at, corner, Color::white(0.34 * self.ink));
        // One thin edge. The light comes from the upper left, and some of it leaves at the lower right.
        let part = vec2(self.at.width() * 0.6, self.at.height() * 0.75);
        for (at, feather, light) in [
            (self.at.min, Feather { right: part.x * 0.9, bottom: part.y * 0.6, ..Default::default() }, 0.6),
            (self.at.max - part, Feather { left: part.x * 0.9, top: part.y * 0.6, ..Default::default() }, 0.35),
        ] {
            let mask = p.add_mask(Rect::from_min_size(at, part), 0., false, feather);
            p.with_mask(mask, |p| p.stroke(self.at.shrink(0.5), corner - 0.5, 1., Color::white(light)))
        }
    }
    fn art(&self, ui: &mut Ui, a: Rect, corner: f32) {
        match self.cover {
            Some((_, id)) => ui.painter().image(a, corner, id, rect(0., 0., 1., 1.), WHITE),
            None => {
                ui.painter().fill(a, corner, if self.look().hangs() { Color::white(0.14) } else { Color::black(0.28) });
                ui.painter().icon(a.center(), a.height() * 0.45, Icon::Music, Color::white(0.8))
            }
        }
    }
    /// The words of a line as large as they fit into two rows.
    fn laid(&self, ui: &mut Ui, text: &str, room: Vec2) -> Rc<TextLayout> {
        let tune = &self.tune;
        let mut size = self.look().size() * tune.look.size.clamp(0.7, 1.3);
        let align = if self.look() == Look::Cover { TextAlign::Left } else { TextAlign::Center };
        loop {
            let style = TextStyle::new(size).weight(Weight::Bold).family(tune.look.family()).leading(1.12).wrap(room.x).align(align);
            let laid = ui.layout_text(text, &style);
            if size <= 12. || laid.size.y <= room.y && laid.size.x <= room.x + 1. {
                return laid;
            }
            size -= 1.
        }
    }
    /// One line at `at`, or the dots of a break. `sung` is off for a line that still waits.
    #[allow(clippy::too_many_arguments)]
    fn line(&self, ui: &mut Ui, l: &lyrics::Lyrics, n: usize, laid: Option<&Rc<TextLayout>>, at: Vec2, now: u64, shown: f32, sung: bool) {
        if shown <= 0.004 {
            return;
        }
        let row = &self.rows[n].0;
        let (tune, old) = (&self.tune, ui.opacity);
        ui.opacity = old * shown;
        if let (Some(i), Some(laid)) = (row.line, laid) {
            if !sung || tune.mode == LyricMode::Line || tune.still {
                ui.painter().text(at, laid, self.ink(1.))
            } else {
                let parts = looks(&row.words, &l.lines[i].words, laid, now, l.is_rtl, tune.mode == LyricMode::Word);
                ui.painter().text_sung(at, laid, [self.ink(if self.look() == Look::Words || self.look() == Look::Glass && self.behind.is_none() { 0.62 } else { 0.42 }), self.ink(1.)], 1., at, |byte| look_of(&parts, byte))
            }
        } else {
            let part = now.saturating_sub(row.from) as f32 / (row.until - row.from).max(1) as f32;
            verse::dots(ui, at, self.look().size(), part, 1., self.ink(0.4), tune.still)
        }
        ui.opacity = old
    }
    /// The song in the place of the lyrics while the box is small, and why there are none once it is open.
    fn no_words(&self, ui: &mut Ui, a: Rect) {
        let (tune, old, open, look) = (&self.tune, ui.opacity, self.open, self.look());
        let put = |ui: &mut Ui, y: f32, high: f32, s: &str, size: f32, weight: Weight, color: Color| {
            let r = sub(a, 0., y, a.width(), high);
            if look == Look::Cover {
                text(ui, r, s, size, weight, color)
            } else {
                center(ui, r, s, size, weight, color)
            }
        };
        let (mid, size) = (a.height() * 0.5, look.size() - 1.);
        // The words stay where they are when the row below them comes up.
        ui.opacity = old * if look == Look::Words { 1. } else { 1. - part(open * 2.) };
        if look.hangs() {
            put(ui, mid - 11., 22., &self.name(), size, Weight::Bold, self.ink(1.))
        } else {
            let (row, top) = (size * 1.25, if look == Look::Cover { 8. } else { mid - size * 0.625 - 10. });
            put(ui, top, row, &tune.title, size, Weight::Bold, self.ink(1.));
            put(ui, top + row, 19., &tune.artist, 14., Weight::Medium, self.ink(if look == Look::Words { 0.95 } else { 0.7 }));
        }
        ui.opacity = old * if look == Look::Words { 0. } else { part(open * 2. - 1.) };
        if self.extra.lyrics.is_some() {
            put(ui, if look == Look::Cover { 16. } else { mid - 12. }, 25., &tr("Lyrics unavailable"), size.min(19.), Weight::Semibold, self.ink(0.65))
        } else if ui.opacity > 0.01 {
            spinner(ui, a.center(), 1.)
        }
        ui.opacity = old
    }
    /// The song in one line.
    fn name(&self) -> String {
        let tune = &self.tune;
        if tune.artist.is_empty() { tune.title.clone() } else { format!("{}, {}", tune.title, tune.artist) }
    }
    /// `b` is the box.
    fn words(&self, ui: &mut Ui, b: Rect) {
        let (tune, look, cover) = (&self.tune, self.look(), self.look() == Look::Cover);
        // The button that closes the box has a place beside them.
        let a = match look {
            Look::Cover => sub(b, 20., 13., WIDE - 54., 76.),
            Look::Glass => sub(b, 36., 8., WIDE - 72., 50.),
            Look::Words => sub(b, 8., 2., WIDEST - 16., 70.),
            // They go down between the two places, and are set anew on the way while nobody sees it.
            Look::Island | Look::Pop => {
                let half = self.open >= 0.5;
                if look == Look::Pop && !half {
                    return self.news(ui, b);
                }
                ui.opacity *= part((self.open.clamp(0., 1.) - 0.5).abs() * 2.4 - 0.2);
                let (wide, y) = if half { (360., b.height() - 28.) } else { (252., 22.) };
                Rect::from_center_size(vec2(b.center().x, b.top() + y), vec2(wide, 38.))
            }
        };
        let page = self.lyrics();
        let Some(Page::Lyrics(l)) = page.as_deref().filter(|_| !self.rows.is_empty()) else { return self.no_words(ui, a) };
        let now = (self.now as u64).saturating_add_signed(tune.offset);
        let n = self.rows.partition_point(|r| r.0.from <= now).saturating_sub(1);
        if self.moving() {
            let show = kinetic::Show {
                laid: &self.rows,
                lyrics: l,
                look: tune.look,
                line: tune.mode == LyricMode::Line,
                accent: tune.accent,
                other: tune.other,
                halo: self.halo.unwrap(),
                beat: 0.,
                now,
            };
            if tune.playing {
                ui.ctx.request_repaint()
            }
            let (a, base) = match look {
                Look::Cover => (sub(b, 8., 2., WIDE - 16., 89.), 18.),
                Look::Words => (sub(b, 0., -30., WIDEST, 106.), 23.),
                _ => (sub(b, 20., 1., WIDE - 40., 64.), 14.),
            };
            return kinetic::show(ui, a, base, &show);
        }
        let since = now.saturating_sub(self.rows[n].0.from) as f32 / 1000.;
        let t = if tune.still || n == 0 { 1. } else { (since / if cover { 0.5 } else { 0.36 }).min(1.) };
        // Fast at first, and then slower.
        let go = 1. - (1. - t).powi(3);
        let soft = if cover { Feather { top: 8., bottom: 16., ..Default::default() } } else { Feather { top: 7., bottom: 7., ..Default::default() } };
        let mask = ui.painter().add_mask(a.expand2(vec2(4., if cover { 6. } else { 5. })), 0., false, soft);
        let old = std::mem::replace(&mut ui.mask, mask);
        let room = vec2(a.width(), if cover { 58. } else { a.height() });
        let lay = |ui: &mut Ui, n: usize| {
            let i = self.rows.get(n)?.0.line?;
            Some(self.laid(ui, &l.lines[i].words, room))
        };
        let laid = lay(ui, n);
        let past = (t < 1.).then(|| lay(ui, n - 1)).flatten();
        let high = |l: &Option<Rc<TextLayout>>| l.as_ref().map_or(self.look().size() * 1.12, |l| l.size.y);
        if cover {
            // A list that goes up by one line. The next one waits below.
            let dots = |line: &Option<Rc<TextLayout>>, y: f32| a.min + if line.is_some() { vec2(0., y) } else { vec2(22., y + 14.) };
            const GAP: f32 = 6.;
            let start = (high(&past) + GAP) * (1. - go);
            if t < 1. {
                self.line(ui, l, n - 1, past.as_ref(), dots(&past, start - high(&past) - GAP), now, 1. - part(t / 0.5), true)
            }
            self.line(ui, l, n, laid.as_ref(), dots(&laid, start), now, lerp(0.36, 1., go), true);
            // Only if there is room for a whole row of it.
            let fits = high(&laid) + GAP + self.look().size() < 66.;
            if let Some(next) = lay(ui, n + 1).filter(|_| fits) {
                self.line(ui, l, n + 1, Some(&next), a.min + vec2(0., start + high(&laid) + GAP), now, 0.36 * go, false)
            }
        } else {
            let place = |line: &Option<Rc<TextLayout>>, y: f32| a.center() + vec2(0., y) - line.as_ref().map_or(Vec2::ZERO, |l| l.size * 0.5);
            if t < 1. {
                self.line(ui, l, n - 1, past.as_ref(), place(&past, -20. * go), now, 1. - part(t / 0.6), true)
            }
            self.line(ui, l, n, laid.as_ref(), place(&laid, 20. * (1. - go)), now, go, true)
        }
        ui.mask = old;
        if tune.playing {
            // Nothing moves once a line is sung, until the next one.
            let next = self.rows.get(n + 1).map_or(1000, |r| r.0.from.saturating_sub(now));
            let row = &self.rows[n].0;
            let busy = t < 1. || row.line.is_none() || row.words.last().is_some_and(|w| now < w.until + 500) && tune.mode != LyricMode::Line && !tune.still;
            ui.ctx.request_repaint_after(Duration::from_millis(if busy { 8 } else { next.clamp(8, 500) }))
        }
    }
    /// What just began to play.
    fn news(&self, ui: &mut Ui, b: Rect) {
        let old = ui.opacity;
        ui.opacity *= 1. - part(self.open * 2.4);
        text(ui, sub(b, 70., 13., 196., 22.), &self.tune.title, 15.5, Weight::Bold, WHITE);
        text(ui, sub(b, 70., 35., 196., 19.), &self.tune.artist, 13.5, Weight::Medium, self.tune.accent);
        ui.opacity = old
    }
    /// The cover and the bars of the island, which are there all the time.
    fn head(&self, ui: &mut Ui, b: Rect) {
        let (t, tune) = (part(self.open), &self.tune);
        // The small ones: how large the cover is, how far from the edges, and how low the bars are.
        let (small, x, y, bars) = if self.look() == Look::Pop { (46., 12., 11., 34.) } else { (26., 12., 9., 22.) };
        let side = lerp(small, 98., t);
        self.art(ui, sub(b, lerp(x, 20., t), lerp(y, 20., t), side, side), lerp(small * 0.27, 16., t));
        let mid = b.min + vec2(b.width() - lerp(26., 58., t), lerp(bars, 28., t));
        let live = tune.playing && !tune.still;
        for n in 0..5 {
            let k = n as f32;
            let s = self.now as f32 / 1000.;
            let high = if let Some(heard) = self.heard.filter(|_| live) {
                4. + 11. * heard[n]
            } else if live {
                // Another device tells how far it is, but not how it sounds.
                4. + 10. * ((s * (3.1 + k * 0.83) + k * 1.7).sin() * (s * 1.9 + k).sin()).abs()
            } else {
                4.
            };
            ui.painter().fill(Rect::from_center_size(mid + vec2((k - 2.) * 5.5, 0.), vec2(3., high)), Corner::Capsule, tune.accent)
        }
        if live {
            ui.ctx.request_repaint_after(Duration::from_millis(if tune.eco { 120 } else { 33 }))
        }
    }
    fn track(&self, ui: &mut Ui, r: Rect) {
        let share = (self.now / self.tune.duration.max(1) as f64).clamp(0., 1.) as f32;
        ui.painter().fill(r, Corner::Capsule, self.ink(0.2));
        ui.painter().fill(sub(r, 0., 0., (r.width() * share).max(r.height()), r.height()), Corner::Capsule, self.ink(0.95));
        if self.tune.playing {
            ui.ctx.request_repaint_after(Duration::from_millis(250))
        }
    }
    /// What is only there while the pointer is on the box.
    fn controls(&mut self, ui: &mut Ui, b: Rect) {
        let (tune, cover) = (self.tune.clone(), self.look() == Look::Cover);
        let old = ui.opacity;
        let look = self.look();
        if look.hangs() {
            self.head(ui, b)
        }
        if cover {
            self.track(ui, sub(b, 20., b.height() - 11., WIDE - 40., 3.))
        }
        let shown = part((self.open - 0.4) / 0.5);
        if shown <= 0.01 {
            return;
        }
        ui.opacity = old * shown;
        // They come up the last bit.
        let b = b.translate(vec2(0., 8. * (1. - shown)));
        let mut close = vec2(WIDE - 20., 20.);
        let (at, gap, size) = if look.hangs() {
            text(ui, sub(b, 134., 20., 192., 23.), &tune.title, 16., Weight::Bold, WHITE);
            text(ui, sub(b, 134., 42., 192., 20.), &tune.artist, 14., Weight::Medium, tune.accent);
            self.track(ui, sub(b, 134., 73., 248., 5.));
            let time = |ms: f64| format!("{}:{:02}", ms as u64 / 60_000, ms as u64 / 1000 % 60);
            text(ui, sub(b, 134., 82., 60., 17.), &time(self.now), 12., Weight::Medium, tune.accent);
            right(ui, sub(b, 322., 82., 60., 17.), &time(tune.duration as f64), 12., Weight::Medium, tune.accent);
            close = vec2(378., 28.);
            (vec2(258., 116.), 56., 22.)
        } else if look == Look::Words {
            // The name and the buttons lie in the middle together.
            let name = self.name();
            let wide = ui.layout_text(&name, &TextStyle::new(14.).weight(Weight::Semibold)).size.x.min(196.).ceil() + 2.;
            let from = (WIDEST - wide - 150.) * 0.5;
            text(ui, sub(b, from, 80., wide, 20.), &name, 14., Weight::Semibold, WHITE);
            close = vec2(from + wide + 138., 90.);
            (vec2(from + wide + 66., 90.), 36., 17.)
        } else if cover {
            self.art(ui, sub(b, 20., 107., 42., 42.), 9.);
            text(ui, sub(b, 73., 108., 160., 21.), &tune.title, 15., Weight::Bold, WHITE);
            text(ui, sub(b, 73., 129., 160., 19.), &tune.artist, 13., Weight::Medium, Color::white(0.7));
            (vec2(WIDE - 72., 128.), 42., 21.)
        } else {
            center(ui, sub(b, 36., 59., WIDE - 72., 20.), &self.name(), 13.5, Weight::Medium, self.ink(0.78));
            self.track(ui, sub(b, 28., 91., WIDE - 56., 5.));
            (vec2(WIDE * 0.5, 128.), 62., 24.)
        };
        ui.enabled = shown > 0.6;
        let main = if tune.playing { (Icon::Pause, "Pause") } else { (Icon::Play, "Play") };
        let [previous, toggle, next] = tune.can;
        let buttons = [
            (Press::Previous, Icon::Backward, "Previous", at - vec2(gap, 0.), size, previous),
            (Press::Toggle, main.0, main.1, at, size * 1.32, toggle),
            (Press::Next, Icon::Forward, "Next", at + vec2(gap, 0.), size, next),
            (Press::Close, Icon::Close, "Close", close, 12., true),
        ];
        for (press, icon, label, mid, size, can) in buttons {
            let wide = if press == Press::Close { 28. } else { gap.min(40.) };
            let clicked = ui.add_enabled(can && ui.enabled, |ui| {
                let (r, h) = hit(ui, label, Rect::from_center_size(b.min + mid, Vec2::splat(wide)), tr(label));
                let gel = PressEffect::update(ui.ctx, &r, 1.);
                let mut p = ui.painter();
                p.fill(gel.rect, Corner::Capsule, self.ink(0.13 * h));
                p.icon(gel.rect.center(), size * gel.scale, icon, self.ink(if press == Press::Close && look != Look::Words { 0.6 + 0.4 * h } else { 1. }));
                r.clicked()
            });
            if clicked {
                self.pressed.push(press)
            }
        }
    }
}
impl Face {
    /// Turns the finished picture into what the window shows.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&self, cutter: &mut cut::Cutter, rgba: &[u8], out: &mut [u8], wide: usize, scale: f32, grip: f32) {
        let look = self.look();
        if look == Look::Words {
            return cutter.words(rgba, out, wide, scale, self.at);
        }
        let shade = match look {
            Look::Island | Look::Pop => 0.25,
            Look::Glass => 0.2,
            _ => 0.36,
        };
        let shape = cut::Shape { at: self.at, radius: look.corner(self.open), grip, shade };
        if look == Look::Glass && self.behind.is_none() {
            return cutter.clear(rgba, out, wide, scale, shape, 0.5 * self.tune.set.dark.clamp(0., 1.));
        }
        cutter.cut(rgba, out, wide, scale, shape)
    }
}
impl App for Face {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.reduce_motion = self.tune.still;
        self.load(ctx);
        self.ground(ctx);
        if self.since.0 != self.tune.uri {
            self.since = (self.tune.uri.clone(), ctx.time)
        }
        let came = if self.tune.still { 1. } else { part((ctx.time - self.since.1) as f32 / 0.35) };
        if came < 1. {
            ctx.request_repaint()
        }
        let (at, screen, look) = (self.at, ctx.screen, self.look());
        region(ctx, "lyric-box", screen, |ui| {
            // Words without a box may reach over its edge.
            let (room, corner) = if look == Look::Words { (at.expand(ROOM * 0.8), 0.) } else { (at, look.corner(self.open)) };
            ui.mask = ui.painter().add_mask(room, corner, false, Feather::default());
            // What is in the box keeps its shape while the box stretches.
            let (wide, high) = (look.wide(self.open), look.high(self.open));
            let b = Rect::from_min_size(vec2(at.center().x - wide * 0.5, at.center().y - high * 0.5), vec2(wide, high));
            ui.opacity = came;
            self.words(ui, b);
            ui.opacity = came;
            self.controls(ui, b);
        });
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use rust_glass::headless::Headless;
    use cut::{Cutter, Shape};

    pub fn tune(style: Style) -> Tune {
        Tune {
            uri: "test".into(),
            title: "Paper Lanterns".into(),
            artist: "The Quiet Harbour".into(),
            playing: true,
            loading: false,
            pos: 0.,
            at: Instant::now(),
            speed: 1.,
            duration: 60_000,
            can: [true; 3],
            offset: 0,
            mode: LyricMode::Fill,
            look: LyricLook { style, ..Default::default() },
            accent: Color::hex(0x7fc8ff),
            other: Color::hex(0xc59bff),
            still: false,
            eco: false,
            set: Settings { on: true, style, ..Default::default() },
            sound: None,
        }
    }
    pub fn extra() -> Extra {
        let lines = [(1000, "Hold me closer when the city sleeps"), (5000, "We are running"), (8000, "Every light is a promise that we never meant to keep"), (13_000, "Stay")];
        let lines = lines.map(|(start_ms, words)| lyrics::LyricLine { start_ms, words: words.into(), ..Default::default() }).to_vec();
        let page = Page::Lyrics(lyrics::Lyrics { sync_type: "LINE_SYNCED".into(), lines, ..Default::default() });
        let cover = (0..192 * 192).flat_map(|i| {
            let (x, y) = ((i % 192) as f32 / 192., (i / 192) as f32 / 192.);
            let [r, g, b] = if (x - 0.64).hypot(y - 0.45) < 0.17 { [246, 178, 107] } else if y > 0.62 + 0.05 * (x * 7.).sin() { [110, 30, 46] } else { [(23. + 200. * y) as u8, (50. + 60. * y) as u8, 74] };
            [r, g, b, 255]
        }).collect();
        Extra { uri: "test".into(), lyrics: Some(Some(Arc::new(page))), cover: Some(Some(Arc::new((192, 192, cover)))) }
    }

    #[test]
    fn white_words_can_be_read_on_every_cover() {
        for c in [[255, 255, 255], [255, 255, 0], [0, 255, 255], [250, 200, 180]] {
            let cover = (8, 8, [c[0], c[1], c[2], 255].repeat(64));
            for p in Cloth::of(&cover).unwrap().picture(0.3).chunks_exact(4) {
                let light = p[2] as f32 * 0.3 + p[1] as f32 * 0.59 + p[0] as f32 * 0.11;
                assert!(light < 99., "{c:?} became {p:?}")
            }
        }
        // And black stays black.
        assert!(Cloth::of(&(8, 8, [0, 0, 0, 255].repeat(64))).unwrap().picture(0.).chunks_exact(4).all(|p| p == [0, 0, 0, 255]))
    }
    #[test]
    fn only_the_box_and_its_shadow_are_left() {
        let (w, h) = (PICTURE.x as usize, PICTURE.y as usize);
        let at = Rect::from_min_size(vec2(ROOM, ROOM), vec2(WIDE, Look::Cover.high(0.)));
        let (rgba, mut out) = (vec![200u8; w * h * 4], vec![9u8; w * h * 4]);
        let shape = |radius| Shape { at, radius, grip: 0., shade: 0.36 };
        Cutter::default().cut(&rgba, &mut out, w, 1., shape(Look::Cover.corner(0.)));
        // The same picture again, and one of another shape, with what is remembered.
        let (mut cutter, mut again) = (Cutter::default(), vec![0u8; w * h * 4]);
        for radius in [5., Look::Cover.corner(0.), Look::Cover.corner(0.)] {
            cutter.cut(&rgba, &mut again, w, 1., shape(radius))
        }
        assert!(again == out);
        let px = |x: f32, y: f32| <[u8; 4]>::try_from(&out[(y as usize * w + x as usize) * 4..][..4]).unwrap();
        assert_eq!(px(ROOM + 100., ROOM + 40.), [200, 200, 200, 255]);
        assert_eq!(px(1., 1.), [0; 4]);
        assert_eq!(px(PICTURE.x - 1., PICTURE.y - 1.), [0; 4]);
        // Its corners are round, and there is a shadow below it, which is black.
        assert!(px(ROOM + 1., ROOM + 1.)[3] < 120);
        let below = px(ROOM + 175., ROOM + 112.);
        assert!(below[..3] == [0; 3] && (20..120).contains(&below[3]), "{below:?}");
        for p in out.chunks_exact(4) {
            assert!(p[..3].iter().all(|c| *c <= p[3]), "colors are multiplied by alpha: {p:?}")
        }
    }

    /// Pictures of the box over a colorful screen, into the folder `LYRIC_BOX_OUT`.
    #[test]
    #[ignore = "needs a GPU"]
    fn pictures_of_the_box() {
        let out = PathBuf::from(std::env::var("LYRIC_BOX_OUT").expect("LYRIC_BOX_OUT"));
        let scale = 1.5;
        let (w, h) = ((PICTURE.x * scale) as u32, (PICTURE.y * scale) as u32);
        let mut screens = Vec::new();
        for kind in 0..2 {
            let mut px = Vec::new();
            for y in 0..h {
                for x in 0..w {
                    let stripe = (x / 24 + y / 24) % 2 == 0;
                    px.extend(match kind {
                        0 if stripe => [60, (x * 255 / w) as u8, 230, 255],
                        0 => [(y * 255 / h) as u8, 140, 40, 255],
                        // A white page with lines of text.
                        _ if y % 26 < 9 && x % 97 > 14 => [60, 60, 60, 255],
                        _ => [250, 250, 250, 255],
                    })
                }
            }
            screens.push(px)
        }
        use Look::{Cover, Glass, Island, Pop, Words};
        for (name, look, style, open, ms, screen, words) in [
            ("small", Cover, Style::Classic, 0., 2400., 1, true),
            ("two-rows", Cover, Style::Classic, 0., 10_000., 0, true),
            ("open", Cover, Style::Classic, 1., 2400., 0, true),
            ("half", Cover, Style::Classic, 0.6, 2400., 1, true),
            ("change", Cover, Style::Classic, 0., 5120., 0, true),
            ("vine", Cover, Style::Vine, 0., 2600., 0, true),
            ("vine-open", Cover, Style::Vine, 1., 11_000., 1, true),
            ("stardust-open", Cover, Style::Stardust, 1., 11_000., 1, true),
            ("no-lyrics", Cover, Style::Classic, 0., 100., 0, false),
            ("no-lyrics-open", Cover, Style::Classic, 1., 100., 0, false),
            ("glass", Glass, Style::Classic, 0., 2400., 0, true),
            ("glass-open", Glass, Style::Classic, 1., 10_000., 0, true),
            ("glass-bright", Glass, Style::Classic, 1., 10_000., 1, true),
            ("glass-game", Glass, Style::Classic, 1., 2400., 2, true),
            ("glass-game-small", Glass, Style::Classic, 0., 2400., 3, true),
            ("island", Island, Style::Classic, 0., 2400., 1, true),
            ("island-two-rows", Island, Style::Classic, 0., 10_000., 0, true),
            ("island-half", Island, Style::Classic, 0.6, 10_000., 0, true),
            ("island-open", Island, Style::Classic, 1., 10_000., 1, true),
            ("island-no-lyrics", Island, Style::Classic, 0., 100., 0, false),
            ("pop", Pop, Style::Classic, 0., 2400., 1, true),
            ("pop-half", Pop, Style::Classic, 0.6, 2400., 1, true),
            ("pop-open", Pop, Style::Classic, 1., 2400., 1, true),
            ("words", Words, Style::Classic, 0., 2400., 1, true),
            ("words-open", Words, Style::Classic, 1., 10_000., 1, true),
            ("words-colors", Words, Style::Classic, 1., 5600., 0, true),
            ("words-vine", Words, Style::Vine, 0., 2600., 1, true),
            ("words-stardust", Words, Style::Stardust, 0., 11_000., 0, true),
            ("words-no-lyrics", Words, Style::Classic, 1., 100., 1, false),
            ("glass-vine", Glass, Style::Vine, 0., 2600., 0, true),
        ] {
            let mut host = Headless::new(w, h, scale).unwrap();
            let mut now = tune(style);
            now.set.look = look;
            let mut face = Face::new(Arc::new(now));
            face.ready(&mut host.ctx);
            face.extra = extra();
            if !words {
                face.extra.lyrics = Some(None)
            }
            (face.open, face.now, face.bright) = (open, ms, screen == 1);
            face.heard = (look == Pop).then_some([1., 0.7, 0.4, 0.2, 0.]);
            face.at = Rect::from_min_size(vec2(ROOM, ROOM), vec2(look.wide(open), look.high(open)));
            // With a game there is no look at the screen.
            face.behind = (look == Glass && screen < 2).then(|| host.ctx.upload_bgra(None, w, h, screens[screen].clone()).unwrap());
            for _ in 0..40 {
                host.step(&mut face, 1. / 60., &[])
            }
            let start = Instant::now();
            for _ in 0..20 {
                host.step(&mut face, 1. / 60., &[]);
                host.pixels();
            }
            let ms = start.elapsed().as_secs_f32() * 50.;
            let mut cut_out = vec![0; (w * h * 4) as usize];
            let (pixels, mut cutter) = (host.pixels(), Cutter::default());
            let mut cut = || {
                let start = Instant::now();
                face.show(&mut cutter, &pixels, &mut cut_out, w as usize, scale, look.hangs() as u8 as f32);
                start.elapsed().as_secs_f32() * 1000.
            };
            println!("{name}: {ms:.1} ms for a picture, {:.1} ms to cut it out, {:.2} ms once the shape is known", cut(), cut());
            let under = &screens[screen % 2];
            let shown: Vec<u8> = cut_out.chunks_exact(4).zip(under.chunks_exact(4)).flat_map(|(a, b)| {
                let mix = |i: usize| (a[i] as f32 + b[i] as f32 * (1. - a[3] as f32 / 255.)) as u8;
                [mix(2), mix(1), mix(0), 255]
            }).collect();
            image::RgbaImage::from_raw(w, h, shown).unwrap().save(out.join(format!("{name}.png"))).unwrap()
        }
    }
}
