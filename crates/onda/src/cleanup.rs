//! Finds songs that are twice in a playlist or no longer play, and takes out those that are ticked.
use super::*;
use quick::Sheet;

const LINE: f32 = 54.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Why {
    /// The very same song is further up.
    Twice,
    /// One with the same name and length by the same artist is further up.
    Alike,
    Silent,
}
#[derive(Clone, Debug)]
struct Find {
    uid: String,
    track: Track,
    why: Why,
    ticked: bool,
}
pub struct Cleanup {
    pub sheet: Sheet,
    uri: String,
    name: String,
    /// `None` until the playlist is loaded.
    finds: Option<Vec<Find>>,
}

fn look(l: &PlaylistPage) -> Vec<Find> {
    // Without their numbers songs can't be told apart, and the wrong one would go.
    if l.uids.len() != l.tracks.len() {
        return Vec::new();
    }
    let mut seen: HashSet<&str> = HashSet::new();
    let mut names: HashMap<(String, String), Vec<u64>> = HashMap::new();
    let mut out = Vec::new();
    for (t, uid) in l.tracks.iter().zip(&l.uids) {
        let first = t.artist_names.split(',').next().unwrap_or_default().trim().to_lowercase();
        let same = names.entry((t.title.trim().to_lowercase(), first)).or_default();
        let why = if !seen.insert(&t.uri) {
            Some(Why::Twice)
        } else if !t.title.is_empty() && same.iter().any(|d| d.abs_diff(t.duration_ms) < 3000) {
            Some(Why::Alike)
        } else if !t.playable && !local_files::is_local_uri(&t.uri) {
            Some(Why::Silent)
        } else {
            None
        };
        if why != Some(Why::Silent) {
            same.push(t.duration_ms)
        }
        if let Some(why) = why.filter(|_| !uid.is_empty()) {
            // Only what is lost for sure is ticked from the start.
            out.push(Find { uid: uid.clone(), track: t.clone(), why, ticked: why == Why::Twice })
        }
    }
    out
}

impl Desk {
    pub fn open_cleanup(&mut self, ctx: &mut Context, uri: &str, name: &str) {
        self.ensure(&Route::item(uri));
        self.v.cleanup = Some(Cleanup { sheet: Sheet::new(ctx.time), uri: uri.into(), name: name.into(), finds: None });
        ctx.request_repaint()
    }
    pub fn cleanup_dialog(&mut self, ctx: &mut Context) {
        let Some(mut c) = self.v.cleanup.take() else { return };
        let route = Route::item(&c.uri);
        if c.finds.is_none() {
            if let Some(Page::List(l)) = self.pages.get(&route).map(AsRef::as_ref) {
                c.finds = Some(look(l))
            }
        }
        let failed = c.finds.is_none() && self.errors.contains_key(&route);
        let screen = ctx.screen;
        let area = Rect::from_center_size(screen.center(), vec2((screen.width() - 32.).min(600.), (screen.height() - 48.).min(560.)));
        let reduce = self.extra.reduce;
        let mut remove = Vec::new();
        let Cleanup { sheet, name, finds, .. } = &mut c;
        let stays = sheet.show(ctx, "cleanup", reduce, area, |ui| {
            let a = row(ui, 38.);
            mark_heading(ui, a, tr("Clean up"));
            text(ui, sub(a, 4., 0., a.width() - 48., 38.), tr("Clean up"), 20., Weight::Bold, WHITE);
            if icon(ui, "cleanup-close", sub(a, a.width() - 38., 0., 38., 38.), Icon::Close, tr("Close"), false) {
                return true;
            }
            let a = row(ui, 26.);
            text(ui, sub(a, 4., 0., a.width() - 8., 22.), name, 13.5, Weight::Medium, muted_color());
            let Some(finds) = finds else {
                let a = row(ui, 120.);
                center(ui, a, if failed { tr("Couldn’t load this playlist") } else { tr("Loading…") }, 14., Weight::Medium, muted_color());
                return false;
            };
            if finds.is_empty() {
                let a = row(ui, 120.);
                center(ui, a, tr("No doubles, and every song plays."), 15., Weight::Semibold, WHITE);
                return false;
            }
            let height = ui.available_height() - 58.;
            ScrollArea::new().id("cleanup-list").height(height).fade(0., 16.).show(ui, |ui| {
                ui.spacing = 0.;
                for (n, f) in finds.iter_mut().enumerate() {
                    let a = row(ui, LINE);
                    let (r, over) = hit(ui, ("cleanup", n), a, &f.track.title);
                    ui.painter().fill(a.shrink2(vec2(0., 1.)), 12., Color::white(0.03 + 0.05 * over));
                    let box_at = sub(a, 10., 16., 22., 22.);
                    if f.ticked {
                        ui.painter().icon(box_at.center(), 22., Icon::CheckCircle, accent_color())
                    } else {
                        ui.painter().stroke(box_at.shrink(2.), 9., 1.5, Color::white(0.35))
                    }
                    self.cover(ui, sub(a, 44., 7., 40., 40.), &f.track.art, false, Icon::Music);
                    let why = match f.why {
                        Why::Twice => tr("Twice in the list"),
                        Why::Alike => tr("Same song, other release"),
                        Why::Silent => tr("No longer plays"),
                    };
                    let side = (a.width() * 0.34).min(180.);
                    let w = a.width() - 94. - side - 12.;
                    text(ui, sub(a, 94., 7., w, 21.), &f.track.title, 14.5, Weight::Semibold, WHITE);
                    text(ui, sub(a, 94., 28., w, 18.), &f.track.artist_names, 12.5, Weight::Medium, muted_color());
                    right(ui, sub(a, a.width() - side - 10., 0., side, LINE), why, 12.5, Weight::Medium, muted_color());
                    if r.clicked() {
                        f.ticked ^= true
                    }
                }
            });
            ui.space(12.);
            let a = row(ui, 40.);
            let ticked = finds.iter().filter(|f| f.ticked).count();
            let label = tf("Remove from playlist: {n}", &[("n", &ticked.to_string())]);
            let w = button_width(ui, &label, 14., 36., 0.).min(a.width());
            if ticked > 0 && button(ui, "cleanup-go", sub(a, a.width() - w, 0., w, 38.), &label, None, 14., Tone::Main, true) {
                remove = finds.iter().filter(|f| f.ticked).map(|f| f.uid.clone()).collect();
                return true;
            }
            false
        });
        if !remove.is_empty() {
            self.change(ctx, changes::Change::RemoveAll(c.uri.clone(), remove))
        }
        if stays {
            self.v.cleanup = Some(c)
        }
    }
}

#[test]
fn doubles_and_silent_songs_are_found() {
    let track = |uri: &str, title: &str, ms, playable| Track { uri: uri.into(), title: title.into(), artist_names: "Vera Lund, Oda".into(), duration_ms: ms, playable, ..Default::default() };
    let mut l = PlaylistPage {
        tracks: vec![track("a", "Water", 200_000, true), track("b", "water ", 201_000, true), track("a", "Water", 200_000, true), track("c", "Water", 320_000, true), track("d", "Gone", 1000, false)],
        uids: ["1", "2", "3", "4", "5"].map(String::from).to_vec(),
        ..Default::default()
    };
    let found: Vec<_> = look(&l).into_iter().map(|f| (f.uid, f.why, f.ticked)).collect();
    assert_eq!(found, [("2".into(), Why::Alike, false), ("3".into(), Why::Twice, true), ("5".into(), Why::Silent, false)]);
    l.uids.pop();
    assert!(look(&l).is_empty(), "nothing goes when it is not sure which one");
}
