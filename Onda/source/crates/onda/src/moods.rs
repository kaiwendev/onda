//! Moods and lists that fill themselves, from the liked songs and from what was played here.
use super::*;
use listening::Play;
use quick::Sheet;
use onda_core::mix::Tempo;

const LINE: f32 = 50.;
const DAY: u64 = 86_400_000;
const MOST: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Blend {
    Chill,
    Hype,
    Focus,
    Sad,
    Forgotten,
    Month,
    Fresh,
    Unheard,
}
impl Blend {
    pub const MOODS: [Self; 4] = [Self::Chill, Self::Hype, Self::Focus, Self::Sad];
    pub const LISTS: [Self; 4] = [Self::Forgotten, Self::Month, Self::Fresh, Self::Unheard];
    pub fn name(self) -> &'static str {
        match self {
            Self::Chill => "Chill",
            Self::Hype => "Hype",
            Self::Focus => "Focus",
            Self::Sad => "Sad",
            Self::Forgotten => "Forgotten favorites",
            Self::Month => "Most played this month",
            Self::Fresh => "Newly liked",
            Self::Unheard => "Liked but never played",
        }
    }
    fn about(self) -> &'static str {
        match self {
            Self::Chill => "Slow liked songs",
            Self::Hype => "Fast liked songs",
            Self::Focus => "Liked songs with a steady, medium speed",
            Self::Sad => "Slow liked songs in a minor key",
            Self::Forgotten => "Liked, but not played in Onda for 3 months",
            Self::Month => "What you played most in Onda in the last 30 days",
            Self::Fresh => "Liked in the last 30 days",
            Self::Unheard => "Liked, and not played in Onda yet",
        }
    }
    fn mood(self) -> bool {
        Self::MOODS.contains(&self)
    }
    /// What the player calls the list it plays.
    fn uri(self) -> String {
        format!("onda:blend:{self:?}")
    }
    fn takes(self, t: &Track, tempo: &Tempo) -> bool {
        let (bpm, minor) = (tempo.bpm, tempo.key.ends_with('A'));
        bpm > 30.
            && match self {
                Self::Chill => bpm < 100.,
                Self::Hype => bpm >= 122.,
                Self::Focus => (84. ..=126.).contains(&bpm) && !t.explicit,
                Self::Sad => minor && bpm < 108.,
                _ => false,
            }
    }
}
/// The songs of a list, as it is now. `seed` shuffles the moods.
fn gather<'a>(blend: Blend, liked: &[Track], plays: &[Play], tempo: impl Fn(&str) -> Option<&'a Tempo>, now: u64, seed: u64) -> Vec<Track> {
    let mut last: HashMap<&str, u64> = HashMap::new();
    for p in plays.iter().filter(|p| p.played) {
        let at = last.entry(&p.uri).or_default();
        *at = p.at.max(*at)
    }
    let added = |t: &Track| parse_iso_seconds(&t.added_at).map(|s| s.max(0) as u64 * 1000);
    let mut out: Vec<Track> = match blend {
        Blend::Month => {
            let mut count: HashMap<&str, (usize, &Play)> = HashMap::new();
            for p in plays.iter().filter(|p| p.played && p.at + 30 * DAY >= now && p.uri.starts_with("spotify:track:")) {
                count.entry(&p.uri).or_insert((0, p)).0 += 1
            }
            let mut most: Vec<_> = count.into_values().collect();
            most.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.uri.cmp(&b.1.uri)));
            let full = |p: &Play| {
                liked.iter().find(|t| t.uri == p.uri).cloned().unwrap_or_else(|| Track {
                    uri: p.uri.clone(),
                    title: p.title.clone(),
                    artist_names: p.artist.clone(),
                    art: listening::picture(&p.art),
                    playable: true,
                    ..Default::default()
                })
            };
            most.into_iter().take(50).map(|m| full(m.1)).collect()
        }
        Blend::Fresh => {
            let mut new: Vec<_> = liked.iter().filter_map(|t| Some((added(t).filter(|at| at + 30 * DAY >= now)?, t))).collect();
            new.sort_by_key(|n| std::cmp::Reverse(n.0));
            new.into_iter().map(|n| n.1.clone()).collect()
        }
        Blend::Unheard => liked.iter().filter(|t| !last.contains_key(t.uri.as_str())).cloned().collect(),
        Blend::Forgotten => {
            // One that was liked lately is not forgotten, even when it was never played here.
            let mut old: Vec<_> = liked
                .iter()
                .filter_map(|t| Some((last.get(t.uri.as_str()).copied().into_iter().chain(added(t)).max()?, t)))
                .filter(|o| o.0 + 91 * DAY < now)
                .collect();
            old.sort_by_key(|o| o.0);
            old.into_iter().map(|o| o.1.clone()).collect()
        }
        mood => liked.iter().filter(|t| tempo(&t.uri).is_some_and(|b| mood.takes(t, b))).cloned().collect(),
    };
    out.retain(|t| t.playable);
    if blend.mood() || blend == Blend::Unheard {
        let mut x = seed | 1;
        for n in (1..out.len()).rev() {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            out.swap(n, (x % (n as u64 + 1)) as usize)
        }
    }
    out.truncate(MOST);
    out
}

