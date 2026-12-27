//! The drawer and the stage share the playback timeline and highlight settings.
use super::*;
use rust_glass::{
    text::TextLayout,
    widgets::scroll::{restore_scroll_offset, scroll_to},
};
use onda_core::readings::{self, LineReading};
use std::rc::Rc;
use sung::{look_of, looks, rest, rows, Row};

/// Kana above the words, in em of the line.
const RUBY: f32 = 0.42;
/// Lines are this much further apart where kana stand between them.
const RUBY_LEADING: f32 = 1.5;

/// The player tells its position 40 times a second, which light that moves over a letter shows.
/// This goes on evenly in between.
fn clock(ui: &mut Ui, pos: u64, playing: bool, speed: f32) -> u64 {
    let (id, time) = (ui.make_id("clock"), ui.ctx.time);
    let ms = match ui.ctx.try_get::<(f64, f64)>(id) {
        Some((ms, at)) if playing => steady(ms, (time - at) * 1000. * speed as f64, pos as f64),
        _ => pos as f64,
    };
    ui.ctx.set(id, (ms, time));
    ms as u64
}
fn steady(shown: f64, passed: f64, told: f64) -> f64 {
    let off = told - shown - passed;
    if off.abs() > 250. { told } else { (shown + passed + off * 0.12).max(shown) }
}

/// A line with what stands above and below it.
struct Stack {
    main: Rc<TextLayout>,
    /// Where what stands below begins.
    base: f32,
    /// First and last byte, where it goes, and the kana.
    ruby: Vec<(usize, usize, Vec2, Rc<TextLayout>)>,
    latin: Option<Rc<TextLayout>>,
    /// The line in the language of the listener.
    said: Option<Rc<TextLayout>>,
    height: f32,
}
impl Stack {
    fn new(ui: &mut Ui, words: &str, reading: Option<&LineReading>, show: [bool; 2], style: &TextStyle, said: Option<&str>) -> Self {
        let size = style.size;
        let kana = reading.map_or(&[][..], |r| if show[0] { &r.ruby } else { &[] });
        let main = ui.layout_text(words, &if kana.is_empty() { *style } else { style.leading(RUBY_LEADING) });
        let small = TextStyle::new(size * RUBY).weight(Weight::Bold);
        let mut ruby = Vec::with_capacity(kana.len());
        for r in kana {
            let Some((a, b)) = main.span(r.start, r.end) else { continue };
            let l = ui.layout_text(&r.text, &small);
            let (_, top, height) = main.caret(r.start);
            ruby.push((r.start, r.end, vec2((a + b - l.size.x) * 0.5, top + height * 0.5 - size * 0.46 - l.size.y), l))
        }
        let below = TextStyle { size: (size * 0.52).max(12.), weight: Weight::Semibold, ..*style };
        let latin = reading.filter(|r| show[1] && !r.roman.is_empty()).map(|r| ui.layout_text(&r.roman, &below));
        // The last line has no kana below it that need room.
        let base = main.size.y.max(size) - if ruby.is_empty() { 0. } else { size * 0.24 };
        let said = said.map(|s| ui.layout_text(s, &below));
        let height = base + latin.as_ref().map_or(0., |l| l.size.y) + said.as_ref().map_or(0., |l| l.size.y + size * 0.06);
        Self { main, base, ruby, latin, said, height }
    }
}

/// How far a line lags behind the one that is sung, `since` seconds after that began, as a part of the
/// way all of them go.
fn lag(since: f32, behind: f32) -> f32 {
    let go = |t: f32| if t <= 0. { 0. } else { 1. - (-8. * t).exp() * ((9. * t).cos() + 8. / 9. * (9. * t).sin()) };
    go(since) - go(since - behind * 0.05)
}
/// Text out of focus: the same text around its place, faint enough to add up to `color`.
fn soft_text(ui: &mut Ui, at: Vec2, l: &Rc<TextLayout>, color: Color, scale: f32, origin: Vec2, blur: f32) {
    const COUNT: usize = 9;
    let faint = Color { a: 1. - (1. - color.a.min(0.98)).powf(1. / COUNT as f32), ..color };
    for k in 0..COUNT {
        // Spread evenly over a disc.
        let (r, angle) = (((k as f32 + 0.5) / COUNT as f32).sqrt() * blur, k as f32 * 2.4);
        ui.painter().text_scaled(at + vec2(angle.cos(), angle.sin()) * r, l, faint, scale, origin)
    }
}

