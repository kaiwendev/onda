//! Lyrics in a small box that stays on top of other programs. Windows only.
//!
//! The box has a window and a thread of its own, as the window of the app gets no frames while a game
//! covers it. The app tells it what plays ([`Tune`]), and it tells the app what was pressed ([`Press`]).
use super::*;
use rust_glass::headless::Graphics;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use wording::{LyricLook, Style};

mod cut;
mod ear;
mod face;
#[cfg(windows)]
mod window;

/// Where the box lies on the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Spot {
    TopLeft,
    #[default]
    Top,
    TopRight,
    BottomLeft,
    Bottom,
    BottomRight,
}
impl Spot {
    pub const ALL: [(Self, &'static str); 6] = [
        (Self::TopLeft, "Top left"),
        (Self::Top, "Top middle"),
        (Self::TopRight, "Top right"),
        (Self::BottomLeft, "Bottom left"),
        (Self::Bottom, "Bottom middle"),
        (Self::BottomRight, "Bottom right"),
    ];
    /// From 0 on the left to 2 on the right.
    fn column(self) -> usize {
        self as usize % 3
    }
    fn low(self) -> bool {
        self as usize >= 3
    }
}

/// What the box is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Look {
    /// Black, and part of the edge of the screen.
    Island,
    /// The cover of the song, soft and slowly turning.
    #[default]
    Cover,
    /// No box at all.
    Words,
    /// Glass that shows the screen behind it.
    Glass,
    /// An island that only tells what begins to play. Nobody can choose it.
    #[serde(skip)]
    Pop,
}
pub const LOOKS: [(Look, &str); 4] = [(Look::Island, "Island"), (Look::Cover, "Living cover"), (Look::Words, "Only words"), (Look::Glass, "Clear glass")];

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub on: bool,
    pub look: Look,
    pub spot: Spot,
    /// A point of the screen it is on. The first screen has the origin.
    pub screen: (i32, i32),
    pub size: f32,
    pub dark: f32,
    /// One of [`STYLES`].
    pub style: Style,
    /// Clicks go through it.
    pub locked: bool,
    /// Each new song is shown for a moment while the box is not there.
    pub pop: bool,
    /// The box is not there while a game fills a screen.
    pub no_games: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self { on: false, look: Look::Cover, spot: Spot::Top, screen: (0, 0), size: 1., dark: 0.4, style: Style::Classic, locked: false, pop: false, no_games: false }
    }
}
/// The styles that have room in the box.
pub const STYLES: [(Style, &str); 3] = [(Style::Classic, "Classic"), (Style::Vine, "Vine"), (Style::Stardust, "Stardust")];

/// What was pressed in the box.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Press {
    Toggle,
    Previous,
    Next,
    Close,
    Put(Spot, (i32, i32)),
}

