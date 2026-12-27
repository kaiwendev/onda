//! The idle show: when nobody has touched the computer for a while and music plays, the cover, the
//! lyrics and a clock fill the screen. Anything that is pressed or moved ends it.
use super::*;
use sleeve::lerp;

/// Choices for the settings, in minutes. 0 is off.
pub const WAITS: [u32; 5] = [0, 1, 3, 5, 10];
/// The pointer has to move this far. A table that shakes does not count.
const MOVED: f32 = 8.;

pub struct Show {
    since: f64,
    ends: Option<f64>,
    /// Where the pointer was, and whether the window filled the screen before.
    pointer: Option<Vec2>,
    full: bool,
    expanded: bool,
}

/// How long nobody has touched the mouse or the keyboard.
#[cfg(windows)]
fn untouched() -> Option<Duration> {
    #[repr(C)]
    struct Last {
        size: u32,
        time: u32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetLastInputInfo(last: *mut Last) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetTickCount() -> u32;
    }
    let mut last = Last { size: 8, time: 0 };
    // It only fills the two numbers.
    let now = unsafe { if GetLastInputInfo(&mut last) == 0 { None } else { Some(GetTickCount()) } }?;
    Some(Duration::from_millis(now.wrapping_sub(last.time) as u64))
}
#[cfg(not(windows))]
fn untouched() -> Option<Duration> {
    None
}

