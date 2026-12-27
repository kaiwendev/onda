//! Quick search: one field that finds songs, playlists, settings and actions, all with the keyboard.
use super::*;
use onda_core::catalog::{Card, SearchData};
use shortcuts::Action;

const LINE: f32 = 48.;
/// Pause in typing before Spotify is asked.
const REST: f64 = 0.22;

/// A window over the others that comes and goes.
pub struct Sheet {
    opened: f64,
    closing: Option<f64>,
}
impl Sheet {
    pub fn new(now: f64) -> Self {
        Self { opened: now, closing: None }
    }
    pub fn close(&mut self, now: f64) -> bool {
        let first = self.closing.is_none();
        self.closing.get_or_insert(now);
        first
    }
    /// Draws it with `body`, which says when it is done. `false` once it is gone.
    pub fn show(&mut self, ctx: &mut Context, name: &str, reduce: bool, area: Rect, body: impl FnOnce(&mut Ui) -> bool) -> bool {
        let now = ctx.time;
        let t = match self.closing {
            Some(_) if reduce => 0.,
            None if reduce => 1.,
            Some(at) => (1. - stage::phase(now, at, 0.16)).clamp(0., 1.),
            None => stage::phase(now, self.opened, 0.2),
        };
        if self.closing.is_some() && t <= 0.001 {
            return false;
        }
        if t < 1. {
            ctx.request_repaint()
        }
        let screen = ctx.screen;
        let block = ctx.layer(Id::new((name, "scrim")), Order::Modal);
        ctx.interact(Id::new((name, "block")), screen, screen, block, Sense::Click);
        ctx.painter(block, screen).fill(screen, 0., Color::black(0.36 * t));
        let mut done = ctx.pressed_outside(area) || ctx.input.take_key(Key::Escape);
        ctx.clear_focus_list();
        Panel::new((name, self.opened.to_bits()), swell(area, t, self.closing.is_none())).presence(t).order(Order::Popup).padding(16.).corner(26.).show(ctx, |ui| {
            ui.opacity = t;
            ui.spacing = 0.;
            done |= body(ui)
        });
        if done {
            self.close(now);
        }
        true
    }
}

/// The shape of a window that comes: it springs open like a drop, higher than wide at first, and
/// swings past its size once.
pub fn swell(area: Rect, t: f32, opens: bool) -> Rect {
    let left = 1. - t;
    if !opens {
        return area.scale_from_center(1. - 0.05 * left, 1. - 0.05 * left);
    }
    let swing = (t * std::f32::consts::PI * 1.5).sin() * left;
    area.scale_from_center(1. - 0.2 * left + 0.07 * swing, 1. - 0.12 * left - 0.05 * swing)
}

pub struct Quick {
    sheet: Sheet,
    query: String,
    typed: f64,
    /// What Spotify was asked for last.
    asked: String,
    found: Option<SearchData>,
    answers: mpsc::Receiver<(String, Option<SearchData>)>,
    answer: mpsc::Sender<(String, Option<SearchData>)>,
    picked: usize,
    fresh: bool,
}

/// Something to choose.
#[derive(Clone)]
enum Hit {
    Act(Action),
    Go(&'static str, Route),
    Item(LibraryItem),
    Card(&'static str, Card),
    Song(Track),
}
impl Hit {
    fn name(&self) -> &str {
        match self {
            Self::Act(a) => tr(a.label()),
            Self::Go(name, _) => tr(name),
            Self::Item(i) => &i.name,
            Self::Card(_, c) => &c.title,
            Self::Song(t) => &t.title,
        }
    }
    fn kind(&self) -> &'static str {
        tr(match self {
            Self::Act(_) => "Action",
            Self::Go(..) => "Page",
            Self::Card(kind, _) => kind,
            Self::Song(_) => "Song",
            Self::Item(i) => match i.kind {
                LibraryKind::Artist => "Artist",
                LibraryKind::Album => "Album",
                LibraryKind::Show => "Podcast",
                LibraryKind::Audiobook => "Audiobook",
                _ => "Playlist",
            },
        })
    }
}
/// How well `name` fits: 0 when it begins with `q`, 1 when a word of it does, 2 when it is within.
fn fits(name: &str, q: &str) -> Option<u8> {
    let name = name.to_lowercase();
    if name.starts_with(q) {
        Some(0)
    } else if name.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(q)) || name.contains(&format!(" {q}")) {
        Some(1)
    } else {
        name.contains(q).then_some(2)
    }
}
/// The best `most` of these.
fn best(all: impl Iterator<Item = Hit>, q: &str, most: usize) -> Vec<(u8, Hit)> {
    let mut out: Vec<_> = all.filter_map(|h| Some((fits(h.name(), q)?, h))).collect();
    out.sort_by_key(|h| h.0);
    out.truncate(most);
    out
}