/// What plays, and how the box is to look.
#[derive(Clone)]
struct Tune {
    uri: String,
    title: String,
    artist: String,
    playing: bool,
    loading: bool,
    /// Where the song was `at` that time, in milliseconds.
    pos: f64,
    at: Instant,
    speed: f32,
    duration: u64,
    can: [bool; 3],
    offset: i64,
    mode: LyricMode,
    look: LyricLook,
    accent: Color,
    other: Color,
    still: bool,
    eco: bool,
    set: Settings,
    /// What is heard on this computer.
    sound: Option<Arc<onda_player::EqShared>>,
}
impl Tune {
    fn now(&self, at: Instant) -> f64 {
        let gone = if self.playing { at.saturating_duration_since(self.at).as_secs_f64() * 1000. * self.speed as f64 } else { 0. };
        (self.pos + gone).min(self.duration.max(1) as f64)
    }
    /// Whether nothing changed but the time.
    fn same(&self, o: &Self) -> bool {
        (&self.uri, &self.title, self.playing, self.loading, self.duration, self.can, self.offset) == (&o.uri, &o.title, o.playing, o.loading, o.duration, o.can, o.offset)
            && (self.mode, self.look, self.accent, self.still, self.set) == (o.mode, o.look, o.accent, o.still, o.set)
            && (self.playing || (self.pos - o.pos).abs() < 1.)
    }
}
type Pixels = (u32, u32, Vec<u8>);
/// What was loaded for a song. Each part is `None` until it is known.
#[derive(Clone, Default)]
struct Extra {
    uri: String,
    lyrics: Option<Option<Arc<Page>>>,
    cover: Option<Option<Arc<Pixels>>>,
}
#[derive(Default)]
struct Shared {
    tune: Mutex<Option<Arc<Tune>>>,
    extra: Mutex<Extra>,
    stop: AtomicBool,
    /// The pointer is on the box.
    hover: AtomicBool,
    /// The thread is gone.
    over: AtomicBool,
}
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Which song was shown for a moment, and since when.
#[derive(Default)]
pub struct Pop {
    uri: String,
    /// When the song began.
    began: Option<Instant>,
    /// When it came on the screen.
    shown: Option<Instant>,
}
impl Pop {
    const STAYS: Duration = Duration::from_millis(4200);
    /// Whether to show `uri` now. `ready` when its cover is there, `held` while the pointer is on it.
    fn step(&mut self, uri: &str, playing: bool, ready: bool, held: bool, now: Instant) -> bool {
        if self.uri != uri {
            // What was loaded at the start of the app is no news until it plays.
            self.uri = uri.into();
            (self.began, self.shown) = (Some(now), None)
        }
        let Some(began) = self.began else { return false };
        if self.shown.is_none() && playing && (ready || now.duration_since(began) > Duration::from_millis(1500)) {
            self.shown = Some(now)
        }
        let Some(shown) = &mut self.shown else { return false };
        if held {
            *shown = (*shown).max(now.checked_sub(Self::STAYS / 2).unwrap_or(now))
        }
        if now.duration_since(*shown) < Self::STAYS {
            return true;
        }
        self.end();
        false
    }
    fn end(&mut self) {
        (self.began, self.shown) = (None, None)
    }
}

/// The box while it is turned on.
pub struct Running {
    shared: Arc<Shared>,
    pressed: mpsc::Receiver<Press>,
}
impl Drop for Running {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release)
    }
}
impl Running {
    #[cfg(windows)]
    fn start(graphics: Graphics, waker: rust_glass::Waker) -> Self {
        let shared = Arc::new(Shared::default());
        let (tx, pressed) = mpsc::channel();
        let theirs = shared.clone();
        std::thread::spawn(move || {
            /// Also when the thread breaks down.
            struct Over(Arc<Shared>);
            impl Drop for Over {
                fn drop(&mut self) {
                    self.0.over.store(true, Ordering::Release)
                }
            }
            let over = Over(theirs);
            window::run(&over.0, graphics, tx, waker);
        });
        Self { shared, pressed }
    }
}

/// Loads the lyrics and the cover of a song, which the window of the app only does while it is seen.
async fn load(jobs: Jobs, shared: Arc<Shared>, song: Track, known: Option<Arc<Page>>) {
    // Whoever skips through a list needs neither.
    tokio::time::sleep(Duration::from_millis(250)).await;
    let current = |shared: &Shared| lock(&shared.extra).uri == song.uri && !shared.stop.load(Ordering::Acquire);
    if !current(&shared) {
        return;
    }
    let uri = song.uri.clone();
    let words = async {
        let page = if known.is_some() {
            known
        } else if uri.starts_with("spotify:track:") {
            jobs.fetch(&Route::Lyrics(uri.clone())).await.ok().map(Arc::new)
        } else {
            let uri = uri.clone();
            tokio::task::spawn_blocking(move || {
                let path = local_files::path_for_uri(&uri).filter(|_| local_files::is_local_uri(&uri))?;
                local_files::lyrics(&path).map(|l| Arc::new(Page::Lyrics(l)))
            })
            .await
            .ok()
            .flatten()
        };
        let mut extra = lock(&shared.extra);
        if extra.uri == uri {
            extra.lyrics = Some(page)
        }
    };
    let cover = async {
        let bytes = match song.art.pick(200) {
            Some(url) => jobs.cover_bytes(&url).await,
            None => None,
        };
        let uri = uri.clone();
        let picture = tokio::task::spawn_blocking(move || {
            let bytes = bytes.or_else(|| local_files::embedded_cover(&local_files::path_for_uri(&uri).filter(|_| local_files::is_local_uri(&uri))?))?;
            let image = image::load_from_memory(&bytes).ok()?.resize_to_fill(192, 192, image::imageops::FilterType::Triangle).into_rgba8();
            Some(Arc::new((192, 192, image.into_raw())))
        })
        .await
        .ok()
        .flatten();
        let mut extra = lock(&shared.extra);
        if extra.uri == song.uri {
            extra.cover = Some(picture)
        }
    };
    tokio::join!(words, cover);
}

