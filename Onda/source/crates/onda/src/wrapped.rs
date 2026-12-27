//! What was heard in a week, a month or a year, told as a story of a few moving pages. All of it
//! comes from the numbers on this computer.
use super::*;
use listening::Sums;
use std::{f32::consts::TAU, rc::Rc};

/// How long a page stays, in seconds.
const STAYS: f64 = 6.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leaf {
    Hello,
    Time,
    Artist,
    Songs,
    When,
    End,
}
fn leaves(s: &Sums) -> Vec<Leaf> {
    let there = |l: &Leaf| match l {
        Leaf::Artist => !s.top_artists.is_empty(),
        Leaf::Songs => !s.top_songs.is_empty(),
        Leaf::When => listening::peak(&s.hours).is_some(),
        _ => true,
    };
    [Leaf::Hello, Leaf::Time, Leaf::Artist, Leaf::Songs, Leaf::When, Leaf::End].into_iter().filter(there).collect()
}

pub struct Story {
    opened: f64,
    closing: Option<f64>,
    /// Which page, and since when.
    page: usize,
    since: f64,
    range: usize,
    sums: Rc<Sums>,
    tones: [Color; 4],
}
impl Story {
    pub fn close(&mut self, now: f64) -> bool {
        let first = self.closing.is_none();
        self.closing.get_or_insert(now);
        first
    }
}

/// From 0 to 1 with a small swing, `late` seconds after a page came.
fn come(t: f32, late: f32) -> f32 {
    let t = t - late;
    if t <= 0. { 0. } else { 1. - (-6.5 * t).exp() * ((9. * t).cos() + 0.72 * (9. * t).sin()) }
}
/// Runs `f` with what it draws moved and faded by how far it has come.
fn enter(ui: &mut Ui, s: f32, f: impl FnOnce(&mut Ui, f32)) {
    let old = ui.opacity;
    ui.opacity *= s.clamp(0., 1.);
    f(ui, (1. - s) * 46.);
    ui.opacity = old
}
/// Words in the middle, smaller if they would not fit.
fn big(ui: &mut Ui, a: Rect, s: &str, mut size: f32, color: Color) {
    while size > 16. && ui.ctx.measure(s, size, Weight::Bold).x > a.width() {
        size -= 2.
    }
    center(ui, a, s, size, Weight::Bold, color)
}

/// Large soft lights that drift over a dark ground.
pub fn lights(ui: &mut Ui, a: Rect, tones: [Color; 4], glow: ImageId, t: f32, much: f32) {
    let mut p = ui.painter();
    p.fill(a, 0., tones[0].lerp(Color::black(1.), 0.82));
    let most = a.width().max(a.height());
    for (n, tone) in tones.iter().enumerate() {
        let turn = n as f32 * TAU / 4. + t * (0.09 + 0.03 * n as f32);
        let at = a.center() + vec2(turn.cos() * a.width() * 0.36, (turn * 1.3).sin() * a.height() * 0.36);
        let size = most * (0.85 + 0.12 * (t * 0.5 + n as f32).sin());
        p.image(Rect::from_center_size(at, Vec2::splat(size)), 0., glow, UV, tone.fade(much))
    }
    p.fill(a, 0., Color::black(0.22))
}