/// Three dots that light up one after the other until the singing goes on.
pub fn dots(ui: &mut Ui, at: Vec2, size: f32, part: f32, shown: f32, dim: Color, still: bool) {
    let r = size * 0.14;
    for k in 0..3 {
        let x = (part * 3. - k as f32).clamp(0., 1.);
        let hop = if still { 0. } else { (x * std::f32::consts::PI).sin() };
        let c = at + vec2((k as f32 - 1.) * size * 0.46, -hop * size * 0.14);
        let r = r * (1. + hop * 0.22) * shown;
        ui.painter().fill(Rect::from_center_size(c, Vec2::splat(r * 2.)), r, dim.lerp(WHITE, x * x * (3. - 2. * x)).fade(shown))
    }
}

/// A quiet switch below the lyrics.
fn chip(ui: &mut Ui, key: &str, a: Rect, label: &str, on: bool) -> bool {
    let (r, h) = hit(ui, key, a, label);
    let t = ui.ctx.animate_bool(r.id.with("on"), on, Tuning::SNAP).clamp(0., 1.);
    let gel = PressEffect::update(ui.ctx, &r, 1.);
    let corner = button_corner(gel.rect.height());
    let mut p = ui.painter();
    p.fill(gel.rect, corner, Color::white(0.08 + 0.07 * h + 0.17 * t));
    touch_light(&mut p, &gel, corner, 0.2);
    button_words(ui, a.expand2(vec2(4., 0.)), &gel, label, None, 12., Weight::Semibold, Color::white(0.62 + 0.38 * h.max(t)));
    r.clicked()
}

