//! The cover of the big player as a thing: a card that tilts after the pointer and hops with the
//! beat, or a record that turns and can be moved by hand. A new song melts out of the old one.
use super::*;
use rust_glass::paint::Pose;
use std::f32::consts::TAU;

/// How long the old cover takes to melt away, in seconds.
const MELT: f64 = 1.1;
/// Turns of a record in a second.
const TURNS: f32 = 33.333 / 60.;
/// How far one turn by hand goes in the song, in milliseconds. True to a record it would be 1800.
const REACH: f32 = 12_000.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CoverStyle {
    #[default]
    Living,
    Still,
    Vinyl,
}
impl CoverStyle {
    pub const ALL: [(Self, &'static str); 3] = [(Self::Living, "Living"), (Self::Still, "Still"), (Self::Vinyl, "Vinyl")];
}
#[derive(Default)]
pub struct Sleeve {
    tilt: Vec2,
    hop: f32,
    /// Where the cover was drawn last, how round it is, and when. The halo goes around it.
    pub place: Option<(Rect, f32, f64)>,
    /// Of the record: how far it is turned, and how much of its speed it has.
    angle: f32,
    speed: f32,
    at: f64,
    /// Held: the angle of the hand, how far it went, and where in the song that is.
    hand: Option<(f32, f32, f32)>,
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// The shortest way from one angle to another.
fn way(from: f32, to: f32) -> f32 {
    (to - from + TAU * 0.5).rem_euclid(TAU) - TAU * 0.5
}
#[cfg(feature = "lab")]
impl Sleeve {
    pub fn pose(&mut self, tilt: Vec2) {
        self.tilt = tilt
    }
}
/// How far the record goes on in `dt` seconds, and its speed after that. It takes a moment to start
/// and longer to stop.
fn spin(speed: f32, runs: bool, dt: f32) -> (f32, f32) {
    let to = runs as u8 as f32;
    let next = to + (speed - to) * (-dt / if runs { 0.35 } else { 0.7 }).exp();
    let next = if (next - to).abs() < 0.002 { to } else { next };
    ((speed + next) * 0.5 * TURNS * TAU * dt, next)
}

impl Desk {
    /// The cover, or `false` when something else belongs there.
    pub fn living_cover(&mut self, ui: &mut Ui, a: Rect) -> bool {
        let Some(song) = self.audio.now_playing.clone().filter(|t| t.narration.is_none()) else { return false };
        if self.extra.reduce || ui.ctx.theme.reduce_motion || a.width() < 40. {
            return false;
        }
        let vinyl = self.extra.cover_style == CoverStyle::Vinyl;
        let film = self.extra.canvas && !self.movie.frames.is_empty() && song.uri == self.movie.uri;
        if film && !vinyl {
            return false;
        }
        let side = a.width().max(a.height());
        let Some((id, born, aspect, _)) = self.art.picture(ui.ctx, &self.jobs, &song.art, side, self.extra.artwork) else {
            return false;
        };
        let fresh = (((ui.ctx.time - born) * 5.5).clamp(0., 1.)) as f32;
        let melt = ((ui.ctx.time - self.v.bar_since) / MELT).clamp(0., 1.) as f32;
        let old = self.v.bar_old.clone().filter(|o| melt < 1. && o.narration.is_none() && o.uri != song.uri);
        let old = old.and_then(|o| self.art.picture(ui.ctx, &self.jobs, &o.art, side, self.extra.artwork));
        if old.is_some() || fresh < 1. {
            ui.ctx.request_repaint()
        }
        let now = ui.ctx.time;
        let dt = (now - self.v.sleeve.at).clamp(0., 0.1) as f32;
        self.v.sleeve.at = now;
        let runs = self.audio.is_playing();
        // Room for the halo, which would lie behind the title otherwise.
        let halo = ui.ctx.animate_bool(Id::new("halo-room"), self.extra.visualizer == visualizer::Style::Halo, Tuning::new(0.5, 0.9)).clamp(0., 1.);
        let size = lerp(1., 0.8, halo);
        let a = a.scale_from_center(size, size);
        let round = if vinyl { a.width().min(a.height()) * 0.5 } else { cover_radius(a.width()) };
        self.v.sleeve.place = Some((a, round, now));
        if vinyl {
            self.record(ui, a, id, aspect, fresh, old, melt, runs, dt);
            return true;
        }
        let lives = self.extra.cover_style == CoverStyle::Living;
        let (mut to, mut hop) = (Vec2::ZERO, 0.);
        if lives {
            let t = now as f32;
            if let Some(p) = ui.ctx.input.pointer.filter(|p| a.expand(a.width() * 0.35).contains(*p)) {
                let d = p - a.center();
                to = vec2((d.x / a.width()).clamp(-0.8, 0.8), (d.y / a.height()).clamp(-0.8, 0.8)) * 0.5
            } else if runs {
                to = vec2((t * 0.7).sin() * 0.1, (t * 0.53).cos() * 0.07)
            }
            hop = if runs { self.v.living.pulse() } else { 0. };
            if runs && ui.ctx.input.focused {
                ui.ctx.request_repaint_after(Duration::from_millis(if self.eco() { 33 } else { 16 }))
            }
        }
        let s = &mut self.v.sleeve;
        let step = 1. - (-dt * 9.).exp();
        s.tilt = s.tilt + (to - s.tilt) * step;
        s.hop += (hop - s.hop) * (1. - (-dt * if hop > s.hop { 40. } else { 9. }).exp());
        let far = (to - s.tilt).length();
        if far < 0.001 {
            s.tilt = to
        } else {
            ui.ctx.request_repaint()
        }
        let (tilt, size) = (s.tilt, 1. + s.hop * 0.03);
        let b = a.scale_from_center(size, size);
        let corner = cover_radius(a.width());
        let mut p = ui.painter();
        // The light stands above, so the shadow goes where the card leans.
        p.shadow(b.translate(vec2(-tilt.x * 26., 8. - tilt.y * 26.)).shrink(3.), corner, 22. + 10. * tilt.length(), Color::black(0.42));
        let whole = rect(0., 0., 1., 1.);
        let pose = Pose { tilt, shine: if lives { 0.05 + tilt.length() * 0.55 } else { 0. }, ..Default::default() };
        p.image_posed(b, corner, id, whole, WHITE.fade(if old.is_some() { 1. } else { fresh }), pose);
        if let Some((old, ..)) = old {
            p.image_posed(b, corner, old, whole, WHITE, Pose { melt, ..pose })
        }
        true
    }
    #[allow(clippy::too_many_arguments)]
    fn record(&mut self, ui: &mut Ui, a: Rect, id: ImageId, aspect: f32, fresh: f32, old: Option<ui_kit::Picture>, melt: f32, runs: bool, dt: f32) {
        let held = self.v.sleeve.hand.is_some();
        let (by, speed) = spin(self.v.sleeve.speed, runs && !held, dt);
        self.v.sleeve.speed = speed;
        if !held {
            self.v.sleeve.angle = (self.v.sleeve.angle + by).rem_euclid(TAU)
        }
        if speed > 0. {
            ui.ctx.request_repaint_after(Duration::from_millis(if self.eco() { 33 } else { 8 }))
        }
        let (angle, c, z) = (self.v.sleeve.angle, a.center(), a.width().min(a.height()));
        let r = z * 0.5;
        let disc = |r: f32| Rect::from_center_size(c, Vec2::splat(r * 2.));
        let light = self.visualizer_colors()[0];
        let mut p = ui.painter();
        p.shadow(disc(r).translate(vec2(0., 8.)), r, 22., Color::black(0.5));
        p.fill(disc(r), r, Color::hex(0x0c0c10));
        const GROOVES: usize = 22;
        for n in 0..GROOVES {
            let q = lerp(0.56, 0.97, n as f32 / (GROOVES - 1) as f32) * r;
            let gap = n % 7 == 6;
            p.stroke(disc(q), q, 1., Color::white(if gap { 0.015 } else { 0.055 }));
            // Light on a record stands still while it turns. It comes from two sides.
            for (side, much) in [(-2.2f32, 0.34), (-2.2 + TAU * 0.5, 0.22)] {
                let half = 0.42 + 0.05 * (n as f32 * 1.7).sin();
                let (none, full) = (light.fade(0.), light.lerp(WHITE, 0.6).fade(much));
                p.arc(c, q, 1.6, side - half, half, none, full);
                // A little apart, or the round ends would lie on each other and shine twice.
                p.arc(c, q, 1.6, side + 1.6 / q, half, full, none)
            }
        }
        let label = disc(r * 0.52);
        let turned = Pose { turn: angle, ..Default::default() };
        p.image_posed(label, r * 0.52, id, fill_uv(aspect, label), WHITE.fade(if old.is_some() { 1. } else { fresh }), turned);
        if let Some((old, _, aspect, _)) = old {
            p.image_posed(label, r * 0.52, old, fill_uv(aspect, label), WHITE, Pose { melt, ..turned })
        }
        p.stroke(label, r * 0.52, 1.5, Color::black(0.5));
        p.fill(disc(r * 0.035), r, Color::hex(0x0c0c10));
        p.stroke(disc(r * 0.035), r * 0.035, 1., Color::white(0.4));
        // The arm goes inwards with the song, and lies beside the record when nothing plays.
        let duration = self.audio.duration_ms.max(1) as f32;
        let part = self.v.seek.unwrap_or(self.audio.position_ms as f32 / duration).clamp(0., 1.);
        let foot = c + vec2(r * 0.98, -r * 0.86);
        let on = ui.ctx.animate_bool(Id::new("record-arm"), runs || held, Tuning::new(0.5, 0.9)).clamp(0., 1.);
        let (rest, plays) = (c + vec2(r * 1.02, r * 0.5), c + vec2(0.62f32.cos(), 0.62f32.sin()) * (r * lerp(0.93, 0.6, part)));
        let tip = rest + (plays - rest) * on;
        let mut p = ui.painter();
        let along = (tip - foot).normalized();
        let elbow = tip - along * (r * 0.16) + vec2(-along.y, along.x) * (r * 0.05);
        for (off, width, color) in [(vec2(3., 6.), 5., Color::black(0.3)), (Vec2::ZERO, 4., Color::hex(0xc9ccd6)), (vec2(-0.8, -0.8), 1.2, Color::white(0.9))] {
            p.line(foot + off, elbow + off, width, color);
            p.line(elbow + off, tip + off, width, color)
        }
        p.line(tip - along * (r * 0.05), tip, 9., Color::hex(0x2a2c35));
        for (size, color) in [(r * 0.2, Color::hex(0x23252d)), (r * 0.12, Color::hex(0xb9bcc8)), (r * 0.05, Color::hex(0x23252d))] {
            p.fill(Rect::from_center_size(foot, Vec2::splat(size)), size * 0.5, color)
        }
    }
    /// A record that is held follows the hand, and the song with it. Whether it was moved.
    pub fn turn_record(&mut self, ui: &mut Ui, a: Rect, r: &Response) -> bool {
        if self.extra.cover_style != CoverStyle::Vinyl || self.audio.duration_ms == 0 || self.extra.reduce {
            self.v.sleeve.hand = None;
            return false;
        }
        let duration = self.audio.duration_ms as f32;
        if let Some(p) = ui.ctx.input.pointer.filter(|_| r.held) {
            let d = p - a.center();
            let angle = d.y.atan2(d.x);
            let (last, went, ms) = self.v.sleeve.hand.unwrap_or((angle, 0., self.audio.position_ms as f32));
            // In the middle a small step is a large angle.
            let by = if d.length() < a.width() * 0.06 { 0. } else { way(last, angle) };
            let ms = (ms + by / TAU * REACH).clamp(0., duration - 500.);
            let went = went + by.abs();
            self.v.sleeve.angle = (self.v.sleeve.angle + by).rem_euclid(TAU);
            self.v.sleeve.hand = Some((angle, went, ms));
            if went > 0.06 {
                self.v.seek = Some(ms / duration)
            }
            ui.ctx.request_repaint();
            return went > 0.06;
        }
        let Some((_, went, ms)) = self.v.sleeve.hand.take() else { return false };
        if went > 0.06 {
            self.v.seek = None;
            self.seek_active(ms as u64);
            return true;
        }
        false
    }
    /// The colors of the song that plays, on their way from those of the one before.
    pub fn melt_colors(&mut self, ctx: &mut Context) {
        let to = self.song_colors();
        let now = self.v.song_colors.get_or_insert(to);
        if self.extra.reduce {
            *now = to;
            return;
        }
        let step = 1. - (-ctx.dt.min(0.1) * 3.2).exp();
        let mut far = 0f32;
        for (c, to) in now.iter_mut().zip(to) {
            far = far.max((c.r - to.r).abs()).max((c.g - to.g).abs()).max((c.b - to.b).abs());
            *c = c.lerp(to, step)
        }
        if far < 0.01 {
            *now = to
        } else {
            ctx.request_repaint()
        }
    }
}

#[test]
fn a_record_starts_and_stops_and_follows_the_hand() {
    let (mut speed, mut went) = (0., 0.);
    for _ in 0..240 {
        let (by, next) = spin(speed, true, 1. / 60.);
        (speed, went) = (next, went + by)
    }
    assert_eq!(speed, 1.);
    assert!((1.5..2.3).contains(&(went / TAU)), "a bit more than half a turn each second: {went}");
    for _ in 0..600 {
        speed = spin(speed, false, 1. / 60.).1
    }
    assert_eq!(spin(speed, false, 1.), (0., 0.));
    assert!((way(3.1, -3.1) - (TAU - 6.2)).abs() < 1e-5 && (way(0.5, 0.2) + 0.3).abs() < 1e-5)
}
