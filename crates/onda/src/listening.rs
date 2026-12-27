//! What was heard here, counted on this computer and nowhere else: a line in a file for every
//! song, and the page that sums them up.
use super::*;
use std::{collections::HashSet, io::Write, time::Instant};

const DAY: i64 = 86_400_000;
/// From here on a song counts as played, as it does at Spotify, or from half of a shorter one.
const COUNTS: u64 = 30_000;
/// Shorter than this it was only skipped over.
const LEAST: u64 = 5_000;
/// Weeks on the map of days, if it is wide enough for a year.
const WEEKS: usize = 53;
/// Computers sleep and clocks jump. No two looks at the player are this far apart.
const GAP: Duration = Duration::from_secs(5);

/// One song, for as long as it was heard.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Play {
    /// Whose it is. Several people may use one computer.
    pub user: String,
    /// Milliseconds since 1970, and what the clock on the wall was ahead of that by, in minutes.
    pub at: u64,
    pub zone: i32,
    /// How long it was heard, by the clock and not by the song.
    pub ms: u64,
    /// Long enough to count as played.
    pub played: bool,
    pub uri: String,
    pub title: String,
    pub artist: String,
    pub artist_uri: String,
    pub art: String,
}
impl Play {
    fn wall(&self) -> i64 {
        self.at as i64 + self.zone as i64 * 60_000
    }
    fn day(&self) -> i64 {
        self.wall().div_euclid(DAY)
    }
    fn is_music(&self) -> bool {
        !self.uri.starts_with("spotify:episode:")
    }
}

/// The song that plays now, and when it was last looked at.
struct Running {
    play: Play,
    generation: u64,
    duration: u64,
    seen: Option<Instant>,
}

pub struct Listening {
    pub plays: Vec<Play>,
    /// Heard, and not in the file yet.
    fresh: Vec<Play>,
    pub loaded: bool,
    running: Option<Running>,
    pub range: usize,
    /// The first press asks, the second one deletes.
    sure: Option<f64>,
    /// For this range, day and number of plays.
    sums: Option<((usize, i64, usize), std::rc::Rc<Sums>)>,
}

impl Default for Listening {
    fn default() -> Self {
        Self { plays: Vec::new(), fresh: Vec::new(), loaded: false, running: None, range: 1, sure: None, sums: None }
    }
}

fn file() -> PathBuf {
    user_data::data_dir().join("listening.jsonl")
}
/// All that `user` has heard.
pub fn load(user: &str) -> Vec<Play> {
    // Tests leave the history of the one who runs them alone.
    let Some(all) = std::fs::read(file()).ok().filter(|_| !cfg!(test)) else { return Vec::new() };
    read(&all, user)
}
fn read(all: &[u8], user: &str) -> Vec<Play> {
    // A line that was cut off by a crash is left out.
    all.split(|b| *b == b'\n').filter(|l| !l.is_empty()).filter_map(|l| serde_json::from_slice::<Play>(l).ok()).filter(|p| p.user == user).collect()
}
fn lines(plays: &[Play]) -> Vec<u8> {
    let mut out = Vec::new();
    for json in plays.iter().filter_map(|p| serde_json::to_vec(p).ok()) {
        // In front, so that half a line before it stays alone.
        out.push(b'\n');
        out.extend(json)
    }
    out
}
fn append(plays: &[Play]) {
    if cfg!(test) {
        return;
    }
    let written = std::fs::OpenOptions::new().create(true).append(true).open(file()).and_then(|mut f| f.write_all(&lines(plays)));
    if let Err(e) = written {
        eprintln!("listening history: {e}")
    }
}
/// Leaves only what others have heard.
fn forget(user: &str) {
    let Some(all) = std::fs::read(file()).ok().filter(|_| !cfg!(test)) else { return };
    let rest: Vec<Play> = all.split(|b| *b == b'\n').filter_map(|l| serde_json::from_slice::<Play>(l).ok()).filter(|p| p.user != user).collect();
    let _ = if rest.is_empty() { std::fs::remove_file(file()).is_ok() } else { user_data::write_settings(&file(), &lines(&rest)).is_ok() };
}