impl Desk {
    /// How the lines of a song are read, once that is worked out.
    fn readings(&mut self, uri: &str, l: &lyrics::Lyrics) -> Option<Arc<Vec<LineReading>>> {
        let (furigana, latin) = readings::wanted(l.lines.iter().map(|l| l.words.as_str()));
        if !(furigana && !self.extra.no_furigana || latin && self.extra.lyric_latin) {
            return None;
        }
        if let Some(found) = self.v.readings.get(uri) {
            return found.clone();
        }
        if self.v.readings.len() >= 60 {
            self.v.readings.clear()
        }
        self.v.readings.insert(uri.to_owned(), None);
        self.jobs.readings(uri.to_owned(), l.lines.iter().map(|l| l.words.clone()).collect());
        None
    }
    /// The lines of a song in the language of the listener. Asked for only while they are looked at.
    fn translation(&mut self, uri: &str, l: &lyrics::Lyrics) -> Option<Arc<Vec<String>>> {
        if !self.extra.lyric_translate || !uri.starts_with("spotify:track:") {
            return None;
        }
        if let Some(found) = self.v.translated.get(uri) {
            return found.clone();
        }
        if self.v.pane != Pane::Lyrics && !(self.v.expanded && self.v.stage.mode == 1) && self.v.idle.is_none() {
            return None;
        }
        if self.v.translated.len() >= 60 {
            self.v.translated.clear()
        }
        self.v.translated.insert(uri.to_owned(), None);
        self.jobs.translate(uri.to_owned(), l.lines.iter().map(|l| l.words.clone()).collect(), l.language.clone());
        None
    }
    /// Line `i` of the song that plays, translated.
    pub fn said(&self, l: &lyrics::Lyrics, i: usize) -> Option<String> {
        let uri = &self.audio.now_playing.as_ref()?.uri;
        let told = self.v.translated.get(uri).filter(|_| self.extra.lyric_translate)?.as_ref()?;
        told.get(i).filter(|s| told.len() == l.lines.len() && !s.is_empty()).cloned()
    }
    pub fn translated(&mut self, ctx: &mut Context, uri: String, found: Vec<String>, trouble: Option<onda_core::translate::Trouble>) {
        if let Some(e) = trouble {
            // Once is enough for a day without more.
            if !std::mem::replace(&mut self.v.translate_told, true) {
                ctx.toast(Some(Icon::Info), if e == onda_core::translate::Trouble::Spent { tr("The free translations for today are used up.") } else { tr("Couldn’t translate this song") })
            }
        }
        self.v.translated.insert(uri, Some(Arc::new(found)));
        ctx.request_repaint()
    }
    pub fn toggle_translation(&mut self, ctx: &mut Context) {
        self.extra.lyric_translate ^= true;
        self.v.translated.clear();
        self.v.translate_told = false;
        if self.extra.lyric_translate {
            ctx.toast(Some(Icon::Info), tr("The words of songs now go to MyMemory to be translated."))
        }
        self.save()
    }
    /// Who wrote the lyrics down, and how they can be read.
    fn verse_foot(&mut self, ui: &mut Ui, a: Rect, song: &Track, pos: u64, l: &lyrics::Lyrics, [flat, custom]: [bool; 2]) {
        let provider = l.provider_display_name.as_deref().or(l.provider.as_deref()).unwrap_or(tr("Lyrics"));
        let (furigana, latin) = readings::wanted(l.lines.iter().map(|l| l.words.as_str()));
        let sings = self.sings_along();
        let mut picked = None;
        let chips = [(furigana, tr("Furigana"), &mut self.extra.no_furigana, false), (latin, tr("Romanization"), &mut self.extra.lyric_latin, true)];
        let chips: Vec<_> = chips.into_iter().filter(|c| c.0).map(|c| (c.1, ui.ctx.measure(c.1, 12., Weight::Semibold).x + 20., c.2, c.3)).collect();
        let card = ui.ctx.measure(tr("Lyric card"), 12., Weight::Semibold).x + 20.;
        // Only the big lyrics can look another way.
        let own = if custom { ui.ctx.measure(tr("Customize"), 12., Weight::Semibold).x + 20. } else { 0. };
        let taken = chips.iter().map(|c| c.1 + 6.).sum::<f32>() + card + 6. + if custom { own + 6. } else { 0. };
        // The rest goes first where there is not enough room.
        let mut extra = vec![(tr("Translation"), 0., self.extra.lyric_translate)];
        if custom && l.sync_type != "UNSYNCED" {
            extra.extend([(tr("Karaoke"), 0., sings), (tr("Lyric quiz"), 0., self.v.quiz.is_some())])
        }
        for e in &mut extra {
            e.1 = ui.ctx.measure(e.0, 12., Weight::Semibold).x + 20.
        }
        while !extra.is_empty() && taken + extra.iter().map(|e| e.1 + 6.).sum::<f32>() > a.width() - 60. {
            extra.remove(0);
        }
        let taken = taken + extra.iter().map(|e| e.1 + 6.).sum::<f32>();
        let (size, color) = if flat { (13., Color::white(0.7)) } else { (12., MUTED) };
        let wide = (ui.ctx.measure(provider, size, Weight::Medium).x + 2.).min((a.width() - taken - 12.).max(0.));
        let mut x = if flat { 6. } else { (a.width() - wide - taken) * 0.5 };
        text(ui, sub(a, x, 0., wide, a.height()), provider, size, Weight::Medium, color);
        x = if flat { a.width() - taken } else { x + wide };
        let mut pressed = false;
        for (label, w, on) in extra {
            if chip(ui, label, sub(a, x + 6., a.height() * 0.5 - 12., w, 24.), label, on) {
                picked = Some(label)
            }
            x += w + 6.
        }
        for (label, w, flag, on) in chips {
            if chip(ui, label, sub(a, x + 6., a.height() * 0.5 - 12., w, 24.), label, *flag == on) {
                *flag ^= true;
                pressed = true
            }
            x += w + 6.
        }
        if chip(ui, "lyric-card", sub(a, x + 6., a.height() * 0.5 - 12., card, 24.), tr("Lyric card"), false) {
            self.open_lyric_card(ui.ctx, song, l, pos.saturating_add_signed(self.extra.offset as i64))
        }
        if custom {
            let b = sub(a, x + card + 12., a.height() * 0.5 - 12., own, 24.);
            self.v.wording = b;
            let open = ui.ctx.popup_open(Self::wording_id());
            if chip(ui, "customize", b, tr("Customize"), open) {
                ui.ctx.toggle_popup(Self::wording_id())
            }
        }
        if pressed {
            self.save()
        }
        match picked {
            Some(l) if l == tr("Translation") => self.toggle_translation(ui.ctx),
            Some(l) if l == tr("Karaoke") => self.karaoke(ui.ctx),
            Some(_) => self.toggle_quiz(),
            None => (),
        }
    }
    /// `own` lyrics look the way the listener chose. The small ones next to a page do not.
    pub fn verse(&mut self, ui: &mut Ui, a: Rect, song: &Track, pos: u64, big: bool, own: bool) {
        let key = Route::Lyrics(song.uri.clone());
        if song.uri.starts_with("spotify:track:") {
            self.ensure(&key)
        }
        let page = self.pages.get(&key).cloned();
        let Some(Page::Lyrics(l)) = page.as_deref() else {
            if self.loading.contains_key(&key) {
                spinner(ui, a.center(), 1.);
                return;
            }
            center(ui, a, tr("Lyrics unavailable"), 21., Weight::Bold, WHITE);
            if song.uri.starts_with("spotify:track:")
                && pill(
                    ui,
                    "retry",
                    Rect::from_center_size(a.center() + vec2(0., 54.), vec2(112., 36.)),
                    tr("Retry"),
                    Some(Icon::Repeat),
                    false,
                )
            {
                self.reload(key)
            }
            return;
        };
        let found = self.readings(&song.uri, l);
        let told = self.translation(&song.uri, l);
        let show = [!self.extra.no_furigana, self.extra.lyric_latin];
        let synced = l.sync_type != "UNSYNCED";
        let playing = self.audio.is_playing();
        let width = a.width().min(1380.);
        // Left aligned on the color of the cover, and what is sung stays white.
        let flat = big && css::spotify();
        // Black text needs a cover that is bright enough, and the big player is dark at the bottom.
        let dark = self.v.expanded || self.cover_color(Some((&song.art, song.color))).luma() < 0.36;
        let look = if own { self.extra.lyric_look } else { Default::default() };
        let loud = if own && self.sings_along() { 1.22 } else { 1. };
        let size = look.size * loud * if flat {
            (width * 0.034).clamp(24., 48.)
        } else if big {
            (width * 0.045).clamp(29., 64.)
        } else {
            20.
        } * [0.85, 1., 1.16][self.extra.lyric_size.min(2)];
        let centered = look.centered(big && !flat);
        let rtl = l.is_rtl && look.side == wording::Side::Auto || look.side == wording::Side::Right;
        let wrap = width * if big { 0.83 } else { 0.90 };
        let style = TextStyle::new(size).weight(Weight::Bold).family(look.family()).leading(look.spacing).wrap(wrap).align(if centered {
            TextAlign::Center
        } else if rtl {
            TextAlign::Right
        } else {
            TextAlign::Left
        });
        let small_style = TextStyle { size: size * 0.72, weight: Weight::Semibold, ..style };
        let b = rect(a.center().x - width * 0.5, a.top(), width, a.height() - 34.);
        let done = ui.in_rect(("verse", &song.uri, big), b, |ui| {
            ui.opacity *= look.opacity;
            let now = clock(ui, pos, playing, self.audio.speed).saturating_add_signed(self.extra.offset as i64);
            let source = (Arc::as_ptr(page.as_ref().unwrap()) as usize, found.as_ref().map_or(0, |r| Arc::as_ptr(r) as usize), told.as_ref().map_or(0, |r| Arc::as_ptr(r) as usize));
            if own && synced && self.v.quiz.is_some() && !self.v.bare_lyrics {
                self.quiz_page(ui, b, song, l, now, playing);
                return true;
            }
            let id = ui.make_id(("metric", wrap.to_bits(), size.to_bits(), (look.spacing.to_bits(), look.family(), look.side as u8), source, show, song.duration_ms));
            let pad = size * 0.78 * look.spacing;
            let voice_gap = size * 0.24;
            let said = |i: usize| told.as_ref().and_then(|t| t.get(i)).map(String::as_str).filter(|s| !s.is_empty());
            let reading = |i: usize| found.as_ref().and_then(|r| r.get(i));
            // The rows and how high they are while they are shown.
            let laid: Rc<Vec<(Row, f32)>> = ui.ctx.try_get(id).unwrap_or_else(|| {
                let height = |r: &Row| match r.line {
                    Some(i) => {
                        let mut h = Stack::new(ui, &l.lines[i].words, reading(i), show, &style, said(i)).height;
                        for (j, _) in &r.also {
                            h += voice_gap + Stack::new(ui, &l.lines[*j].words, reading(*j), show, &small_style, said(*j)).height;
                        }
                        h
                    }
                    None => size * 1.28,
                };
                let heights: Vec<f32> = rows(l, song.duration_ms).iter().map(height).collect();
                let v = Rc::new(rows(l, song.duration_ms).into_iter().zip(heights).map(|(r, h)| (r, h + pad)).collect::<Vec<_>>());
                ui.ctx.set(id, v.clone());
                v
            });
            if laid.is_empty() {
                return false;
            }
            if synced && look.style != wording::Style::Classic {
                self.staged(ui, b, song, l, &laid, found.as_deref(), now, playing);
                return true;
            }
            let active = if synced { laid.partition_point(|r| r.0.from <= now).checked_sub(1) } else { None };
            // Dots take no room before and after their time.
            let height = |n: usize| if laid[n].0.line.is_some() || active == Some(n) { laid[n].1 } else { 0. };
            let (lead, tail) = if synced { ((b.height() - size - pad).max(0.) * 0.5, (b.height() - laid.last().unwrap().1).max(0.) * 0.5) } else { (0., 0.) };
            let manual = ui.make_id("manual");
            if ui.ctx.input.scroll.y != 0. && ui.ctx.input.pointer.is_some_and(|p| b.contains(p)) {
                ui.ctx.set(manual, ui.ctx.time + 3.)
            }
            // Lyrics that come into sight are at their line already and have it lit. Only one that
            // comes next rolls and lights up.
            let (drawn, frame) = (id.with("drawn"), ui.ctx.frame);
            let opens = ui.ctx.try_get::<u64>(drawn).is_none_or(|f| f + 1 < frame);
            ui.ctx.set(drawn, frame);
            if opens {
                ui.ctx.set(manual, 0f64);
                for n in 0..laid.len() {
                    ui.ctx.set(id.with(("focus", n)), Spring::new((active == Some(n)) as u8 as f32))
                }
            }
            let resume = ui.ctx.try_get::<f64>(manual).unwrap_or(0.);
            let n = active.unwrap_or(0);
            let last = ui.ctx.try_get::<usize>(id.with("last")).filter(|_| !opens);
            let follow = synced && ui.ctx.time >= resume && (last != Some(n) || resume > 0.);
            let line_y = (lead + (0..n).map(height).sum::<f32>() + (height(n) - b.height()) * 0.5).max(0.);
            if follow && last.is_none() {
                restore_scroll_offset(ui, "lines", vec2(0., line_y))
            }
            let mode = if self.extra.reduce { LyricMode::Line } else { self.extra.lyric_mode };
            let tint = song.color.map(Color::hex).unwrap_or(accent_color()).lerp(WHITE, 0.80);
            let (tint, full_color) = look.color.map(Color::hex).map_or((tint, WHITE), |c| (c.lerp(WHITE, 0.35), c));
            let mut next = laid.get(active.map_or(0, |n| n + 1)).map(|r| r.0.from.saturating_sub(now).max(1));
            let mut wake = |ms: u64| next = Some(next.map_or(ms, |n| n.min(ms)));
            let fade = (b.height() * 0.22).min(size * 2.7);
            // The big lyrics of the listener move more: lines follow each other, and long notes swell.
            let power = if own && synced && !self.extra.reduce && !ui.ctx.theme.reduce_motion { look.motion / 0.6 } else { 0. };
            let since = active.map_or(9., |n| now.saturating_sub(laid[n].0.from) as f32 / 1000.);
            // How far the lines went when this one began.
            let went = active.and_then(|n| n.checked_sub(1)).map_or(0., |p| (height(n) + laid[p].1) * 0.5);
            let rolling = ui.ctx.time < resume;
            let accent = look.color.map_or_else(|| self.visualizer_colors()[0], Color::hex);
            ScrollArea::new().id("lines").height(b.height()).fade(fade, fade).show(ui, |ui| {
                ui.spacing = 0.;
                ui.space(lead);
                for (n, (line, full)) in laid.iter().enumerate() {
                    let on = active == Some(n);
                    let lit = ui.ctx.animate_bool(id.with(("focus", n)), on, Tuning::new(0.42, 0.86)).clamp(0., 1.);
                    let r = row(ui, if line.line.is_some() { *full } else { full * lit });
                    let behind = (n + 1).saturating_sub(active.unwrap_or(0)).min(6) as f32;
                    let r = if power > 0. && playing && !rolling && since < 1.6 { r.translate(vec2(0., went * lag(since, behind) * power.min(1.3))) } else { r };
                    if !ui.clip.intersects(&r) {
                        continue;
                    }
                    let distance = ((r.center().y - b.center().y) / b.height()).abs();
                    let shade = |sung: bool, h: f32| {
                        if !synced {
                            full_color
                        } else if flat {
                            match (sung, dark) {
                                (true, _) => Color::white(0.7),
                                (_, true) => Color::white(0.42),
                                _ => Color::black(0.62),
                            }
                            .lerp(WHITE, h)
                        } else {
                            tint.fade((0.43 - distance * 0.78).clamp(0.16, 0.43)).lerp(WHITE, h * 0.24)
                        }
                    };
                    // Lines grow from here.
                    let origin = vec2(
                        if centered {
                            b.center().x
                        } else if rtl {
                            b.right() - 8.
                        } else {
                            b.left() + 6.
                        },
                        r.center().y,
                    );
                    let Some(i) = line.line else {
                        if lit > 0.02 {
                            let side = if centered { 0. } else if rtl { -0.6 } else { 0.6 };
                            let part = now.saturating_sub(line.from) as f32 / (line.until - line.from).max(1) as f32;
                            dots(ui, origin + vec2(side * size, 0.), size, part, lit, shade(false, 0.), self.extra.reduce);
                            if on {
                                wake(if self.extra.reduce { 100 } else { 0 })
                            }
                        }
                        continue;
                    };
                    let voices = std::iter::once((i, &line.words, &style))
                        .chain(line.also.iter().map(|(j, words)| (*j, words, &small_style)));
                    let mut voice_y = r.top() + pad * 0.5;
                    for (j, vwords, vstyle) in voices {
                        let text = &l.lines[j].words;
                        let stack = Stack::new(ui, text, reading(j), show, vstyle, said(j));
                        let Stack { main, base, ruby, latin, said, height } = stack;
                        let vr = rect(r.left(), voice_y, r.width(), height);
                        voice_y += height + voice_gap;
                        let (response, h) = hit(ui, j, vr, text);
                        if response.clicked() && synced {
                            self.seek_active(l.lines[j].start_ms.saturating_add_signed(-(self.extra.offset as i64)));
                            ui.ctx.set(manual, 0.01f64)
                        }
                        let distance = ((vr.center().y - b.center().y) / b.height()).abs();
                        let shade = |sung: bool, h: f32| {
                            if !synced {
                                full_color
                            } else if flat {
                                match (sung, dark) {
                                    (true, _) => Color::white(0.7),
                                    (_, true) => Color::white(0.42),
                                    _ => Color::black(0.62),
                                }
                                .lerp(WHITE, h)
                            } else {
                                tint.fade((0.43 - distance * 0.78).clamp(0.16, 0.43)).lerp(WHITE, h * 0.24)
                            }
                        };
                        let origin = vec2(origin.x, vr.center().y);
                        let left = |x: &TextLayout| origin.x - x.size.x * if centered { 0.5 } else if rtl { 1. } else { 0. };
                        let at = vec2(left(&main), vr.center().y - height * 0.5);
                        let scale = 1. + if self.extra.reduce { 0. } else { lit * if flat { 0.07 } else if big { 0.12 } else { 0.065 } };
                        let dim = shade(active.is_some_and(|x| n < x), h);
                        let bright = dim.lerp(full_color, if on { 1. } else { lit.max(if flat { 0. } else { h * 0.5 }) });
                        // The last letters settle while the next line begins.
                        if synced && mode != LyricMode::Line && (on || lit > 0.01) {
                            let mut looks = looks(vwords, text, &main, now, l.is_rtl, mode == LyricMode::Word);
                            if power > 0. {
                                let glows = sung::swell(&mut looks, vwords, text, &main, now, l.is_rtl, power);
                                for (from, to, much) in glows {
                                    let much = much * lit * look.glow;
                                    let place = |x: f32| origin.x + (at.x + x - origin.x) * scale;
                                    let line = main.caret(from).1 + main.caret(from).2 * 0.5;
                                    let Some((x0, x1)) = main.span(from, to) else { continue };
                                    let c = vec2((place(x0) + place(x1)) * 0.5, origin.y + (at.y + line - origin.y) * scale);
                                    let halo = *self.v.card_glow.get_or_insert_with(|| glow(ui.ctx));
                                    let area = Rect::from_center_size(c, vec2((x1 - x0) * 1.5 + size * 1.6, size * 3.2));
                                    ui.painter().image(area, 0., halo, UV, accent.fade((0.55 * much).min(0.8)))
                                }
                            }
                            if !on {
                                for l in &mut looks {
                                    (l.1.lift, l.1.grow) = (l.1.lift * lit, l.1.grow * lit)
                                }
                            }
                            ui.painter().text_sung(at, &main, [dim, bright], scale, origin, |byte| look_of(&looks, byte));
                            for (start, end, to, kana) in &ruby {
                                // Kana go with the kanji they stand over.
                                let word = &text[*start..*end];
                                let count = word.chars().count();
                                let below = |byte: usize| {
                                    let x = kana.span(byte, byte + 1).map_or(0., |s| (s.0 + s.1) * 0.5 / kana.size.x.max(1.));
                                    let n = ((x * count as f32) as usize).min(count - 1);
                                    start + word.char_indices().nth(n).map_or(0, |c| c.0)
                                };
                                ui.painter().text_sung(at + *to, kana, [dim, bright], scale, origin, |byte| look_of(&looks, below(byte)).beside(to.x, RUBY))
                            }
                            if let Some(ms) = rest(vwords, now).filter(|_| on) {
                                wake(ms)
                            }
                        } else {
                            // Lines further away are out of focus, until someone looks for one.
                            let blur = if power > 0. && !on && !rolling { (distance * 7. - 0.4).clamp(0., 2.4) * power.min(1.2) * (1. - h) * (1. - lit) } else { 0. };
                            if blur > 0.3 {
                                soft_text(ui, at, &main, bright, scale, origin, blur)
                            } else {
                                ui.painter().text_scaled(at, &main, bright, scale, origin)
                            }
                            for (_, _, to, kana) in &ruby {
                                ui.painter().text_scaled(at + *to, kana, bright, scale, origin)
                            }
                        }
                        if let Some(l) = &latin {
                            ui.painter().text_scaled(vec2(left(l), at.y + base), l, dim.lerp(WHITE, lit).fade(0.72), scale, origin)
                        }
                        if let Some(s) = &said {
                            let y = at.y + height - s.size.y;
                            ui.painter().text_scaled(vec2(left(s), y), s, dim.lerp(accent.lerp(WHITE, 0.55), lit).fade(0.8), scale, origin)
                        }
                    }
                }
                ui.space(tail);
            });
            if let Some(ms) = next.filter(|_| synced && playing) {
                ui.ctx.request_repaint_after(Duration::from_millis(ms.max(if self.eco() { 33 } else { 8 })))
            }
            if follow {
                if last.is_some() {
                    scroll_to(ui, "lines", vec2(0., line_y))
                }
                ui.ctx.set(id.with("last"), n);
                ui.ctx.set(manual, 0f64)
            }
            true
        });
        if !done {
            center(ui, a, tr("Instrumental"), 22., Weight::Bold, MUTED);
            return;
        }
        if self.v.bare_lyrics {
            return;
        }
        self.verse_foot(ui, rect(b.left(), b.bottom() + 6., width, 26.), song, pos, l, [big && css::spotify(), own])
    }
}