impl Desk {
    pub fn start_idle(&mut self, ctx: &mut Context) {
        if self.v.idle.is_some() || self.audio.now_playing.is_none() {
            return;
        }
        ctx.close_popups();
        ctx.set_focus(None);
        self.v.idle = Some(Show { since: ctx.time, ends: None, pointer: None, full: self.v.fullscreen, expanded: self.v.expanded });
        self.v.fullscreen = true;
        ctx.request_repaint()
    }
    /// Looks whether it is time for it. Cheap enough for every frame.
    pub fn watch_idle(&mut self, ctx: &mut Context) {
        let after = self.extra.idle_after;
        if after == 0 || self.v.idle.is_some() || !self.audio.is_playing() || cfg!(test) {
            return;
        }
        if untouched().is_none_or(|t| t < Duration::from_secs(after as u64 * 60)) || self.v.mini_requested || self.in_game() {
            return;
        }
        // A game or a film in full screen has the screen, even while Onda does not step back for it.
        #[cfg(windows)]
        if game::a_screen_is_covered() && !self.v.fullscreen {
            return;
        }
        ctx.show_window();
        self.start_idle(ctx)
    }
    /// Draws it. `true` while it covers everything else.
    pub fn idle_show(&mut self, ctx: &mut Context) -> bool {
        let Some(mut show) = self.v.idle.take() else { return false };
        let now = ctx.time;
        let i = &ctx.input;
        let first = *show.pointer.get_or_insert(i.pointer.unwrap_or(Vec2::splat(-1.)));
        let moved = i.pointer.is_some_and(|p| first.x >= 0. && (p - first).length() > MOVED || first.x < 0.);
        // The window that grows moves the pointer by itself.
        let settled = now - show.since > 1.2;
        if !settled {
            show.pointer = i.pointer
        }
        let touched = i.pressed || i.secondary_clicked || !i.keys.is_empty() || i.scroll != Vec2::ZERO || settled && moved;
        if (touched || self.audio.now_playing.is_none()) && show.ends.is_none() {
            show.ends = Some(now);
            (self.v.fullscreen, self.v.expanded) = (show.full, show.expanded)
        }
        // What ended it is not meant for what lies below.
        let input = &mut ctx.input;
        input.keys.clear();
        (input.pressed, input.released, input.secondary_clicked, input.scroll) = (false, false, false, Vec2::ZERO);
        let still = self.extra.reduce;
        let t = match show.ends {
            Some(at) => 1. - stage::phase(now, at, if still { 0.01 } else { 0.3 }),
            None => stage::phase(now, show.since, if still { 0.01 } else { 0.9 }),
        };
        if show.ends.is_some() && t <= 0.001 {
            return false;
        }
        if t < 1. {
            ctx.request_repaint()
        }
        ctx.request_repaint_after(Duration::from_millis(if still { 1000 } else if self.eco() { 33 } else { 16 }));
        self.idle_page(ctx, t, if still { 0. } else { (now - show.since) as f32 });
        let covers = t >= 1.;
        self.v.idle = Some(show);
        covers
    }
    fn idle_page(&mut self, ctx: &mut Context, shown: f32, t: f32) {
        let Some(song) = self.audio.now_playing.clone() else { return };
        self.living(ctx);
        let s = ctx.screen;
        let halo = *self.v.card_glow.get_or_insert_with(|| glow(ctx));
        let tones = self.card_tones(&song.art, song.color);
        let beat = if self.extra.reduce { 0. } else { self.v.living.pulse() };
        let layer = ctx.layer(Id::new("idle"), Order::Modal);
        let mut p = ctx.painter(layer, s);
        p.fill(s, 0., Color::black(shown));
        drop(p);
        let mut ui = Ui::new(ctx, layer, Id::new("idle"), s);
        let ui = &mut ui;
        ui.opacity = shown;
        ui.spacing = 0.;
        wrapped::lights(ui, s, tones, halo, t * 0.8, 0.42 + 0.14 * beat);
        // Everything wanders a little, so that nothing burns into the screen.
        let off = vec2((t * 0.021).sin() * 14., (t * 0.017).cos() * 10.);
        let a = s.shrink2(vec2(s.width() * 0.055, s.height() * 0.07)).translate(off);
        let words = matches!(self.pages.get(&Route::Lyrics(song.uri.clone())).map(AsRef::as_ref), Some(Page::Lyrics(l)) if l.sync_type != "UNSYNCED" && !l.lines.is_empty());
        if song.uri.starts_with("spotify:track:") {
            self.ensure(&Route::Lyrics(song.uri.clone()))
        }
        let beside = ui.ctx.animate_bool(Id::new("idle-words"), words, Tuning::new(0.9, 1.)).clamp(0., 1.);
        // The clock.
        let minutes = (session::now_ms() / 60_000) as i64 + native::minutes_ahead() as i64;
        let clock = format!("{:02}:{:02}", minutes.div_euclid(60).rem_euclid(24), minutes.rem_euclid(60));
        let size = (s.height() * 0.075).clamp(30., 84.);
        text(ui, sub(a, 0., 0., a.width(), size * 1.2), &clock, size, Weight::Bold, Color::white(0.92));
        let foot = (s.height() * 0.13).clamp(64., 120.);
        let room = a.height() - size * 1.2 - foot - 30.;
        let z = room.min(a.width() * 0.42).min(620.);
        let wide = a.width();
        // Alone the cover stands in the middle.
        let x = lerp((wide - z) * 0.5, ((wide * 0.42 - z) * 0.5).max(0.), beside);
        let cover = sub(a, x, size * 1.2 + (room - z) * 0.5 + 10., z, z);
        if !self.living_cover(ui, cover) {
            self.now_cover(ui, cover)
        }
        let w = lerp(wide, z.max(wide * 0.36), beside);
        let b = sub(a, lerp(0., x, beside), a.height() - foot + 10., w, foot);
        let big = (foot * 0.36).min(38.);
        let name = item_title(&song.uri, &song.title);
        for (y, words, size, weight, color) in [(0., name, big, Weight::Bold, WHITE), (big * 1.4, song.artist_names.as_str(), big * 0.62, Weight::Medium, Color::white(0.7))] {
            let line = sub(b, 0., y, b.width(), size * 1.4);
            let long = ui.ctx.measure(words, size, weight).x.min(line.width());
            text(ui, sub(line, (line.width() - long) * 0.5 * (1. - beside), 0., long + 2., line.height()), words, size, weight, color)
        }
        let duration = self.audio.duration_ms.max(1) as f32;
        let part = (self.audio.position_ms as f32 / duration).clamp(0., 1.);
        let mut p = ui.painter();
        p.fill(sub(s, 0., s.height() - 3., s.width(), 3.), 0., Color::white(0.12));
        p.fill(sub(s, 0., s.height() - 3., s.width() * part, 3.), 0., tones[1].lerp(WHITE, 0.35));
        drop(p);
        if words {
            let c = sub(a, wide * 0.44, size * 0.6, wide * 0.56, a.height() - size * 0.6);
            ui.opacity = shown * beside;
            let pos = self.audio.position_ms;
            self.v.bare_lyrics = true;
            ui.in_rect("idle-lyrics", c, |ui| self.verse(ui, c, &song, pos, true, true));
            self.v.bare_lyrics = false
        }
    }
}

#[cfg(windows)]
#[test]
fn it_is_known_when_the_computer_was_touched() {
    assert!(untouched().is_some_and(|t| t < Duration::from_secs(50 * 86_400)))
}