#[derive(Clone, Debug, PartialEq)]
pub struct Top {
    pub uri: String,
    pub name: String,
    pub by: String,
    pub art: String,
    pub plays: usize,
    pub ms: u64,
}
#[derive(Debug, Default, PartialEq)]
pub struct Sums {
    pub ms: u64,
    /// In as many days before these, if there was something to hear.
    pub before: Option<u64>,
    pub plays: usize,
    pub songs: usize,
    pub artists: usize,
    pub top_songs: Vec<Top>,
    pub top_artists: Vec<Top>,
    pub hours: [u64; 24],
    /// By weeks that begin on Monday. The last one is this week.
    pub days: Vec<u64>,
    /// Days in a row until today or yesterday.
    pub streak: usize,
}
/// `span` in days, today included.
fn sum(plays: &[Play], span: Option<i64>, today: i64) -> Sums {
    let mut out = Sums { days: vec![0; WEEKS * 7], ..Default::default() };
    let (mut songs, mut artists) = (HashMap::<&str, Top>::new(), HashMap::<&str, Top>::new());
    let mut heard = HashSet::new();
    // 1970 began on a Thursday.
    let first = today - (today + 3).rem_euclid(7) - (WEEKS as i64 - 1) * 7;
    for p in plays {
        let day = p.day();
        heard.insert(day);
        if let Some(d) = usize::try_from(day - first).ok().and_then(|n| out.days.get_mut(n)) {
            *d += p.ms
        }
        if span.is_some_and(|s| day <= today - s) {
            if span.is_some_and(|s| day > today - 2 * s) {
                *out.before.get_or_insert(0) += p.ms
            }
            continue;
        }
        out.ms += p.ms;
        out.hours[(p.wall().rem_euclid(DAY) / (DAY / 24)) as usize] += p.ms;
        if !p.is_music() {
            continue;
        }
        out.plays += p.played as usize;
        let artist = if p.artist_uri.is_empty() { &p.artist } else { &p.artist_uri };
        let first_of = |s: &str| s.split(", ").next().unwrap_or_default().to_owned();
        for (map, key, name, uri) in [(&mut songs, &p.uri, p.title.clone(), &p.uri), (&mut artists, artist, first_of(&p.artist), &p.artist_uri)] {
            let new = || Top { uri: uri.clone(), name, by: p.artist.clone(), art: p.art.clone(), plays: 0, ms: 0 };
            let top = map.entry(key.as_str()).or_insert_with(new);
            top.plays += p.played as usize;
            top.ms += p.ms
        }
    }
    let order = |map: HashMap<&str, Top>| {
        let mut all: Vec<Top> = map.into_values().filter(|t| t.plays > 0 && !t.name.is_empty()).collect();
        all.sort_by(|a, b| b.plays.cmp(&a.plays).then(b.ms.cmp(&a.ms)).then_with(|| a.name.cmp(&b.name)));
        let count = all.len();
        all.truncate(5);
        (all, count)
    };
    (out.top_songs, out.songs) = order(songs);
    // Of an artist the picture of the song that is heard most, not of the first one.
    (out.top_artists, out.artists) = order(artists);
    for a in &mut out.top_artists {
        if let Some(song) = out.top_songs.iter().find(|s| s.by.split(", ").next() == Some(&a.name)) {
            a.art = song.art.clone()
        }
    }
    let last = if heard.contains(&today) { today } else { today - 1 };
    out.streak = (0..).take_while(|n| heard.contains(&(last - n))).count();
    out
}
/// The two hours with the most in them, from the first of them.
pub fn peak(hours: &[u64; 24]) -> Option<usize> {
    let two = |n: usize| hours[n] + hours[(n + 1) % 24];
    (0..24).filter(|n| two(*n) > 0).max_by_key(|n| (two(*n), std::cmp::Reverse(*n)))
}
pub fn habit(from: usize) -> &'static str {
    match from {
        5..=10 => tr("Early bird"),
        11..=16 => tr("Daytime listener"),
        17..=20 => tr("Evening listener"),
        _ => tr("Night owl"),
    }
}
/// As long as it takes to say it.
pub fn length(ms: u64) -> String {
    let min = ms / 60_000;
    if min >= 60 {
        tf("{h} hr {m} min", &[("h", &(min / 60).to_string()), ("m", &(min % 60).to_string())])
    } else {
        tf("{m} min", &[("m", &min.to_string())])
    }
}
pub const RANGES: [(&str, Option<i64>); 4] = [("Week", Some(7)), ("Month", Some(30)), ("Year", Some(365)), ("All time", None)];

