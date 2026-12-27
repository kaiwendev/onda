//! How the music here sounds: slowed, nightcore, reverb, 8D and what lies between them.
use super::*;

const RANGE: std::ops::RangeInclusive<f32> = 0.5..=1.5;
const STEP: f32 = 0.01;
const ROW: f32 = 36.;

/// What is changed besides the speed. See [`onda_player::Tone`].
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Sound {
    pub reverb: f32,
    pub room: f32,
    pub bass: f32,
    pub warmth: f32,
    pub circle: f32,
    pub voice: f32,
}
impl Default for Sound {
    fn default() -> Self {
        // A room of some size, so that the reverb alone sounds like one.
        Self { reverb: 0., room: 0.6, bass: 0., warmth: 0., circle: 0., voice: 0. }
    }
}
impl Sound {
    pub fn tone(self) -> onda_player::Tone {
        let Self { reverb, room, bass, warmth, circle, voice } = self;
        onda_player::Tone { reverb, room, bass, warmth, circle, voice }
    }
    /// The size of a room that nobody hears is no change.
    fn plain(self) -> bool {
        [self.reverb, self.bass, self.warmth, self.circle, self.voice].iter().all(|v| v.abs() < 0.005)
    }
    fn parts(self) -> [f32; 6] {
        [self.reverb, self.room, self.bass, self.warmth, self.circle, self.voice]
    }
}

/// The speed and the sound of a list.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct OwnSound {
    speed: Option<f32>,
    sound: Sound,
}
/// What to change to when the list `now` begins after another one, and what is usual from then on.
fn change_over(lists: &std::collections::BTreeMap<String, OwnSound>, now: &str, heard: OwnSound, usual: Option<OwnSound>) -> (Option<OwnSound>, Option<OwnSound>) {
    match lists.get(now) {
        Some(own) => (Some(*own), usual.or(Some(heard))),
        None => (usual, None),
    }
}

/// A voice that is all gone takes too much with it.
pub const KARAOKE: Sound = Sound { reverb: 0., room: 0.6, bass: 0., warmth: 0., circle: 0., voice: 0.92 };

/// A name, the speed and the sound that go with it.
const LOOKS: [(&str, f32, Sound); 6] = [
    ("Slowed + reverb", 0.85, Sound { reverb: 0.36, room: 0.67, bass: 3., warmth: 0.4, circle: 0., voice: 0. }),
    ("Deep & dreamy", 0.78, Sound { reverb: 0.52, room: 0.85, bass: 4., warmth: 0.6, circle: 0., voice: 0. }),
    ("Nightcore", 1.25, Sound { reverb: 0.14, room: 0.43, bass: 3.5, warmth: 0., circle: 0., voice: 0. }),
    ("8D", 1., Sound { reverb: 0.16, room: 0.43, bass: 0., warmth: 0., circle: 0.62, voice: 0. }),
    ("Karaoke", 1., KARAOKE),
    ("Late night", 1., Sound { reverb: 0.12, room: 0.5, bass: 2., warmth: 0.6, circle: 0., voice: 0. }),
];

fn same(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.005
}
/// The look that sounds like this.
fn look(speed: f32, sound: Sound) -> Option<usize> {
    LOOKS.iter().position(|l| same(l.1, speed) && l.2.parts().iter().zip(sound.parts()).all(|(a, b)| same(*a, b)))
}

