//! The player of the glass version: a small pill below the page with the song, which opens into the
//! whole player under the pointer and closes behind it.
use super::*;
use playback::SMALL_BAR;
use rust_glass::geometry::lerp;

/// The whole player gets no wider than this.
const WIDEST: f32 = 940.;
const REST: Vec2 = vec2(360., 60.);
/// The part of the pill with its buttons. Resting there does not open it, so that they do not leave
/// from under the pointer.
const BUTTONS: f32 = 96.;
/// Passing over the pill does not open it, and leaving the player for a moment does not close it.
const DWELL: f64 = 0.12;
const GRACE: f64 = 0.5;

/// Whether the player is open, and what it waits for.
#[derive(Clone, Copy, Default)]
pub struct Island {
    open: bool,
    /// Since when the pointer rests on the pill.
    since: Option<f64>,
    /// When it closes, unless the pointer comes back.
    until: f64,
    /// The keyboard was on one of its buttons in the last frame.
    keys: bool,
}
impl Island {
    /// `held` keeps it open whatever the pointer does. Returns how long until this has to be asked
    /// again without anything happening.
    fn step(&mut self, now: f64, over: bool, held: bool) -> Option<f64> {
        if held || self.open && over {
            (self.open, self.since, self.until) = (true, None, now + GRACE);
            return None;
        }
        if self.open {
            self.open = now < self.until;
            return self.open.then_some(self.until - now);
        }
        if !over {
            self.since = None;
            return None;
        }
        let since = *self.since.get_or_insert(now);
        if now - since < DWELL {
            return Some(since + DWELL - now);
        }
        (self.open, self.since, self.until) = (true, None, now + GRACE);
        None
    }
}
/// Where the player is.
#[derive(Clone, Copy)]
pub struct Place {
    pub full: Rect,
    rest: Rect,
    /// The seek line has a row of its own.
    pub small: bool,
}
impl Place {
    pub fn new(ctx: &Context, gap: f32) -> Self {
        let (s, ppp) = (ctx.screen, ctx.pixels_per_point);
        let most = s.width() - 2. * gap;
        let w = most.min(WIDEST);
        let small = w < SMALL_BAR;
        let at = |w: f32, h: f32| rect(s.center().x - w * 0.5, s.bottom() - gap - h, w, h).snap(ppp);
        Self { full: at(w, if small { 104. } else { 84. }), rest: at(REST.x.min(most), REST.y), small }
    }
}