pub struct Moods {
    pub sheet: Sheet,
    on: Blend,
    /// What it holds, and how much was known by then.
    songs: Option<((usize, usize), Vec<Track>)>,
    seed: u64,
}
/// Something that plays as soon as its songs are known.
pub struct Coming {
    blend: Blend,
    since: Instant,
}

impl Desk {
    fn liked(&self) -> Option<&[Track]> {
        match self.pages.get(&Route::item(LIKED))?.as_ref() {
            Page::List(l) => Some(&l.tracks),
            _ => None,
        }
    }
    /// Has everything loaded that a list needs. `None` until then, and while no more is known than `had`.
    fn blend_songs(&mut self, blend: Blend, seed: u64, had: Option<(usize, usize)>) -> Option<((usize, usize), Vec<Track>)> {
        let route = Route::item(LIKED);
        self.ensure(&route);
        let page = self.pages.get(&route).cloned();
        let liked = match page.as_deref() {
            Some(Page::List(l)) => l.tracks.as_slice(),
            _ if blend == Blend::Month && self.errors.contains_key(&route) => &[],
            _ => return None,
        };
        if blend.mood() {
            self.want_tempos(LIKED, liked.len(), liked.iter().map(|t| t.uri.as_str()))
        } else if !self.listening.loaded {
            return None;
        }
        let known = if blend.mood() { liked.iter().filter(|t| self.tempo(&t.uri).is_some()).count() } else { self.listening.plays.len() };
        if blend.mood() && known == 0 && !liked.is_empty() {
            return None;
        }
        let now = (liked.len(), known);
        if had == Some(now) {
            return None;
        }
        Some((now, gather(blend, liked, &self.listening.plays, |u| self.tempo(u), session::now_ms(), seed)))
    }
    pub fn open_moods(&mut self, ctx: &mut Context, on: Blend) {
        self.v.moods = Some(Moods { sheet: Sheet::new(ctx.time), on, songs: None, seed: session::now_ms() });
        ctx.request_repaint()
    }
    pub fn play_blend(&mut self, blend: Blend) {
        self.errors.remove(&Route::item(LIKED));
        self.v.coming = Some(Coming { blend, since: Instant::now() })
    }
    /// Starts what was asked for once it is there. Runs while the window is hidden, too.
    pub fn blend_poll(&mut self, ctx: Option<&mut Context>) {
        let Some(c) = &self.v.coming else { return };
        let (blend, late) = (c.blend, c.since.elapsed() > Duration::from_secs(20));
        // Tempos come in parts. A moment more gives a list that is not all from the newest songs.
        let whole = c.since.elapsed() > Duration::from_millis(if blend.mood() { 1200 } else { 0 });
        let songs = if whole { self.blend_songs(blend, session::now_ms(), None) } else { None };
        match songs {
            Some((_, songs)) if !songs.is_empty() => {
                self.v.coming = None;
                self.start(tr(blend.name()), &blend.uri(), &songs, 0);
                if let Some(ctx) = ctx {
                    ctx.toast(Some(Icon::Sparkles), &tf("{name}: {n} songs", &[("name", tr(blend.name())), ("n", &songs.len().to_string())]))
                }
            }
            Some(_) if blend.mood() && !late => (),
            None if !late => (),
            _ => {
                self.v.coming = None;
                if let Some(ctx) = ctx {
                    ctx.toast(Some(Icon::Info), tr("No liked songs fit this yet."))
                }
            }
        }
    }
    /// The moods on the first page. One press plays.
    pub fn mood_row(&mut self, ui: &mut Ui) {
        let labels: Vec<&str> = Blend::MOODS.iter().map(|m| tr(m.name())).chain([tr("More lists")]).collect();
        let widths: Vec<f32> = labels.iter().map(|l| button_width(ui, l, 13.5, 30., 64.)).collect();
        let at = flow(&widths, 8., ui.available_width());
        let a = row(ui, 34. + 40. * at.last().map_or(0, |p| p.1) as f32);
        for (n, label) in labels.iter().enumerate() {
            let b = sub(a, at[n].0, at[n].1 as f32 * 40., widths[n], 32.);
            let mood = Blend::MOODS.get(n).copied();
            let on = mood.is_some_and(|m| self.audio.context_uri == m.uri() || self.v.coming.as_ref().is_some_and(|c| c.blend == m));
            if chip(ui, ("mood", n), b, label, 13.5, on) {
                match mood {
                    Some(m) if self.audio.context_uri == m.uri() => self.toggle(),
                    Some(m) => self.play_blend(m),
                    None => self.open_moods(ui.ctx, Blend::Forgotten),
                }
            }
        }
    }
    pub fn moods_dialog(&mut self, ctx: &mut Context) {
        let Some(mut m) = self.v.moods.take() else { return };
        // As more tempos come in, a list gets longer. It keeps its order until then.
        if let Some(found) = self.blend_songs(m.on, m.seed, m.songs.as_ref().map(|s| s.0)) {
            m.songs = Some(found)
        }
        let failed = self.errors.contains_key(&Route::item(LIKED)) && self.liked().is_none();
        let screen = ctx.screen;
        let area = Rect::from_center_size(screen.center(), vec2((screen.width() - 32.).min(640.), (screen.height() - 40.).min(620.)));
        let reduce = self.extra.reduce;
        let (mut play, mut other) = (None, None);
        let Moods { sheet, on, songs, .. } = &mut m;
        let stays = sheet.show(ctx, "moods", reduce, area, |ui| {
            let a = row(ui, 38.);
            mark_heading(ui, a, tr("Moods and smart lists"));
            text(ui, sub(a, 4., 0., a.width() - 48., 38.), tr("Moods and smart lists"), 20., Weight::Bold, WHITE);
            if icon(ui, "moods-close", sub(a, a.width() - 38., 0., 38., 38.), Icon::Close, tr("Close"), false) {
                return true;
            }
            let all: Vec<Blend> = Blend::MOODS.into_iter().chain(Blend::LISTS).collect();
            let widths: Vec<f32> = all.iter().map(|b| button_width(ui, tr(b.name()), 13., 24., 0.)).collect();
            let at = flow(&widths, 6., ui.available_width());
            let a = row(ui, 36. * (at.last().map_or(0, |p| p.1) + 1) as f32 + 4.);
            for (n, b) in all.iter().enumerate() {
                if chip(ui, ("blend", n), sub(a, at[n].0, 2. + 36. * at[n].1 as f32, widths[n], 30.), tr(b.name()), 13., *on == *b) {
                    other = Some(*b)
                }
            }
            let a = row(ui, 26.);
            text(ui, sub(a, 4., 0., a.width() - 8., 24.), tr(on.about()), 13., Weight::Medium, muted_color());
            let songs = match songs {
                Some((_, songs)) if !songs.is_empty() => songs,
                other => {
                    let words = if failed { tr("Couldn’t load your liked songs") } else if other.is_none() { tr("Loading…") } else { tr("No liked songs fit this yet.") };
                    let a = row(ui, 110.);
                    center(ui, a, words, 14.5, Weight::Medium, muted_color());
                    return false;
                }
            };
            let height = ui.available_height() - 52.;
            ScrollArea::new().id(on.name()).height(height).fade(0., 16.).show(ui, |ui| {
                ui.spacing = 0.;
                for (n, t) in songs.iter().enumerate() {
                    let a = row(ui, LINE);
                    if !ui.clip.intersects(&a) {
                        continue;
                    }
                    let (r, over) = hit(ui, ("mood-song", n), a, &t.title);
                    ui.painter().fill(a.shrink2(vec2(0., 1.)), 12., Color::white(0.05 * over));
                    self.cover(ui, sub(a, 8., 6., 38., 38.), &t.art, false, Icon::Music);
                    let mark = if on.mood() { self.tempo(&t.uri).map(|b| tf("{n} BPM", &[("n", &format!("{:.0}", b.bpm))])).unwrap_or_default() } else { String::new() };
                    let w = a.width() - 58. - if mark.is_empty() { 10. } else { 86. };
                    text(ui, sub(a, 58., 5., w, 21.), &t.title, 14.5, Weight::Semibold, WHITE);
                    text(ui, sub(a, 58., 26., w, 18.), &t.artist_names, 12.5, Weight::Medium, muted_color());
                    right(ui, sub(a, a.width() - 86., 0., 76., LINE), &mark, 12.5, Weight::Medium, muted_color());
                    if r.clicked() {
                        play = Some(n)
                    }
                }
            });
            ui.space(10.);
            let a = row(ui, 40.);
            let label = tr("Play");
            let w = button_width(ui, label, 14., 56., 110.);
            text(ui, sub(a, 4., 0., a.width() - w - 14., 38.), &tf("Songs: {n}", &[("n", &songs.len().to_string())]), 13.5, Weight::Medium, muted_color());
            if button(ui, "moods-play", sub(a, a.width() - w, 0., w, 38.), label, Some(Icon::Play), 14., Tone::Main, true) {
                play = Some(0);
                return true;
            }
            false
        });
        if let (Some(n), Some((_, songs))) = (play, &m.songs) {
            self.v.coming = None;
            self.start(tr(m.on.name()), &m.on.uri(), songs, n)
        }
        if let Some(b) = other {
            (m.on, m.songs) = (b, None);
            ctx.request_repaint()
        }
        if stays {
            self.v.moods = Some(m)
        }
    }
}