pub fn picture(url: &str) -> ImageSet {
    if url.is_empty() {
        return ImageSet::default();
    }
    ImageSet { sources: vec![onda_core::catalog::ImageSource { url: url.into(), width: Some(300), height: Some(300) }] }
}

impl Desk {
    /// Looks at the player and counts. Has to run while the window is hidden, too.
    pub fn count_listening(&mut self) {
        let now = Instant::now();
        let audio = self.audio.clone();
        let here = self.remote_target().is_none();
        let song = audio.now_playing.as_ref().filter(|t| here && t.narration.is_none() && !t.uri.is_empty());
        let changed = self.listening.running.as_ref().is_some_and(|r| {
            // A new file for the same song, as after a change of the quality, is no new play.
            song.is_none_or(|t| t.uri != r.play.uri || audio.playback_generation != r.generation && audio.position_ms < 10_000)
        });
        if changed {
            self.end_listening()
        }
        let Some(t) = song else { return };
        let playing = audio.is_playing() && !audio.audio_loading;
        if self.listening.running.is_none() {
            if !playing {
                return;
            }
            let play = Play {
                user: self.jobs.user.clone(),
                at: session::now_ms(),
                zone: native::minutes_ahead(),
                uri: t.uri.clone(),
                title: t.title.clone(),
                artist: t.artist_names.clone(),
                artist_uri: t.artists.first().map(|a| a.uri.clone()).unwrap_or_default(),
                art: t.art.pick(300).unwrap_or_default(),
                ..Default::default()
            };
            self.listening.running = Some(Running { play, generation: audio.playback_generation, duration: t.duration_ms, seen: None })
        }
        let Some(r) = &mut self.listening.running else { return };
        r.generation = audio.playback_generation;
        if let Some(seen) = r.seen {
            r.play.ms += now.saturating_duration_since(seen).min(GAP).as_millis() as u64
        }
        r.seen = playing.then_some(now)
    }
    fn end_listening(&mut self) {
        let Some(Running { mut play, duration, .. }) = self.listening.running.take() else { return };
        if play.ms < LEAST {
            return;
        }
        play.played = play.ms >= COUNTS || duration > 0 && play.ms * 2 >= duration;
        self.listening.plays.push(play.clone());
        self.listening.fresh.push(play);
        if self.listening.loaded {
            let fresh = std::mem::take(&mut self.listening.fresh);
            self.jobs.aside(move || append(&fresh))
        }
    }
    /// The app closes, or somebody else signs in.
    pub fn close_listening(&mut self) {
        self.end_listening();
        let fresh = std::mem::take(&mut self.listening.fresh);
        if !fresh.is_empty() {
            append(&fresh)
        }
    }
    /// Fetches what this listener has heard before.
    pub fn load_listening(&mut self) {
        self.listening.loaded = false;
        // Heard before the name of the listener was known.
        for p in self.listening.fresh.iter_mut().chain(self.listening.running.as_mut().map(|r| &mut r.play)) {
            p.user = self.jobs.user.clone()
        }
        self.jobs.listening()
    }
    /// What the file had. The songs since the start go behind it.
    pub fn listening_loaded(&mut self, mut plays: Vec<Play>) {
        plays.append(&mut self.listening.fresh.clone());
        self.listening.plays = plays;
        self.listening.loaded = true;
        self.listening.sums = None;
        let fresh = std::mem::take(&mut self.listening.fresh);
        if !fresh.is_empty() {
            self.jobs.aside(move || append(&fresh))
        }
    }
    fn sums(&mut self) -> std::rc::Rc<Sums> {
        let today = (session::now_ms() as i64 + self.listening.zone() * 60_000).div_euclid(DAY);
        let key = (self.listening.range, today, self.listening.plays.len());
        if let Some((_, sums)) = self.listening.sums.as_ref().filter(|s| s.0 == key) {
            return sums.clone();
        }
        let sums = std::rc::Rc::new(sum(&self.listening.plays, RANGES[self.listening.range].1, today));
        self.listening.sums = Some((key, sums.clone()));
        sums
    }
    pub fn stats_page(&mut self, ui: &mut Ui) {
        ui.spacing = 0.;
        let w = ui.available_width();
        page_title(ui, tr("Your listening"));
        let a = ui.available();
        let title = ui.ctx.measure(tr("Your listening"), 30., Weight::Bold).x;
        let labels = RANGES.map(|r| tr(r.0));
        let widths = labels.map(|l| button_width(ui, l, 13., 26., 0.));
        let share = button_width(ui, tr("Share"), 13.5, 50., 0.);
        let story = button_width(ui, tr("Story"), 13.5, 50., 0.);
        let all = widths.iter().sum::<f32>() + 6. * 3. + 22. + share + story;
        // Beside the title if there is room, or below it.
        let beside = title + all + 24. <= w;
        let line = if beside {
            rect(a.right() - all, a.top() - 38., all, 32.)
        } else {
            ui.space(6.);
            row(ui, 32.)
        };
        let mut x = 0.;
        for (n, label) in labels.into_iter().enumerate() {
            if chip(ui, label, sub(line, x, 2., widths[n], 28.), label, 13., self.listening.range == n) {
                self.listening.range = n
            }
            x += widths[n] + 6.
        }
        let sums = self.sums();
        let some = sums.ms > 0;
        if some && button(ui, "share-stats", sub(line, line.width() - share, 0., share, 32.), tr("Share"), Some(Icon::Share), 13.5, ui_kit::Tone::Main, false) {
            self.open_stats_card(ui.ctx, &sums)
        }
        // In a narrow window the chips take the line, so it goes below.
        let b = if beside || all <= w { sub(line, line.width() - share - 8. - story, 0., story, 32.) } else if some {
            ui.space(8.);
            row(ui, 32.)
        } else { line };
        let b = sub(b, 0., 0., story, 32.);
        if some && button(ui, "story", b, tr("Story"), Some(Icon::Play), 13.5, ui_kit::Tone::Main, false) {
            self.open_story(ui.ctx, sums.clone())
        }
        ui.space(18.);
        if !self.listening.loaded {
            let a = row(ui, 200.);
            spinner(ui, a.center(), 1.);
            return;
        }
        if !some {
            state(ui, Icon::Chart, tr("Nothing counted here yet"), tr("Songs count from half a minute on. Only what plays in Onda on this computer is counted."), None);
            self.listening_foot(ui);
            return;
        }
        const GAP: f32 = 14.;
        let two = w >= 640.;
        let half = if two { (w - GAP) * 0.5 } else { w };
        // A column of cards on each side, or all of them below each other.
        let a = row(ui, if two { 150. } else { 300. + GAP });
        self.time_card(ui, sub(a, 0., 0., half, 150.), &sums);
        clock_card(ui, if two { sub(a, half + GAP, 0., half, 150.) } else { sub(a, 0., 150. + GAP, half, 150.) }, &sums);
        ui.space(GAP);
        let songs = 58. + 5. * 50.;
        let artists = 168.;
        let days = songs - artists - GAP;
        let a = row(ui, if two { songs } else { songs + artists + 150. + 2. * GAP });
        self.top_songs(ui, sub(a, 0., 0., half, songs), &sums);
        let (x, y) = if two { (half + GAP, 0.) } else { (0., songs + GAP) };
        self.top_artists(ui, sub(a, x, y, half, artists), &sums);
        days_card(ui, sub(a, x, y + artists + GAP, half, if two { days } else { 150. }), &sums);
        self.listening_foot(ui)
    }
    fn time_card(&mut self, ui: &mut Ui, a: Rect, s: &Sums) {
        surface(ui, a, 18., 0.08);
        let mut x = 18.;
        if let Some(top) = s.top_songs.first().filter(|_| a.width() > 300.) {
            self.art_cover(ui, sub(a, 18., 18., 114., 114.), &top.art, false);
            x += 114. + 18.
        }
        let b = sub(a, x, 20., a.width() - x - 14., 110.);
        text(ui, sub(b, 0., 0., b.width(), 18.), tr("Time listened"), 13., Weight::Regular, muted_color());
        let words = length(s.ms);
        // As large as it fits.
        let size = (b.width() / ui.ctx.measure(&words, 30., Weight::Bold).x * 30.).clamp(19., 33.);
        text(ui, sub(b, 0., 19., b.width(), 42.), &words, size, Weight::Bold, WHITE);
        if let Some(before) = s.before {
            let more = s.ms >= before;
            let time = length(s.ms.abs_diff(before));
            let line = if more { tf("{time} more than before", &[("time", &time)]) } else { tf("{time} less than before", &[("time", &time)]) };
            text(ui, sub(b, 0., 62., b.width(), 20.), &line, 13., Weight::Medium, if more { accent_color() } else { muted_color() })
        }
        let line = tf("Plays: {plays} · Songs: {songs} · Artists: {artists}", &[("plays", &s.plays.to_string()), ("songs", &s.songs.to_string()), ("artists", &s.artists.to_string())]);
        text(ui, sub(b, 0., if s.before.is_some() { 88. } else { 66. }, b.width(), 20.), &line, 13., Weight::Regular, muted_color())
    }
    fn art_cover(&mut self, ui: &mut Ui, a: Rect, url: &str, round: bool) {
        self.cover(ui, a, &picture(url), round, if round { Icon::User } else { Icon::Music })
    }
    fn top_songs(&mut self, ui: &mut Ui, a: Rect, s: &Sums) {
        card(ui, a, tr("Top songs"), "");
        for (n, t) in s.top_songs.iter().enumerate() {
            let b = sub(a, 8., 48. + n as f32 * 50., a.width() - 16., 48.);
            let (r, h) = hit(ui, ("song", n), b, &format!("{}, {}", t.name, t.by));
            ui.painter().fill(b, 11., Color::white(0.075 * h));
            center(ui, sub(b, 4., 0., 22., 48.), &(n + 1).to_string(), 13.5, Weight::Medium, muted_color());
            self.art_cover(ui, sub(b, 32., 5., 38., 38.), &t.art, false);
            let plays = format!("{}×", t.plays);
            let w = ui.ctx.measure(&plays, 13., Weight::Medium).x;
            right(ui, sub(b, b.width() - w - 12., 0., w + 2., 48.), &plays, 13., Weight::Medium, muted_color());
            let w = b.width() - 82. - w - 22.;
            text(ui, sub(b, 82., 5., w, 20.), &t.name, 14., Weight::Semibold, WHITE);
            text(ui, sub(b, 82., 25., w, 18.), &t.by, 12.5, Weight::Regular, muted_color());
            if r.clicked() {
                self.open(ui.ctx, &t.uri)
            }
        }
    }
    fn top_artists(&mut self, ui: &mut Ui, a: Rect, s: &Sums) {
        card(ui, a, tr("Top artists"), "");
        let count = ((a.width() - 20.) / 84.).floor().clamp(3., 5.);
        let w = (a.width() - 20.) / count;
        for (n, t) in s.top_artists.iter().take(count as usize).enumerate() {
            let b = sub(a, 10. + n as f32 * w, 44., w, 116.);
            let (r, h) = hit(ui, ("artist", n), b, &t.name);
            ui.painter().fill(b, 12., Color::white(0.075 * h));
            self.art_cover(ui, sub(b, (w - 62.) * 0.5, 6., 62., 62.), &t.art, true);
            center(ui, sub(b, 4., 73., w - 8., 19.), &t.name, 13., Weight::Semibold, WHITE);
            center(ui, sub(b, 2., 92., w - 4., 17.), &length(t.ms), 12., Weight::Regular, muted_color());
            if r.clicked() && !t.uri.is_empty() {
                self.open(ui.ctx, &t.uri)
            }
        }
    }
    fn listening_foot(&mut self, ui: &mut Ui) {
        ui.space(14.);
        let sure = self.listening.sure.is_some_and(|at| ui.ctx.time - at < 6.);
        let delete = if sure { tr("Really delete it all?") } else { tr("Delete all") };
        let has = !self.listening.plays.is_empty();
        let w = if has { button_width(ui, delete, 12.5, 24., 0.) } else { 0. };
        let a = row(ui, 34.);
        text(ui, sub(a, 2., 0., a.width() - w - 12., 34.), tr("Counted on this computer only, and never sent anywhere."), 12.5, Weight::Regular, muted_color());
        if has && chip(ui, "delete-listening", sub(a, a.width() - w, 4., w, 26.), delete, 12.5, sure) {
            if sure {
                self.listening.plays.clear();
                self.listening.fresh.clear();
                self.listening.sums = None;
                self.listening.sure = None;
                let user = self.jobs.user.clone();
                self.jobs.aside(move || forget(&user))
            } else {
                self.listening.sure = Some(ui.ctx.time);
                ui.ctx.request_repaint_after(Duration::from_millis(6100))
            }
        }
        ui.space(12.)
    }
}
impl Listening {
    fn zone(&self) -> i64 {
        // Asked once for each song, which is often enough for a page.
        self.running.as_ref().map(|r| r.play.zone).or_else(|| self.plays.last().map(|p| p.zone)).unwrap_or_else(native::minutes_ahead) as i64
    }
}
fn card(ui: &mut Ui, a: Rect, title: &str, note: &str) {
    surface(ui, a, 18., 0.08);
    let b = sub(a, 18., 12., a.width() - 36., 28.);
    mark_heading(ui, b, title);
    text(ui, b, title, 16., Weight::Bold, WHITE);
    right(ui, b, note, 12.5, Weight::Medium, muted_color())
}
/// The hours of a day as rays around a clock, midnight at the top.
fn clock_card(ui: &mut Ui, a: Rect, s: &Sums) {
    surface(ui, a, 18., 0.08);
    let Some(from) = peak(&s.hours) else { return };
    let mid = vec2(a.left() + 82., a.center().y);
    let most = s.hours.iter().copied().max().unwrap_or(1).max(1) as f32;
    let mut p = ui.painter();
    for (n, ms) in s.hours.iter().enumerate() {
        let t = (*ms as f32 / most).sqrt();
        let (sin, cos) = ((n as f32 + 0.5) / 24. * std::f32::consts::TAU).sin_cos();
        let way = vec2(sin, -cos);
        let color = accent_color().lerp(PINK, t).fade(0.3 + 0.7 * t);
        p.line(mid + way * 25., mid + way * (29. + 31. * t), 4., color)
    }
    drop(p);
    center(ui, Rect::from_center_size(mid, vec2(44., 20.)), tr("24 h"), 12., Weight::Semibold, muted_color());
    let b = sub(a, 162., 36., a.width() - 174., 80.);
    text(ui, sub(b, 0., 0., b.width(), 18.), tr("Listening clock"), 13., Weight::Regular, muted_color());
    text(ui, sub(b, 0., 20., b.width(), 28.), habit(from), 20., Weight::Bold, WHITE);
    let hour = |h: usize| format!("{:02}:00", h % 24);
    text(ui, sub(b, 0., 50., b.width(), 20.), &tf("Mostly {from} to {to}", &[("from", &hour(from)), ("to", &hour(from + 2))]), 13., Weight::Regular, muted_color())
}
fn days_card(ui: &mut Ui, a: Rect, s: &Sums) {
    let streak = if s.streak > 1 { tf("Days in a row: {n}", &[("n", &s.streak.to_string())]) } else { String::new() };
    card(ui, a, tr("Every day"), &streak);
    let b = sub(a, 18., 44., a.width() - 36., a.height() - 56.);
    let h = b.height() / 7.;
    let weeks = ((b.width() / (h * 1.3)) as usize).clamp(1, WEEKS);
    let w = b.width() / weeks as f32;
    let most = s.days.iter().copied().max().unwrap_or(1).max(1) as f32;
    let gap = (h * 0.22).min(2.5);
    let mut p = ui.painter();
    for (n, ms) in s.days[(WEEKS - weeks) * 7..].iter().enumerate() {
        let at = vec2(b.left() + (n / 7) as f32 * w, b.top() + (n % 7) as f32 * h);
        let color = if *ms == 0 { Color::white(0.08) } else { accent_color().fade(0.3 + 0.7 * (*ms as f32 / most).sqrt()) };
        p.fill(rect(at.x, at.y, w - gap, h - gap), (h - gap) * 0.3, color)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn play(day: i64, hour: i64, n: usize, ms: u64) -> Play {
        let (uri, artist) = (format!("spotify:track:{n}"), format!("Band {}", n % 2));
        Play { user: "me".into(), at: (day * DAY + hour * 3_600_000) as u64, ms, played: ms >= COUNTS, title: uri.clone(), uri, artist_uri: artist.clone(), artist, ..Default::default() }
    }
    #[test]
    fn the_sums_are_right() {
        // 20 000 is Friday, 4 October 2024.
        let today = 20_000;
        let plays = [play(today, 22, 1, 200_000), play(today, 23, 1, 200_000), play(today - 1, 22, 2, 100_000), play(today - 2, 9, 3, 10_000), play(today - 6, 8, 3, 60_000), play(today - 7, 8, 3, 50_000), play(today - 20, 8, 4, 40_000)];
        let s = sum(&plays, Some(7), today);
        assert_eq!((s.ms, s.before, s.plays, s.songs, s.artists), (570_000, Some(50_000), 4, 3, 2));
        assert_eq!((s.top_songs[0].uri.as_str(), s.top_songs[0].plays), ("spotify:track:1", 2));
        assert_eq!((s.top_artists[0].name.as_str(), s.top_artists[0].plays), ("Band 1", 3));
        assert_eq!((s.streak, peak(&s.hours)), (3, Some(22)));
        assert_eq!(s.days[(WEEKS - 1) * 7 + 4], 400_000, "Friday of this week");
        let all = sum(&plays, None, today);
        assert_eq!((all.ms, all.before, all.songs), (660_000, None, 4));
        assert_eq!(sum(&plays, None, today + 1).streak, 3, "today is not over yet");
        assert_eq!(sum(&plays, None, today + 2).streak, 0);
        assert_eq!(peak(&[0; 24]), None);
    }
    #[test]
    fn a_day_is_that_of_the_listener() {
        let late = Play { zone: 120, ..play(20_000, 23, 1, 40_000) };
        assert_eq!(late.day(), 20_001);
        assert_eq!(sum(&[late], Some(1), 20_001).hours[1], 40_000);
        assert_eq!(Play { zone: -300, ..play(20_000, 2, 1, 1) }.day(), 19_999);
    }
    #[test]
    fn the_file_survives_a_crash_and_knows_people_apart() {
        let (a, b) = (play(1, 1, 1, 40_000), Play { user: "you".into(), ..play(2, 1, 2, 40_000) });
        let mut all = lines(&[a.clone(), b.clone()]);
        all.extend(b"\n{\"user\":\"me\",\"at\":12");
        all.extend(lines(&[a.clone()]));
        assert_eq!(read(&all, "me"), [a.clone(), a]);
        assert_eq!(read(&all, "you"), [b]);
    }
}