impl Desk {
    /// How far the player is open: 0 is the pill. It may go a little past 1 on its way.
    pub fn island_motion(&mut self, ctx: &mut Context, place: &Place, held: bool) -> f32 {
        let i = &ctx.input;
        let pointer = i.pointer.filter(|_| self.v.menu.is_none() && !self.v.search_history_open);
        let mut island = self.v.island;
        let over = pointer.is_some_and(|p| {
            if island.open {
                self.v.floating[0].expand(8.).contains(p)
            } else {
                // What is dragged across it is not meant for it.
                let wake = Rect { max: vec2(place.rest.right() - BUTTONS, place.rest.bottom()), ..place.rest };
                (!i.down || i.pressed) && wake.contains(p)
            }
        });
        let held = held
            || self.extra.full_player
            || island.keys
            || self.dj.open
            || self.v.seek.is_some()
            || island.open && i.down
            || ctx.popup_open(Self::more_id());
        if let Some(wait) = island.step(ctx.time, over, held) {
            ctx.request_repaint_after(Duration::from_secs_f64(wait.max(0.001)))
        }
        self.v.island = island;
        ctx.animate_bool(Id::new("island"), island.open, Tuning::new(0.4, 0.84)).max(0.)
    }
    pub fn island_rect(&self, place: &Place, t: f32) -> Rect {
        place.rest.lerp(&place.full, t)
    }
    /// The player in `bar`, as far open as `t` says. `shown` fades all of it.
    pub fn island(&mut self, ctx: &mut Context, place: &Place, bar: Rect, t: f32, shown: f32, alpha: f32) {
        let k = t.clamp(0., 1.);
        // Denser than other glass: bright covers scroll right below the times.
        let dense = Material { dark_range: (0.05, 0.2), ..ctx.theme.thick };
        let radius = self.look.radius;
        let corner = lerp((radius * 1.35).min(REST.y * 0.5), radius, k);
        let mark = ctx.focus_mark();
        Panel::new("player", bar).padding(0.).corner(corner).material(dense).presence(shown).show(ctx, |ui| {
            ui.clip = ui.clip.intersect(bar);
            let opacity = ui.opacity * alpha;
            ui.opacity = opacity;
            let rest = sub(place.rest, 10., 10., 40., 40.);
            self.player_cover(ui, rest.lerp(&Self::cover_place(place.full, place.small), t));
            if k < 0.5 {
                ui.opacity = opacity * (1. - 2. * k);
                self.island_rest(ui, bar, place.small)
            } else {
                // Late, because the cover is still on its way over the place of the title.
                ui.opacity = opacity * ((k - 0.65) / 0.35).clamp(0., 1.);
                self.player_controls(ui, place.full, place.small)
            }
            ui.opacity = opacity
        });
        // The order for Tab stays as it is, this only tells whether the focus is in there.
        let inside = ctx.focus_after(mark, Id::new("island"));
        self.v.island.keys = inside && ctx.key_focus().is_some();
        if self.v.island.keys && !self.v.island.open {
            ctx.request_repaint()
        }
    }
    /// What the pill shows: the song, two buttons, and how far the song has come.
    fn island_rest(&mut self, ui: &mut Ui, a: Rect, small: bool) {
        let mid = a.height() * 0.5;
        let (name, by) = match self.audio.now_playing.clone() {
            Some(t) => {
                self.v.right_targets.push((a, menus::Menu::track(t.clone(), None)));
                let name = if t.title.is_empty() { tr("Untitled").to_owned() } else { item_title(&t.uri, &t.title).to_owned() };
                (name, i18n::label(&t.artist_names).to_owned())
            }
            None => (tr("Nothing playing").to_owned(), tr("Press play for Liked Songs").to_owned()),
        };
        let playing = self.audio.is_playing();
        let wave = if playing { 26. } else { 0. };
        let w = a.width() - 60. - BUTTONS - wave;
        text(ui, sub(a, 60., mid - 20., w, 21.), &name, 14., Weight::Semibold, text_color());
        text(ui, sub(a, 60., mid, w, 18.), &by, 12.5, Weight::Regular, muted_color());
        if playing {
            bars(ui, vec2(a.right() - BUTTONS - 9., a.center().y), 15., true)
        }
        let busy = self.audio.audio_loading || self.v.pending_play.is_some();
        if play_in(ui, "play", Rect::from_center_size(vec2(a.right() - 72., a.center().y), Vec2::splat(38.)), playing, busy, true) {
            self.toggle()
        }
        // The same key as in the open player, or the keyboard would lose it when that opens.
        let next = Rect::from_center_size(vec2(a.right() - 30., a.center().y), Vec2::splat(34.));
        let next = if small {
            icon(ui, "next", next, Icon::Forward, tr("Next"), false)
        } else {
            icon(ui, 54i32, next, Icon::Forward, tr("Next"), false)
        };
        if next {
            self.skip(1)
        }
        if self.audio.duration_ms > 0 && self.audio.now_playing.is_some() {
            let line = sub(a, 60., a.height() - 6., a.width() - 60. - 30., 2.);
            let done = (self.audio.position_ms as f32 / self.audio.duration_ms as f32).clamp(0., 1.);
            ui.painter().fill(line, Corner::Capsule, Color::white(0.13));
            ui.painter().fill(sub(line, 0., 0., line.width() * done, 2.), Corner::Capsule, accent_color())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_player_opens_after_a_moment_and_closes_after_a_longer_one() {
        let mut i = Island::default();
        assert!(i.step(1., true, false).is_some() && !i.open, "passing over it does nothing");
        assert!(i.step(1.05, false, false).is_none() && i.since.is_none());
        i.step(2., true, false);
        assert!(i.step(2.2, true, false).is_none() && i.open);
        assert!(i.step(2.3, false, false).is_some() && i.open, "a short way out does not close it");
        i.step(2.4, true, false);
        assert!(i.step(2.8, false, false).is_some() && i.open);
        i.step(3.4, false, false);
        assert!(!i.open);
        i.step(4., false, true);
        i.step(99., false, true);
        assert!(i.open, "a menu of its own holds it");
        i.step(99.1, false, false);
        assert!(i.open);
        i.step(99.8, false, false);
        assert!(!i.open);
    }
}