impl Desk {
    /// Whether the music here sounds different from how it was recorded.
    pub fn changes_sound(&self) -> bool {
        (self.extra.speed.is_some() || !self.extra.sound.plain()) && self.remote_target().is_none()
    }
    pub fn set_speed(&mut self, speed: f32) {
        let speed = (speed / STEP).round() * STEP;
        self.extra.speed = (!same(speed, 1.)).then_some(speed);
        self.player.equalizer().set_speed(self.extra.speed.unwrap_or(1.))
    }
    pub fn set_sound(&mut self, sound: Sound) {
        self.extra.sound = sound;
        self.player.equalizer().set_tone(sound.tone())
    }
    /// Gives a list the sound it had last, and the others the usual one.
    pub fn follow_list_sound(&mut self) {
        if self.remote_target().is_some() {
            return;
        }
        let heard = OwnSound { speed: self.extra.speed, sound: self.extra.sound };
        let list = &self.audio.context_uri;
        if self.v.sound_list == *list {
            // What is changed while it plays belongs to it.
            if let Some(own) = self.extra.list_sounds.get_mut(list) {
                *own = heard
            }
            return;
        }
        self.v.sound_list = list.clone();
        let (new, usual) = change_over(&self.extra.list_sounds, list, heard, self.extra.usual_sound);
        self.extra.usual_sound = usual;
        if let Some(new) = new {
            self.set_speed(new.speed.unwrap_or(1.));
            self.set_sound(new.sound);
            self.save()
        }
    }
    pub fn sings_along(&self) -> bool {
        self.extra.sound.voice > 0.005 && self.remote_target().is_none()
    }
    /// The singer steps back and the words get big, or all is as before.
    pub fn karaoke(&mut self, ctx: &mut Context) {
        if self.remote_target().is_some() {
            ctx.toast(Some(Icon::Info), tr("Play on Onda to change the sound"));
            return;
        }
        let on = !self.sings_along();
        self.set_sound(Sound { voice: if on { KARAOKE.voice } else { 0. }, ..self.extra.sound });
        self.save();
        if on && self.audio.now_playing.is_some() && !css::spotify() {
            self.v.expanded = true;
            self.show_mode(1)
        } else if on && self.v.pane != Pane::Lyrics && !self.v.expanded {
            self.flip(Pane::Lyrics)
        }
        ctx.request_repaint()
    }
    pub fn sounds_id() -> Id {
        Id::new("sound-looks")
    }
    /// The button that opens [`Self::sound_looks`]. It is lit with another sound, or a listener who
    /// forgot it would look for a fault. Another device plays as it likes.
    pub fn sound_button(&mut self, ui: &mut Ui, a: Rect) {
        self.v.sounds = a;
        let away = self.remote_target().is_some();
        let on = ui.ctx.popup_open(Self::sounds_id()) || self.changes_sound();
        if icon(ui, "sounds", a, Icon::Sliders, if away { tr("Play on Onda to change the sound") } else { tr("Sound looks") }, on) && !away {
            ui.ctx.toggle_popup(Self::sounds_id())
        }
    }
    /// The same as a line in the menu with the rare controls, where the player has no room for it.
    pub fn sound_line(&mut self, ui: &mut Ui) -> bool {
        self.remote_target().is_none() && ui.add(MenuItem::new(tr("Sound looks")).icon(Icon::Sliders).checked(self.changes_sound())).clicked()
    }
    pub fn sound_looks(&mut self, ctx: &mut Context) {
        let id = Self::sounds_id();
        if self.remote_target().is_some() && ctx.popup_open(id) {
            ctx.set_popup(id, false)
        }
        let (tall, room) = (id.with("tall"), ctx.screen.height() - 32.);
        let height = ctx.try_get::<f32>(tall).unwrap_or(room).min(room);
        let width = (ctx.screen.width() - 32.).min(400.);
        rust_glass::widgets::popup::popup(ctx, id, self.v.sounds, width, |ui| {
            ScrollArea::new().id("sounds").height(height).fade(0., 20.).show(ui, |ui| {
                ui.spacing = 0.;
                self.sound_rows(ui);
                let used = ui.used().height();
                if ui.ctx.try_get::<f32>(tall) != Some(used) {
                    ui.ctx.set(tall, used);
                    ui.ctx.request_repaint()
                }
            })
        })
    }
    fn sound_rows(&mut self, ui: &mut Ui) {
        let (speed, sound) = (self.extra.speed.unwrap_or(1.), self.extra.sound);
        let a = row(ui, 40.);
        mark_heading(ui, a, tr("Sound looks"));
        let reset = tr("Reset");
        let w = button_width(ui, reset, 13., 26., 0.);
        text(ui, sub(a, 10., 0., a.width() - w - 30., 40.), tr("Sound looks"), 17., Weight::Bold, WHITE);
        if self.changes_sound() && chip(ui, "sound-reset", sub(a, a.width() - w - 8., 6., w, 28.), reset, 13., false) {
            self.set_speed(1.);
            self.set_sound(Sound::default());
            self.save()
        }
        let on = look(speed, sound);
        let widths = LOOKS.map(|l| button_width(ui, tr(l.0), 13., 26., 0.));
        let at = flow(&widths, 6., ui.available_width() - 16.);
        let a = row(ui, 38. * (at.last().map_or(0, |p| p.1) + 1) as f32 + 8.);
        for (n, (label, speed, sound)) in LOOKS.into_iter().enumerate() {
            let b = sub(a, 8. + at[n].0, 4. + 38. * at[n].1 as f32, widths[n], 30.);
            if chip(ui, label, b, tr(label), 13., on == Some(n)) {
                // Pressed again it goes back to how it was recorded.
                let (speed, sound) = if on == Some(n) { (1., Sound::default()) } else { (speed, sound) };
                self.set_speed(speed);
                self.set_sound(sound);
                self.save()
            }
        }
        let percent = |v: f32| format!("{:.0}%", v * 100.);
        if let Some(v) = self.sound_slider(ui, "Speed", speed, RANGE, STEP, format!("{speed:.2}×"), !same(speed, 1.)) {
            self.set_speed(v)
        }
        let mut new = sound;
        let lap = if sound.circle < 0.005 { tr("Off").to_owned() } else { tf("{n} s", &[("n", &format!("{:.0}", onda_player::Tone::lap(sound.circle)))]) };
        let bass = format!("+{:.1} dB", sound.bass);
        let rows = [
            ("Reverb", &mut new.reverb, 0. ..=1., 0.01, percent(sound.reverb), sound.reverb > 0.),
            ("Room size", &mut new.room, 0. ..=1., 0.01, percent(sound.room), sound.reverb > 0.),
            ("Bass boost", &mut new.bass, onda_player::Tone::BASS, 0.5, if sound.bass > 0. { bass } else { "0 dB".into() }, sound.bass > 0.),
            ("Warmth", &mut new.warmth, 0. ..=1., 0.01, percent(sound.warmth), sound.warmth > 0.),
            ("8D circle", &mut new.circle, 0. ..=1., 0.02, lap, sound.circle > 0.),
            ("Quieter singer", &mut new.voice, 0. ..=1., 0.01, percent(sound.voice), sound.voice > 0.),
        ];
        for (label, value, range, step, shown, lit) in rows {
            if let Some(v) = self.sound_slider(ui, label, *value, range, step, shown, lit) {
                *value = v
            }
        }
        if new != sound {
            self.set_sound(new)
        }
        if std::mem::take(&mut self.v.sound_unsaved) {
            self.save()
        }
        let list = self.audio.context_uri.clone();
        if list.starts_with("spotify:playlist:") || list.starts_with("spotify:album:") || list == LIKED {
            let on = self.extra.list_sounds.contains_key(&list);
            let a = row(ui, 42.);
            let label = if self.audio.context_label.is_empty() { tr("Always for this list").to_owned() } else { tf("Always for {name}", &[("name", &self.audio.context_label)]) };
            let w = button_width(ui, &label, 13., 26., 0.).min(a.width() - 16.);
            if chip(ui, "sound-list", sub(a, 8., 6., w, 30.), &label, 13., on) {
                if on {
                    // It stays as it is, for everything.
                    self.extra.list_sounds.remove(&list);
                    self.extra.usual_sound = None
                } else {
                    self.extra.list_sounds.insert(list, OwnSound { speed: self.extra.speed, sound: self.extra.sound });
                    self.extra.usual_sound = Some(OwnSound::default())
                }
                self.save()
            }
        }
        let a = row(ui, 30.);
        text(ui, sub(a, 10., 0., a.width() - 20., 26.), tr("8D needs headphones."), 12.5, Weight::Regular, muted_color())
    }
    /// A line with a slider. Returns where it was moved to.
    #[allow(clippy::too_many_arguments)]
    pub fn sound_slider(&mut self, ui: &mut Ui, label: &'static str, was: f32, range: std::ops::RangeInclusive<f32>, step: f32, shown: String, lit: bool) -> Option<f32> {
        let a = row(ui, ROW);
        let names = (a.width() * 0.29).min(112.);
        text(ui, sub(a, 10., 0., names - 10., ROW), tr(label), 13.5, Weight::Medium, if lit { WHITE } else { muted_color() });
        right(ui, sub(a, a.width() - 68., 0., 58., ROW), &shown, 13., Weight::Medium, if lit { accent_color() } else { muted_color() });
        let b = sub(a, names + 4., 4., a.width() - names - 78., 28.);
        let mut value = was;
        let r = ui.in_rect(label, b, |ui| ui.add(Slider::new(&mut value, range).width(b.width()).scale(0.59).step(step).tint(WHITE).track_color(Color::white(0.18))));
        ui.ctx.access_label(r.id, tr(label));
        // Not for every step on the way.
        let id = ui.make_id((label, "held"));
        let held = ui.ctx.try_get::<bool>(id).unwrap_or(false);
        if held && !r.held || r.changed() && !r.held {
            self.v.sound_unsaved = true
        }
        ui.ctx.set(id, r.held);
        r.changed().then_some(value)
    }
}

#[test]
fn every_look_is_found_again() {
    for (n, l) in LOOKS.iter().enumerate() {
        assert_eq!(look(l.1, l.2), Some(n));
        assert!(!l.2.plain());
    }
    assert_eq!(look(1., Sound::default()), None);
    // Settings from before there were looks.
    assert_eq!(serde_json::from_str::<Sound>("{}").unwrap(), Sound::default());
}

#[test]
fn a_list_brings_its_sound_and_takes_it_away() {
    let night = OwnSound { speed: Some(0.85), sound: LOOKS[0].2 };
    let fast = OwnSound { speed: Some(1.25), sound: LOOKS[2].2 };
    let mine = OwnSound { speed: None, sound: LOOKS[4].2 };
    let lists = [("night".to_owned(), night), ("fast".to_owned(), fast)].into();
    assert_eq!(change_over(&lists, "night", mine, None), (Some(night), Some(mine)));
    assert_eq!(change_over(&lists, "fast", night, Some(mine)), (Some(fast), Some(mine)), "from one to the next");
    assert_eq!(change_over(&lists, "other", fast, Some(mine)), (Some(mine), None));
    assert_eq!(change_over(&lists, "other", mine, None), (None, None), "nothing changes between others");
}