impl Desk {
    /// Keeps the box up to date and does what was pressed in it. Runs with and without the window.
    pub fn lyric_box(&mut self, graphics: Option<&Graphics>, waker: Option<&rust_glass::Waker>) {
        let set = self.extra.lyric_box;
        if !set.on && !set.pop || cfg!(not(windows)) {
            self.v.lyric_box = None;
            return;
        }
        if self.v.lyric_box.as_ref().is_some_and(|r| r.shared.over.load(Ordering::Acquire)) {
            self.v.lyric_box = None
        }
        #[cfg(windows)]
        if self.v.lyric_box.is_none() {
            let (Some(graphics), Some(waker)) = (graphics.filter(|g| !g.lost()), waker) else { return };
            self.v.lyric_box = Some(Running::start(graphics.clone(), waker.clone()))
        }
        #[cfg(not(windows))]
        let _ = (graphics, waker);
        let pressed: Vec<Press> = self.v.lyric_box.iter().flat_map(|r| r.pressed.try_iter()).collect();
        for p in pressed {
            let caps = self.mini_caps();
            match p {
                Press::Toggle if caps.toggle => self.toggle(),
                Press::Previous if caps.previous => self.skip(-1),
                Press::Next if caps.next => self.skip(1),
                Press::Close if self.v.song_pop.shown.is_some() => self.v.song_pop.end(),
                Press::Close => self.extra.lyric_box.on = false,
                Press::Put(spot, screen) => (self.extra.lyric_box.spot, self.extra.lyric_box.screen) = (spot, screen),
                _ => continue,
            }
            if matches!(p, Press::Close | Press::Put(..)) {
                self.save()
            }
        }
        let set = self.extra.lyric_box;
        if !set.on && !set.pop {
            self.v.lyric_box = None;
            return;
        }
        let Some(shared) = self.v.lyric_box.as_ref().map(|r| r.shared.clone()) else { return };
        // The state of the window stands still while nobody sees it.
        let mut audio = self.player.snapshot();
        if !self.v.connect_remote.is_empty() && !audio.is_playing() && !audio.audio_loading {
            if let Some(cluster) = &self.connect.snapshot().cluster {
                audio = Arc::new(self.build_remote_state(cluster, &audio, session::now_ms()))
            }
        }
        let Some(song) = &audio.now_playing else {
            *lock(&shared.tune) = None;
            return;
        };
        let known = || self.pages.get(&Route::Lyrics(song.uri.clone())).cloned();
        {
            let mut extra = lock(&shared.extra);
            if extra.uri != song.uri {
                *extra = Extra { uri: song.uri.clone(), ..Default::default() };
                tokio::spawn(load(self.jobs.clone(), shared.clone(), song.clone(), known()));
            } else if matches!(extra.lyrics, Some(None)) {
                // Someone pressed Retry in the window.
                if let Some(page) = known() {
                    extra.lyrics = Some(Some(page))
                }
            }
        }
        // The box itself, or for a moment the news in its place.
        let (boxed, ready) = (set.on && !(set.no_games && self.in_game()), lock(&shared.extra).cover.is_some());
        let held = shared.hover.load(Ordering::Relaxed);
        #[cfg(windows)]
        let seen = game::we_are_in_front();
        #[cfg(not(windows))]
        let seen = false;
        let (uri, playing) = (song.uri.clone(), audio.is_playing());
        let news = self.v.song_pop.step(&uri, playing, ready, held, Instant::now());
        if boxed || !set.pop || seen && !held && news {
            // Whoever looks at Onda, or at the box, knows already.
            self.v.song_pop.end()
        }
        let pops = !boxed && self.v.song_pop.shown.is_some();
        if !boxed && !pops {
            *lock(&shared.tune) = None;
            return;
        }
        let set = if pops { Settings { look: Look::Pop, locked: false, ..set } } else { set };
        let here = self.v.connect_remote.is_empty();
        let caps = self.mini_caps();
        let look = self.extra.lyric_look;
        let bright = |c: Color| {
            let (hue, sat, value) = c.to_hsv();
            Color::from_hsv(hue, sat * 0.9, value.max(0.92))
        };
        let own = song.color.or_else(|| self.art.color(&song.art)).map_or(accent_color(), glow_color);
        let [first, second, ..] = living::relatives(own);
        let tune = Tune {
            uri: song.uri.clone(),
            title: song.title.clone(),
            artist: song.artist_names.clone(),
            playing: audio.is_playing(),
            loading: audio.audio_loading,
            pos: audio.position_ms as f64,
            at: Instant::now(),
            speed: audio.speed,
            duration: audio.duration_ms,
            can: [caps.previous, caps.toggle, caps.next],
            offset: self.extra.offset as i64,
            mode: self.extra.lyric_mode,
            look: LyricLook { style: self.extra.lyric_box.style, ..look },
            accent: look.color.map_or(bright(first), Color::hex),
            other: bright(second),
            still: self.extra.reduce,
            eco: self.eco(),
            set,
            sound: here.then(|| self.player.shared_equalizer()),
        };
        *lock(&shared.tune) = Some(Arc::new(tune));
    }
    /// The lines of the settings.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn lyric_box_settings(&mut self, ui: &mut Ui, note: &impl Fn(&mut Ui, &str)) {
        let before = self.extra.lyric_box;
        if self.setting_switch(ui, tr("Show the lyrics on top of other apps"), before.on) {
            self.extra.lyric_box.on ^= true
        }
        note(ui, tr("A box with the lyrics that stays on top of other apps and games. Point at it for the buttons, or drag it to another place."));
        let mut done = false;
        if before.on {
            if let Some(b) = self.setting_tall(ui, tr("Place on the screen"), 108.) {
                if let Some(spot) = places(ui, b, before.spot) {
                    self.extra.lyric_box.spot = spot
                }
            }
            if let Some(b) = self.setting_tall(ui, tr("Look of the box"), 78.) {
                if let Some(look) = looks(ui, b, before.look) {
                    self.extra.lyric_box.look = look
                }
            }
            if before.look == Look::Glass {
                note(ui, tr("Clear glass looks at the screen behind the box to bend and blur it. Nothing of that is kept, and the box does not show up in recordings and screenshots. While a game or video fills the screen, it does not look: the glass is still clear then, but does not bend or blur."))
            }
            // The island is too low for lyrics that move.
            if let Some(b) = (before.look != Look::Island).then(|| self.setting(ui, tr("Lyrics in the box"))).flatten() {
                let mut n = STYLES.iter().position(|s| s.0 == before.style).unwrap_or(0);
                let names = STYLES.map(|s| tr(s.1));
                if ui.in_rect("box-style", b, |ui| ui.add(Segmented::new(&mut n, &names).width(b.width()))).changed() {
                    self.extra.lyric_box.style = STYLES[n].0
                }
            }
            for (label, range) in [("Size of the box", 80.0..=150.), ("Darkness of the glass", 0.0..=100.)] {
                if label != "Size of the box" && before.look != Look::Glass {
                    continue;
                }
                let Some(b) = self.setting(ui, tr(label)) else { continue };
                let set = &mut self.extra.lyric_box;
                let field = if label == "Size of the box" { &mut set.size } else { &mut set.dark };
                let mut value = (*field * 100.).round();
                let r = ui.in_rect(label, sub(b, 0., 1., b.width() - 54., 32.), |ui| {
                    ui.add(Slider::new(&mut value, range).step(1.).scale(0.59).width(ui.available_width()).tint(accent_color()).track_color(Color::white(0.18)))
                });
                ui.ctx.access_label(r.id, tr(label));
                right(ui, sub(b, b.width() - 48., 0., 48., 34.), &format!("{value:.0}%"), 13., Weight::Medium, muted_color());
                if r.changed() {
                    *field = value / 100.
                }
                // A drag is written down when it ends.
                done |= r.released || r.changed() && !r.held;
                if r.held {
                    ui.ctx.request_repaint()
                }
            }
            if self.setting_switch(ui, tr("Clicks go through the box"), before.locked) {
                self.extra.lyric_box.locked ^= true
            }
        }
        if before.on && !self.extra.no_game_mode && self.setting_switch(ui, tr("Hide the box during games"), before.no_games) {
            self.extra.lyric_box.no_games ^= true
        }
        if self.setting_switch(ui, tr("Show new songs for a moment"), before.pop) {
            self.extra.lyric_box.pop ^= true
        }
        note(ui, tr("When a song begins, its cover and name come out of the edge of the screen. Not while Onda is in front or the box is there."));
        let now = self.extra.lyric_box;
        if (now.pop, now.no_games) != (before.pop, before.no_games) || (now.on, now.look, now.spot, now.style, now.locked) != (before.on, before.look, before.spot, before.style, before.locked) || done {
            self.save()
        }
    }
}
/// The looks, two in a row.
fn looks(ui: &mut Ui, b: Rect, now: Look) -> Option<Look> {
    let wide = ((b.width() - 6.) * 0.5).min(136.);
    let mut out = None;
    for (n, (look, label)) in LOOKS.into_iter().enumerate() {
        let (x, y) = ((n % 2) as f32, (n / 2) as f32);
        let a = sub(b, b.width() - (2. - x) * wide - (1. - x) * 6., y * 42., wide, 36.);
        let (r, h) = hit(ui, label, a, tr(label));
        let t = ui.ctx.animate_bool(r.id.with("on"), look == now, Tuning::SNAP).clamp(0., 1.);
        let mut p = ui.painter();
        p.fill(a, 11., Color::white(0.07 + 0.06 * h + 0.07 * t));
        p.stroke(a.shrink(0.75), 10.25, 1.5, accent_color().fade(t));
        center(ui, a.shrink2(vec2(8., 0.)), tr(label), 13., Weight::Semibold, muted_color().lerp(text_color(), t.max(h)));
        if r.clicked() {
            out = Some(look)
        }
    }
    out
}
/// A small screen with the six places.
fn places(ui: &mut Ui, b: Rect, now: Spot) -> Option<Spot> {
    let screen = sub(b, b.width() - 172., 0., 172., b.height());
    ui.painter().fill(screen, 11., Color::black(0.28));
    ui.painter().stroke(screen.shrink(0.5), 11., 1., Color::white(0.16));
    let mut out = None;
    for (spot, label) in Spot::ALL {
        let a = sub(screen, spot.column() as f32 * 56. + 2., if spot.low() { b.height() - 38. } else { 0. }, 56., 38.);
        let (r, h) = hit(ui, label, a, tr(label));
        let t = ui.ctx.animate_bool(r.id.with("on"), spot == now, Tuning::SNAP).clamp(0., 1.);
        let pill = Rect::from_center_size(a.center(), vec2(40. + 4. * t, 14. + 2. * t));
        ui.painter().fill(pill, Corner::Capsule, Color::white(0.13 + 0.14 * h).lerp(accent_color(), t));
        if r.hovered {
            tooltip(ui.ctx, r.id, r.rect, tr(label))
        }
        if r.clicked() {
            out = Some(spot)
        }
    }
    out
}