impl Desk {
    pub fn open_quick(&mut self, ctx: &mut Context) {
        if self.v.quick.as_ref().is_some_and(|q| q.sheet.closing.is_none()) {
            self.close_sheets(ctx.time);
            return;
        }
        ctx.close_popups();
        let (answer, answers) = mpsc::channel();
        self.v.quick = Some(Quick { sheet: Sheet::new(ctx.time), query: String::new(), typed: 0., asked: String::new(), found: None, answers, answer, picked: 0, fresh: true });
        ctx.request_repaint()
    }
    /// Whether one of the windows here covers the rest.
    pub fn sheet_open(&self) -> bool {
        self.v.quick.is_some() || self.v.cleanup.is_some() || self.v.moods.is_some() || self.v.story.is_some()
    }
    pub fn close_sheets(&mut self, now: f64) -> bool {
        let top = self.v.quick.as_mut().is_some_and(|q| q.sheet.close(now)) || self.v.story.as_mut().is_some_and(|s| s.close(now));
        let top = top || self.v.moods.as_mut().is_some_and(|m| m.sheet.close(now));
        top || self.v.cleanup.as_mut().is_some_and(|c| c.sheet.close(now))
    }
    fn quick_hits(&self, q: &Quick) -> Vec<Hit> {
        let query = q.query.trim().to_lowercase();
        let items = || self.library().iter().filter(|i| i.kind != LibraryKind::Folder).cloned().map(Hit::Item);
        if query.is_empty() {
            return items().take(8).collect();
        }
        let pages = [("Home", Route::home()), ("Liked Songs", Route::item(LIKED)), ("Settings", Route::Settings), ("Stats", Route::Stats), ("Themes", Route::Themes), ("Local files", Route::Files)];
        let own = best(items(), &query, 4);
        let does = best(Action::all(false).filter(|a| *a != Action::Quick).map(Hit::Act).chain(pages.map(|p| Hit::Go(p.0, p.1))), &query, 4);
        let (sure, other): (Vec<_>, Vec<_>) = own.into_iter().chain(does).partition(|h| h.0 < 2);
        let mut out: Vec<Hit> = sure.into_iter().map(|h| h.1).collect();
        if let Some(s) = q.found.as_ref() {
            out.extend(s.tracks.iter().filter(|t| !self.track_blocked(t)).take(5).cloned().map(Hit::Song));
            let known: Vec<String> = out.iter().filter_map(|h| if let Hit::Item(i) = h { Some(i.uri.clone()) } else { None }).collect();
            for (kind, cards) in [("Artist", &s.artists), ("Album", &s.albums), ("Playlist", &s.playlists)] {
                out.extend(cards.iter().filter(|c| !known.contains(&c.uri)).take(2).cloned().map(|c| Hit::Card(kind, c)))
            }
        }
        out.extend(other.into_iter().map(|h| h.1));
        out
    }
    pub fn quick_search(&mut self, ctx: &mut Context) {
        let Some(mut q) = self.v.quick.take() else { return };
        for (query, found) in q.answers.try_iter() {
            // An answer to what is no longer asked comes too late.
            if query == q.asked {
                q.found = found
            }
        }
        let query = q.query.trim().to_owned();
        if query != q.asked {
            let left = q.typed + REST - ctx.time;
            if left > 0. {
                ctx.request_repaint_after(Duration::from_secs_f64(left))
            } else {
                q.asked = query.clone();
                q.found = None;
                if !query.is_empty() {
                    let (jobs, tx, waker) = (self.jobs.clone(), q.answer.clone(), ctx.waker());
                    tokio::spawn(async move {
                        let found = match jobs.fetch(&Route::Search(query.clone())).await {
                            Ok(Page::Search(s)) => Some(s),
                            _ => None,
                        };
                        let _ = tx.send((query, found));
                        if let Some(w) = waker {
                            w.wake()
                        }
                    });
                }
            }
        }
        let hits = self.quick_hits(&q);
        let screen = ctx.screen;
        let room = (screen.height() - 150.).clamp(LINE * 3., LINE * 8.);
        let size = vec2((screen.width() - 32.).min(620.), room + 90.);
        let area = Rect::from_center_size(screen.center() - vec2(0., (screen.height() - size.y) * 0.12), size);
        let reduce = self.extra.reduce;
        let mut chosen = None;
        let Quick { sheet, query, typed, picked, fresh, .. } = &mut q;
        let stays = sheet.show(ctx, "quick-search", reduce, area, |ui| {
            // Before the field sees them.
            for (key, by) in [(Key::Up, hits.len().saturating_sub(1)), (Key::Down, 1)] {
                if ui.ctx.input.take_key(key) && !hits.is_empty() {
                    *picked = (*picked + by) % hits.len()
                }
            }
            let enter = ui.ctx.input.take_key(Key::Enter);
            let before = query.clone();
            let a = row(ui, 44.);
            let r = ui.in_rect("quick-field", a, |ui| ui.add(TextEdit::new(query).search().hint(tr("Find a song, playlist, setting or action")).width(a.width())));
            ui.ctx.access_label(r.id, tr("Quick search"));
            self.v.editing |= r.focused;
            if std::mem::take(fresh) {
                ui.ctx.set_focus(Some(r.id));
                ui.ctx.request_repaint()
            }
            if *query != before {
                (*typed, *picked) = (ui.ctx.time, 0);
                ui.ctx.request_repaint()
            }
            *picked = (*picked).min(hits.len().saturating_sub(1));
            ui.space(10.);
            if hits.is_empty() {
                let a = row(ui, LINE * 2.);
                center(ui, a, tr("Nothing found"), 14., Weight::Medium, muted_color())
            }
            let fit = (room / LINE) as usize;
            let first = (*picked + 1).saturating_sub(fit);
            for (n, h) in hits.iter().enumerate().skip(first).take(fit) {
                let a = row(ui, LINE);
                let (r, over) = hit(ui, ("quick", n), a, h.name());
                let on = n == *picked;
                ui.painter().fill(a.shrink2(vec2(0., 1.)), 12., Color::white(if on { 0.13 } else { 0.06 * over }));
                self.quick_line(ui, a, h);
                if r.clicked() || enter && on {
                    chosen = Some(h.clone())
                }
            }
            chosen.is_some()
        });
        if stays {
            self.v.quick = Some(q)
        }
        match chosen {
            Some(Hit::Act(a)) => {
                self.close_sheets(ctx.time);
                self.v.editing = false;
                self.act(ctx, a)
            }
            Some(Hit::Go(_, Route::Files)) => self.go_local(),
            Some(Hit::Go(_, r)) => self.go(r),
            Some(Hit::Item(i)) => {
                let u = if i.kind == LibraryKind::LikedSongs { LIKED.to_owned() } else { i.uri };
                self.open(ctx, &u)
            }
            Some(Hit::Card(_, c)) => self.open(ctx, &c.uri),
            Some(Hit::Song(t)) => self.play_index(tr("Search"), "", &[t], 0, ctx.time),
            None => return,
        }
        // What was found is on a page, which the big player would hide.
        self.v.expanded &= self.audio.now_playing.is_some() && self.route == Route::home();
        ctx.set_focus(None);
        ctx.request_repaint()
    }
    fn quick_line(&mut self, ui: &mut Ui, a: Rect, h: &Hit) {
        let art = sub(a, 8., 6., 36., 36.);
        let below = match h {
            Hit::Act(action) => self.extra.shortcuts.label(*action),
            Hit::Go(..) => String::new(),
            Hit::Item(i) => i.subtitle.clone(),
            Hit::Card(_, c) => c.subtitle.clone(),
            Hit::Song(t) => t.artist_names.clone(),
        };
        match h {
            Hit::Item(i) => self.cover(ui, art, &i.art, i.kind == LibraryKind::Artist, Icon::Music),
            Hit::Card(_, c) => self.cover(ui, art, &c.art, c.round, Icon::Music),
            Hit::Song(t) => self.cover(ui, art, &t.art, false, Icon::Music),
            _ => {
                let mut p = ui.painter();
                p.fill(art, 10., Color::white(0.08));
                p.icon(art.center(), 18., Icon::ChevronRight, muted_color())
            }
        }
        let kind = h.kind();
        let side = 92.;
        let w = a.width() - 54. - side - 12.;
        if below.is_empty() {
            text(ui, sub(a, 54., 0., w, LINE), h.name(), 14.5, Weight::Semibold, WHITE)
        } else {
            text(ui, sub(a, 54., 5., w, 20.), h.name(), 14.5, Weight::Semibold, WHITE);
            text(ui, sub(a, 54., 25., w, 18.), &below, 12.5, Weight::Medium, muted_color())
        }
        right(ui, sub(a, a.width() - side - 10., 0., side, LINE), kind, 12.5, Weight::Medium, muted_color())
    }
}

#[test]
fn what_begins_with_the_letters_comes_first() {
    assert_eq!(fits("Night drive", "ni"), Some(0));
    assert_eq!(fits("Late Night", "ni"), Some(1));
    assert_eq!(fits("Running", "ni"), Some(2));
    assert_eq!(fits("Running", "x"), None);
    assert_eq!(fits("Ночь в городе", "гор"), Some(1));
    let go = |n| Hit::Go(n, Route::Settings);
    let names: Vec<_> = best([go("Mini player"), go("Late Night"), go("Night"), go("Mute")].into_iter(), "ni", 2).iter().map(|h| h.1.name().to_owned()).collect();
    assert_eq!(names, ["Night", "Late Night"]);
}