impl Desk {
    pub fn open_story(&mut self, ctx: &mut Context, sums: Rc<Sums>) {
        let art = listening::picture(sums.top_songs.first().map_or("", |t| &t.art));
        let tones = self.card_tones(&art, None);
        self.v.story = Some(Story { opened: ctx.time, closing: None, page: 0, since: ctx.time, range: self.listening.range, sums, tones });
        ctx.close_popups();
        ctx.request_repaint()
    }
    pub fn story(&mut self, ctx: &mut Context) {
        let Some(mut s) = self.v.story.take() else { return };
        let (now, still) = (ctx.time, self.extra.reduce);
        let shown = match s.closing {
            Some(_) if still => 0.,
            None if still => 1.,
            Some(at) => (1. - stage::phase(now, at, 0.25)).clamp(0., 1.),
            None => stage::phase(now, s.opened, 0.35),
        };
        if s.closing.is_some() && shown <= 0.001 {
            return;
        }
        let all = leaves(&s.sums);
        let last = all.len() - 1;
        let mut step = 0i32;
        for (key, by) in [(Key::Left, -1), (Key::Right, 1), (Key::Space, 1), (Key::Enter, 1)] {
            if ctx.input.take_key(key) {
                step = by
            }
        }
        if ctx.input.take_key(Key::Escape) {
            s.close(now);
        }
        let screen = ctx.screen;
        let layer = ctx.layer(Id::new("story"), Order::Modal);
        ctx.clear_focus_list();
        let glow = *self.v.card_glow.get_or_insert_with(|| glow(ctx));
        let mut ui = Ui::new(ctx, layer, Id::new("story"), screen);
        let ui = &mut ui;
        ui.opacity = shown;
        ui.spacing = 0.;
        // Pressed on the left it goes back, and forth everywhere else.
        for (key, a, by, label) in [("story-back", sub(screen, 0., 0., screen.width() * 0.3, screen.height()), -1, tr("Back")), ("story-on", sub(screen, screen.width() * 0.3, 0., screen.width() * 0.7, screen.height()), 1, tr("Next"))] {
            if hit(ui, key, a, label).0.clicked() {
                step = by
            }
        }
        let t = if still { 100. } else { (now - s.since) as f32 };
        self.story_ground(ui, screen, &s, glow, if still { 0. } else { (now - s.opened) as f32 });
        let wide = (screen.width() - 48.).min(560.);
        let tall = (screen.height() - 110.).min(620.);
        let a = Rect::from_center_size(screen.center() + vec2(0., 14.), vec2(wide, tall));
        self.story_leaf(ui, a, all[s.page.min(last)], &s, t);
        // How far it is, a bar for each page.
        let bars = Rect::from_center_size(vec2(screen.center().x, 26.), vec2((screen.width() - 140.).min(560.), 4.));
        let w = (bars.width() - 6. * last as f32) / all.len() as f32;
        let part = ((now - s.since) / STAYS).clamp(0., 1.) as f32;
        for n in 0..all.len() {
            let b = sub(bars, n as f32 * (w + 6.), 0., w, 4.);
            let full = if n < s.page || still && n == s.page { 1. } else if n == s.page { part } else { 0. };
            let mut p = ui.painter();
            p.fill(b, 2., Color::white(0.25));
            if full > 0. {
                p.fill(sub(b, 0., 0., (w * full).max(4.), 4.), 2., WHITE)
            }
        }
        // Below the buttons of the window.
        if icon(ui, "story-close", sub(screen, screen.width() - 58., 48., 38., 38.), Icon::Close, tr("Close"), false) {
            s.close(now);
        }
        if s.closing.is_none() {
            if !still && step == 0 && s.page < last && now - s.since > STAYS {
                step = 1
            }
            let next = (s.page as i32 + step).clamp(0, last as i32) as usize;
            if next != s.page {
                (s.page, s.since) = (next, now)
            } else if step > 0 && s.page == last {
                s.close(now);
            }
        }
        if !still {
            // The last page comes to rest, except for the light behind it.
            ui.ctx.request_repaint_after(Duration::from_millis(if self.eco() { 33 } else { 8 }))
        }
        ui.ctx.request_repaint_after(Duration::from_millis(400));
        self.v.story = Some(s)
    }
    fn story_ground(&self, ui: &mut Ui, a: Rect, s: &Story, glow: ImageId, t: f32) {
        lights(ui, a, s.tones, glow, t + s.page as f32 * 9., 0.5)
    }
    fn story_leaf(&mut self, ui: &mut Ui, a: Rect, leaf: Leaf, s: &Story, t: f32) {
        let (w, mid, sums) = (a.width(), a.height() * 0.5, s.sums.clone());
        let soft = Color::white(0.72);
        match leaf {
            Leaf::Hello => {
                let name = [tr("Your week"), tr("Your month"), tr("Your year"), tr("All your listening")][s.range];
                enter(ui, come(t, 0.15), |ui, y| big(ui, sub(a, 0., mid - 62. + y, w, 76.), name, 62., WHITE));
                enter(ui, come(t, 0.55), |ui, y| center(ui, sub(a, 0., mid + 22. + y, w, 30.), tr("told by Onda"), 20., Weight::Medium, soft))
            }
            Leaf::Time => {
                enter(ui, come(t, 0.1), |ui, y| center(ui, sub(a, 0., mid - 110. + y, w, 30.), tr("You listened for"), 21., Weight::Medium, soft));
                // The time runs up to what it is.
                let run = 1. - (1. - ((t - 0.3) / 1.7).clamp(0., 1.)).powi(4);
                let time = listening::length((sums.ms as f64 * run as f64) as u64);
                enter(ui, come(t, 0.25), |ui, y| big(ui, sub(a, 0., mid - 72. + y, w, 90.), &time, 68., WHITE));
                let line = tf("Plays: {plays} · Songs: {songs} · Artists: {artists}", &[("plays", &sums.plays.to_string()), ("songs", &sums.songs.to_string()), ("artists", &sums.artists.to_string())]);
                enter(ui, come(t, 1.6), |ui, y| big(ui, sub(a, 0., mid + 32. + y, w, 26.), &line, 17., soft));
                if sums.streak > 1 {
                    let days = tf("Days in a row: {n}", &[("n", &sums.streak.to_string())]);
                    enter(ui, come(t, 1.9), |ui, y| center(ui, sub(a, 0., mid + 64. + y, w, 26.), &days, 17., Weight::Semibold, s.tones[1].lerp(WHITE, 0.5)))
                }
            }
            Leaf::Artist => {
                let Some(top) = sums.top_artists.first() else { return };
                let size = (a.height() * 0.46).min(230.);
                let c = vec2(a.center().x, a.top() + a.height() * 0.42);
                enter(ui, come(t, 0.05), |ui, y| center(ui, sub(a, 0., c.y - a.top() - size * 0.5 - 58. + y, w, 28.), tr("Nobody played more for you than"), 19., Weight::Medium, soft));
                let grow = come(t, 0.3);
                {
                    let mut p = ui.painter();
                    for n in 0..3 {
                        // Rings that run away from the picture.
                        let q = ((t - 0.6) / 2.6 + n as f32 / 3.).rem_euclid(1.);
                        if t > 0.6 && t < 99. {
                            let r = size * (0.5 + 0.42 * q);
                            p.stroke(Rect::from_center_size(c, Vec2::splat(r * 2.)), r, 2., s.tones[n].lerp(WHITE, 0.3).fade((1. - q) * 0.6))
                        }
                    }
                }
                enter(ui, grow, |ui, _| self.cover(ui, Rect::from_center_size(c, Vec2::splat(size * grow.max(0.05))), &listening::picture(&top.art), true, Icon::User));
                let y0 = c.y - a.top() + size * 0.5 + 18.;
                enter(ui, come(t, 0.7), |ui, y| big(ui, sub(a, 0., y0 + y, w, 54.), &top.name, 44., WHITE));
                let line = format!("{} · {}", listening::length(top.ms), tf("Plays: {n}", &[("n", &top.plays.to_string())]));
                enter(ui, come(t, 1.), |ui, y| center(ui, sub(a, 0., y0 + 56. + y, w, 26.), &line, 17., Weight::Medium, soft))
            }
            Leaf::Songs => {
                let line = ((a.height() - 70.) / 5.).min(76.);
                let count = sums.top_songs.len().min(5);
                let top = (a.height() - 60. - line * count as f32) * 0.5;
                enter(ui, come(t, 0.05), |ui, y| big(ui, sub(a, 0., top + y, w, 44.), tr("Your songs"), 34., WHITE));
                for (n, song) in sums.top_songs.iter().take(count).enumerate() {
                    // The first one comes last.
                    let c = come(t, 0.35 + 0.28 * (count - 1 - n) as f32);
                    enter(ui, c, |ui, _| {
                        let b = sub(a, (1. - c) * if n % 2 == 0 { -140. } else { 140. }, top + 60. + line * n as f32, w, line - 6.);
                        ui.painter().fill(b, 16., Color::white(if n == 0 { 0.2 } else { 0.09 }));
                        let h = b.height();
                        center(ui, sub(b, 6., 0., 34., h), &(n + 1).to_string(), 20., Weight::Bold, WHITE);
                        self.cover(ui, sub(b, 44., 7., h - 14., h - 14.), &listening::picture(&song.art), false, Icon::Music);
                        let x = 44. + h;
                        text(ui, sub(b, x, h * 0.5 - 21., w - x - 76., 22.), &song.name, 17., Weight::Bold, WHITE);
                        text(ui, sub(b, x, h * 0.5 + 1., w - x - 76., 19.), &song.by, 13.5, Weight::Medium, soft);
                        right(ui, sub(b, w - 74., 0., 60., h), &format!("{}×", song.plays), 15., Weight::Semibold, soft)
                    })
                }
            }
            Leaf::When => {
                let Some(from) = listening::peak(&sums.hours) else { return };
                let r = (a.height() * 0.27).min(150.);
                let c = vec2(a.center().x, a.top() + a.height() * 0.36);
                let most = sums.hours.iter().copied().max().unwrap_or(1).max(1) as f32;
                let mut p = ui.painter();
                for (n, ms) in sums.hours.iter().enumerate() {
                    let much = (*ms as f32 / most).sqrt() * come(t, 0.2 + n as f32 * 0.035);
                    let (sin, cos) = ((n as f32 + 0.5) / 24. * TAU).sin_cos();
                    let way = vec2(sin, -cos);
                    p.line(c + way * (r * 0.42), c + way * (r * (0.46 + 0.54 * much.max(0.))), 7., s.tones[n % 4].lerp(WHITE, 0.35 + 0.4 * much.clamp(0., 1.)).fade(0.4 + 0.6 * much.clamp(0., 1.)))
                }
                drop(p);
                let y0 = c.y - a.top() + r + 22.;
                enter(ui, come(t, 1.), |ui, y| big(ui, sub(a, 0., y0 + y, w, 54.), listening::habit(from), 42., WHITE));
                let hour = |h: usize| format!("{:02}:00", h % 24);
                let line = tf("Mostly {from} to {to}", &[("from", &hour(from)), ("to", &hour(from + 2))]);
                enter(ui, come(t, 1.3), |ui, y| center(ui, sub(a, 0., y0 + 54. + y, w, 26.), &line, 18., Weight::Medium, soft))
            }
            Leaf::End => {
                enter(ui, come(t, 0.1), |ui, y| big(ui, sub(a, 0., mid - 96. + y, w, 62.), tr("Thanks for listening"), 46., WHITE));
                enter(ui, come(t, 0.4), |ui, y| big(ui, sub(a, 0., mid - 28. + y, w, 26.), tr("Counted only on this computer."), 16., soft));
                let label = tr("Share");
                let b = button_width(ui, label, 15., 64., 130.);
                let c = come(t, 0.7);
                enter(ui, c, |ui, y| {
                    if button(ui, "story-share", sub(a, (w - b) * 0.5, mid + 26. + y, b, 42.), label, Some(Icon::Share), 15., Tone::Main, true) {
                        self.open_stats_card(ui.ctx, &sums)
                    }
                })
            }
        }
    }
}

#[test]
fn a_story_leaves_out_what_is_not_there() {
    let mut s = Sums::default();
    assert_eq!(leaves(&s), [Leaf::Hello, Leaf::Time, Leaf::End]);
    s.hours[22] = 5;
    assert_eq!(leaves(&s), [Leaf::Hello, Leaf::Time, Leaf::When, Leaf::End]);
    assert_eq!((come(-1., 0.), come(0., 0.)), (0., 0.));
    assert!((come(4., 0.) - 1.).abs() < 1e-3)
}