#[test]
fn settings_from_before_there_was_a_box_still_load() {
    let extra: Extras = serde_json::from_str("{}").unwrap();
    assert_eq!(extra.lyric_box, Settings::default());
    assert!(!extra.lyric_box.on);
    let some: Settings = serde_json::from_str(r#"{"on":true,"spot":"BottomRight"}"#).unwrap();
    assert!(some.on && some.spot == Spot::BottomRight && some.size == 1. && some.look == Look::Cover);
    assert_eq!((Spot::BottomRight.column(), Spot::BottomRight.low(), Spot::Top.column(), Spot::Top.low()), (2, true, 1, false));
}

#[test]
fn a_new_song_is_shown_once_and_stays_under_the_pointer() {
    let (mut pop, start) = (Pop::default(), Instant::now());
    let at = |ms| start + Duration::from_millis(ms);
    assert!(!pop.step("a", false, true, false, at(0)), "nothing plays yet");
    assert!(pop.step("a", true, true, false, at(9000)));
    assert!(pop.step("a", true, true, false, at(13_000)));
    assert!(!pop.step("a", true, true, false, at(13_300)));
    assert!(!pop.step("a", true, true, false, at(20_000)), "only once");
    assert!(!pop.step("b", true, false, false, at(30_000)), "it waits for the cover");
    assert!(pop.step("b", true, false, false, at(31_600)), "but not for long");
    for ms in (32_000..60_000).step_by(400) {
        assert!(pop.step("b", true, true, true, at(ms)))
    }
    assert!(pop.step("b", true, true, false, at(61_000)));
    assert!(!pop.step("b", true, true, false, at(64_500)));
    pop.step("c", true, true, false, at(70_000));
    pop.end();
    assert!(!pop.step("c", true, true, false, at(70_100)), "it was closed")
}