#[test]
fn lines_that_lag_catch_up() {
    assert_eq!(lag(0., 3.), 0.);
    assert_eq!(lag(0.2, 0.), 0., "the first one leads");
    assert!(lag(0.1, 3.) > lag(0.1, 1.) && lag(0.1, 1.) > 0.);
    assert!(lag(1.6, 6.).abs() < 0.01);
}

#[test]
fn the_clock_runs_evenly_and_jumps_with_a_seek() {
    // Told every 25 ms, shown every 7.
    let (mut shown, mut steps) = (1000f64, Vec::new());
    for n in 1..200 {
        let told = 1000. + ((n * 7) / 25 * 25) as f64;
        let next = steady(shown, 7., told);
        steps.push(next - shown);
        shown = next
    }
    assert!((shown - 2393.).abs() < 25., "{shown}");
    assert!(steps[20..].iter().all(|s| (4. ..10.).contains(s)), "{steps:?}");
    assert_eq!(steady(5000., 7., 90_000.), 90_000.);
    assert_eq!(steady(5000., 7., 4900.), 5000., "never backwards for a little");
}

#[test]
#[ignore = "requires a graphics adapter"]
fn render_lyric_progress() {
    struct Demo;
    impl App for Demo {
        fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
            let a = ctx.screen;
            ctx.background().fill(a, 0., Color::hex(0x191927));
            region(ctx, "steps", a, |ui| {
                let line = lyrics::LyricLine { words: "Onda".into(), ..Default::default() };
                let words = sung::words(&line, 1000);
                let layout = ui.layout_text(&line.words, &TextStyle::new(44.).weight(Weight::Bold));
                for (i, ms) in [0, 250, 500, 2000].into_iter().enumerate() {
                    let p = vec2(236., 92. + 65. * i as f32);
                    let looks = looks(&words, &line.words, &layout, ms, false, false);
                    ui.painter().text_sung(p - layout.size * 0.5, &layout, [WHITE.fade(0.39), WHITE], 1., p, |byte| look_of(&looks, byte));
                }
            });
        }
    }
    let mut host = rust_glass::headless::Headless::new(472, 340, 1.).unwrap();
    host.settle(&mut Demo, 0.5);
    let frame = host.pixels();
    if let Some(path) = std::env::var_os("ONDA_TEST_PREVIEW") {
        image::save_buffer(path, &frame, 472, 340, image::ColorType::Rgba8).unwrap();
    }
    let light = |y: usize| {
        frame[472 * 4 * y..472 * 4 * (y + 60)]
            .chunks_exact(4)
            .map(|p| p[0] as u64)
            .sum::<u64>()
    };
    assert!(light(62) < light(127) && light(127) < light(192) && light(192) < light(257));
}