#[test]
fn lists_fill_themselves() {
    let now = 1_700_000_000_000u64;
    let track = |uri: &str, days: u64| Track { uri: format!("spotify:track:{uri}"), title: uri.into(), playable: true, added_at: session::iso(now - days * DAY), ..Default::default() };
    let liked = [track("old", 400), track("heard", 300), track("new", 5), track("gone", 200)];
    let play = |uri: &str, days: u64| Play { uri: format!("spotify:track:{uri}"), title: uri.into(), at: now - days * DAY, played: true, ..Default::default() };
    let plays = [play("heard", 3), play("heard", 9), play("other", 2), play("gone", 120), play("old", 60)];
    let key = |bpm, key: &str| Tempo { bpm, key: key.into(), color: None };
    let tempos: HashMap<String, Tempo> = [("old", key(80., "8A")), ("heard", key(128., "8B")), ("new", key(90., "8B"))].map(|(u, t)| (format!("spotify:track:{u}"), t)).into();
    let list = |b| gather(b, &liked, &plays, |u| tempos.get(u), now, 5).into_iter().map(|t| t.title).collect::<Vec<_>>();
    assert_eq!(list(Blend::Forgotten), ["gone"]);
    assert_eq!(list(Blend::Month), ["heard", "other"]);
    assert_eq!(list(Blend::Fresh), ["new"]);
    assert_eq!(list(Blend::Unheard), ["new"]);
    assert_eq!(list(Blend::Hype), ["heard"]);
    assert_eq!(list(Blend::Sad), ["old"]);
    let mut chill = list(Blend::Chill);
    chill.sort();
    assert_eq!(chill, ["new", "old"]);
}
