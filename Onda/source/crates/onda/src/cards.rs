//! Pictures to share: lines of a song, or what was heard. The dialog shows the very drawing that is
//! saved, only smaller.
use super::*;
use rust_glass::headless::Headless;
use std::collections::BTreeSet;

/// Width of the finished picture. All measures of a card are in its pixels.
const WIDE: f32 = 1080.;
const TALL: f32 = 1350.;
/// More lines than this are too small to read on a phone.
const MOST: usize = 6;
const PAPER: Color = Color::hex(0xefe6d6);
const PRINT: Color = Color::hex(0x1c1a26);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Look {
    #[default]
    Glow,
    Glass,
    Paper,
}
const LOOKS: [(Look, &str); 3] = [(Look::Glow, "Glow"), (Look::Glass, "Glass"), (Look::Paper, "Paper")];

#[derive(Clone, Debug)]
pub enum Face {
    Lines(Look, Vec<String>),
    /// The time, a line below it, and the songs with their artists.
    Stats { range: String, time: String, line: String, songs: Vec<(String, String)>, artists: String },
}
#[derive(Clone, Debug)]
pub struct Card {
    pub face: Face,
    pub title: String,
    pub artist: String,
    pub square: bool,
    pub tones: [Color; 4],
}
impl Card {
    pub fn size(&self) -> Vec2 {
        vec2(WIDE, if self.square { WIDE } else { TALL })
    }
}
/// What a card needs from the graphics card.
struct Pictures {
    cover: Option<(ImageId, f32)>,
    /// A small and very soft copy of it.
    soft: Option<ImageId>,
    glow: ImageId,
}

/// `words` as large as they fit into `room`.
fn fitted_words(ui: &mut Ui, words: &str, room: Vec2, sizes: [f32; 2], style: impl Fn(f32) -> TextStyle) -> std::rc::Rc<rust_glass::text::TextLayout> {
    let mut part = 1.;
    loop {
        let size = sizes[0] + (sizes[1] - sizes[0]) * part;
        let l = ui.layout_text(words, &style(size).wrap(room.x));
        if l.size.y <= room.y || part <= 0. {
            return l;
        }
        part -= 0.1
    }
}
/// Draws the card into `a`, which has its proportions.
fn paint(ui: &mut Ui, a: Rect, corner: f32, card: &Card, pictures: &Pictures) {
    let k = a.width() / WIDE;
    let (w, h) = (a.width(), a.height());
    let mask = ui.painter().add_mask(a, corner, false, Default::default());
    let old = std::mem::replace(&mut ui.mask, mask);
    let at = |x: f32, y: f32, w: f32, h: f32| rect(a.left() + x * k, a.top() + y * k, w * k, h * k);
    let whole = h / k;
    let dark = |c: Color, value: f32| {
        let (hue, sat, _) = c.to_hsv();
        Color::from_hsv(hue, sat.min(0.8), value)
    };
    let lights = |ui: &mut Ui| {
        let [base, one, two, _] = card.tones;
        let mut p = ui.painter();
        p.gradient(a, 0., dark(base, 0.3), dark(base, 0.15), vec2(0.3, 1.));
        for (c, x, y, size) in [(one, 0.05, 1., 1.7), (two, 1., 0.04, 1.75)] {
            // White text has to stay readable on it.
            let (hue, sat, value) = c.to_hsv();
            let c = Color::from_hsv(hue, sat.max(0.35), value.clamp(0.45, 0.72));
            p.image(Rect::from_center_size(a.min + vec2(w * x, h * y), Vec2::splat(w * size)), 0., pictures.glow, UV, c.fade(0.9))
        }
    };
    let cover = |ui: &mut Ui, b: Rect, corner: f32| {
        let mut p = ui.painter();
        match pictures.cover {
            Some((id, aspect)) => p.image(b, corner, id, fill_uv(aspect, b), Color::WHITE),
            None => {
                p.fill(b, corner, Color::white(0.12));
                p.icon(b.center(), b.height() * 0.4, Icon::Music, Color::white(0.8))
            }
        }
    };
    // The song and who made it, next to a small cover.
    let foot = |ui: &mut Ui, x: f32, y: f32, room: f32, color: Color, small: bool| {
        let from = if small {
            cover(ui, at(x, y, 116., 116.), 20. * k);
            x + 144.
        } else {
            x
        };
        text(ui, at(from, y + 10., room - (from - x), 52.), &card.title, 38. * k, Weight::Bold, color);
        text(ui, at(from, y + 62., room - (from - x), 44.), &card.artist, 31. * k, Weight::Medium, color.fade(0.78))
    };
    match &card.face {
        Face::Lines(Look::Glow, lines) => {
            lights(ui);
            let l = fitted_words(ui, &lines.join("\n"), vec2(916., whole - 420.) * k, [40. * k, 88. * k], |s| TextStyle::new(s).weight(Weight::Bold).leading(1.04));
            let y = a.top() + (whole - 210.) * k * 0.5 - l.size.y * 0.5 + 10. * k;
            ui.painter().text(vec2(a.left() + 82. * k, y), &l, Color::WHITE);
            foot(ui, 82., whole - 198., 916., Color::WHITE, true)
        }
        Face::Lines(Look::Glass, lines) => {
            match pictures.soft {
                Some(id) => ui.painter().image(a, 0., id, fill_uv(1., a), Color::gray(0.92)),
                None => lights(ui),
            }
            let room = vec2(792., whole - 144. - 72. - 72. - 180.) * k;
            // One size for all of them. The one in the middle is the one that is sung.
            let all = lines.join("\n");
            let mut size = 72.;
            let style = |size: f32| TextStyle::new(size * k).weight(Weight::Bold).wrap(room.x);
            while size > 36. && ui.layout_text(&all, &style(size)).size.y > room.y {
                size -= 4.
            }
            let laid: Vec<_> = lines.iter().map(|l| ui.layout_text(l, &style(size))).collect();
            let gap = 8. * k;
            let tall = laid.iter().map(|l| l.size.y + gap).sum::<f32>() - gap;
            let box_h = tall / k + 72. + 60. + 116. + 64.;
            let b = at(72., (whole - box_h) * 0.5, 936., box_h);
            let mut p = ui.painter();
            p.shadow(b, 56. * k, 40. * k, Color::black(0.35));
            p.fill(b, 56. * k, Color::hex(0x14101c).fade(0.62));
            p.stroke(b, 56. * k, 2. * k, Color::white(0.2));
            let mut y = b.top() + 72. * k;
            for (n, l) in laid.iter().enumerate() {
                let sung = lines.len() < 3 || n == lines.len() / 2;
                p.text(vec2(b.left() + 72. * k, y), l, Color::white(if sung { 1. } else { 0.55 }));
                y += l.size.y + gap
            }
            drop(p);
            foot(ui, 144., (b.bottom() - a.top()) / k - 64. - 116., 792., Color::WHITE, true)
        }
        Face::Lines(Look::Paper, lines) => {
            ui.painter().fill(a, 0., PAPER);
            let top = whole * 0.44;
            cover(ui, Rect { max: vec2(a.right(), a.top() + top * k), ..a }, 0.);
            let words = format!("“{}”", lines.join("\n"));
            let room = vec2(916., whole - top - 64. - 190.) * k;
            let l = fitted_words(ui, &words, room, [32. * k, 74. * k], |s| TextStyle::new(s).weight(Weight::Semibold).serif().leading(1.02));
            ui.painter().text(vec2(a.left() + 82. * k, a.top() + (top + 56.) * k + (room.y - l.size.y).max(0.) * 0.4), &l, PRINT);
            foot(ui, 82., whole - 160., 740., PRINT, false);
            right(ui, at(840., whole - 118., 158., 40.), "Onda", 30. * k, Weight::Bold, PRINT.fade(0.7))
        }
        Face::Stats { range, time, line, songs, artists } => {
            lights(ui);
            let faint = Color::white(0.75);
            text(ui, at(82., 76., 700., 50.), tr("Your listening"), 38. * k, Weight::Bold, Color::WHITE);
            right(ui, at(700., 76., 298., 50.), range, 34. * k, Weight::Semibold, faint);
            let l = fitted_words(ui, time, vec2(916., 150.) * k, [60. * k, 128. * k], |s| TextStyle::new(s).weight(Weight::Bold));
            ui.painter().text(vec2(a.left() + 82. * k, a.top() + 142. * k), &l, Color::WHITE);
            text(ui, at(82., 306., 916., 46.), line, 32. * k, Weight::Medium, faint);
            // The square has less room between the lines.
            let (from, step) = if card.square { (392., 92.) } else { (430., 116.) };
            for (n, (title, artist)) in songs.iter().enumerate() {
                let y = from + n as f32 * step;
                text(ui, at(82., y, 70., 80.), &(n + 1).to_string(), 44. * k, Weight::Bold, faint);
                text(ui, at(160., y - 4., 838., 50.), title, 38. * k, Weight::Bold, Color::WHITE);
                text(ui, at(160., y + 42., 838., 40.), artist, 29. * k, Weight::Medium, faint)
            }
            text(ui, at(82., whole - 208., 916., 40.), if artists.is_empty() { "" } else { tr("Top artists") }, 29. * k, Weight::Medium, faint);
            text(ui, at(82., whole - 166., 916., 50.), artists, 35. * k, Weight::Bold, Color::WHITE);
            right(ui, at(700., whole - 92., 298., 44.), "Onda", 32. * k, Weight::Bold, faint)
        }
    }
    ui.mask = old
}

/// Draws a card at its full size, without the window. Takes a moment, so not where frames are drawn.
pub struct Shot {
    card: Card,
    pictures: Pictures,
}
impl App for Shot {
    fn update(&mut self, ctx: &mut Context, _: &rust_glass::app::FrameInfo) {
        let (layer, screen) = (ctx.layer(Id::new("card"), Order::Background), ctx.screen);
        paint(&mut Ui::new(ctx, layer, Id::new("card"), screen), screen, 0., &self.card, &self.pictures)
    }
}
impl Shot {
    pub fn glow(&self) -> ImageId {
        self.pictures.glow
    }
}
/// Where a card is drawn at its full size, and the card.
pub fn studio(card: Card, cover: Option<Vec<u8>>) -> Result<(Headless, Shot), String> {
    let size = card.size();
    let (w, h) = (size.x as u32, size.y as u32);
    let mut host = Headless::new(w, h, 1.)?;
    fonts(&mut host.ctx);
    let cover = cover.and_then(|b| image::load_from_memory(&b).ok());
    let soft = cover.as_ref().map(|c| host.ctx.add_image(80, 80, c.thumbnail_exact(80, 80).blur(3.2).to_rgba8().into_raw()));
    let cover = cover.map(|c| {
        let c = c.into_rgba8();
        let (w, h) = c.dimensions();
        (host.ctx.add_image(w, h, c.into_raw()), w as f32 / h.max(1) as f32)
    });
    let glow = glow(&mut host.ctx);
    Ok((host, Shot { card, pictures: Pictures { cover, soft, glow } }))
}
pub fn render(card: Card, cover: Option<Vec<u8>>) -> Result<image::RgbaImage, String> {
    let size = card.size();
    let (mut host, mut shot) = studio(card, cover)?;
    // Letters and pictures are there from the second frame on at the latest.
    for _ in 0..3 {
        host.step(&mut shot, 1. / 60., &[])
    }
    let mut pixels = host.pixels();
    pixels.chunks_exact_mut(4).for_each(|p| p[3] = 255);
    image::RgbaImage::from_raw(size.x as u32, size.y as u32, pixels).ok_or_else(|| "no picture".into())
}
/// Puts a picture on the clipboard.
pub fn copy(picture: image::RgbaImage) -> Result<(), String> {
    // On Linux a program has to keep what it copied for the others to fetch it.
    static KEPT: std::sync::Mutex<Option<arboard::Clipboard>> = std::sync::Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if kept.is_none() {
        *kept = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?)
    }
    let (width, height) = (picture.width() as usize, picture.height() as usize);
    let data = arboard::ImageData { width, height, bytes: picture.into_raw().into() };
    kept.as_mut().ok_or("no clipboard")?.set_image(data).map_err(|e| e.to_string())
}
/// A file name every system takes.
fn file_name(title: &str) -> String {
    let safe: String = title.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).take(60).collect();
    let safe = safe.split_whitespace().collect::<Vec<_>>().join(" ");
    let safe = safe.trim_matches(['.', ' ']);
    format!("Onda - {}", if safe.is_empty() { "card" } else { safe })
}
/// Saves it with the listener's pictures, next to those that are there.
pub fn keep(picture: &image::RgbaImage, title: &str) -> Result<PathBuf, String> {
    let path = place(title, "png")?;
    picture.save(&path).map_err(|e| e.to_string())?;
    Ok(path)
}
/// A name that is still free there.
pub fn place(title: &str, kind: &str) -> Result<PathBuf, String> {
    // Tests do not touch the pictures of the one who runs them.
    let pictures = if cfg!(test) { Some(std::env::var_os("LAB_OUT").map_or_else(std::env::temp_dir, PathBuf::from)) } else { native::pictures_dir() };
    let dir = pictures.ok_or("no folder for pictures")?.join("Onda");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = file_name(title);
    let path = (1..1000)
        .map(|n| dir.join(if n == 1 { format!("{name}.{kind}") } else { format!("{name} ({n}).{kind}") }))
        .find(|p| !p.exists())
        .ok_or("too many files")?;
    Ok(path)
}

/// What a card became.
pub enum Done {
    Copied,
    Kept(PathBuf),
    Filmed(PathBuf),
}
pub struct Dialog {
    /// Of the song, or of the statistics.
    card: Card,
    art: ImageSet,
    lines: Vec<String>,
    picked: BTreeSet<usize>,
    /// Where the list starts.
    first: usize,
    busy: bool,
    kept: Option<PathBuf>,
    /// For a video of the lines, if it is known when they are sung.
    film: Option<(film::Film, Vec<usize>)>,
    filming: bool,
    filmed: Option<PathBuf>,
    opened: f64,
    pub closing: Option<f64>,
}

impl Desk {
    pub fn card_tones(&self, art: &ImageSet, color: Option<u32>) -> [Color; 4] {
        self.art.tones_of(art).unwrap_or_else(|| living::relatives(glow_color(color.unwrap_or(0x7048e8))))
    }
    pub fn open_lyric_card(&mut self, ctx: &mut Context, song: &Track, l: &lyrics::Lyrics, ms: u64) {
        let sung = playback::active_line(l, ms).unwrap_or(0);
        let synced = cfg!(windows) && l.sync_type != "UNSYNCED";
        let words = |s: &str| s.chars().any(char::is_alphanumeric);
        let first = l.lines[..sung.min(l.lines.len())].iter().filter(|l| words(&l.words)).count();
        let lines: Vec<String> = l.lines.iter().filter(|l| words(&l.words)).map(|l| l.words.trim().to_owned()).collect();
        if lines.is_empty() {
            return;
        }
        let first = first.min(lines.len() - 1);
        let picked = (first..lines.len().min(first + 2)).collect();
        let look = self.v.card_look;
        let card = Card {
            face: Face::Lines(look, Vec::new()),
            title: item_title(&song.uri, &song.title).into(),
            artist: song.artist_names.clone(),
            square: self.v.card_square,
            tones: self.card_tones(&song.art, song.color),
        };
        let [accent, other] = self.visualizer_colors();
        let film = synced.then(|| {
            let film = film::Film {
                lyrics: Arc::new(l.clone()),
                duration: song.duration_ms,
                lines: (0, 0),
                look: self.extra.lyric_look,
                line: self.extra.lyric_mode == LyricMode::Line,
                accent: self.extra.lyric_look.color.map_or(accent, Color::hex),
                other,
                done: Default::default(),
            };
            (film, (0..l.lines.len()).filter(|n| words(&l.lines[*n].words)).collect())
        });
        self.open_card(ctx, Dialog { card, art: song.art.clone(), lines, picked, first, busy: false, kept: None, film, filming: false, filmed: None, opened: 0., closing: None })
    }
    pub fn open_stats_card(&mut self, ctx: &mut Context, s: &listening::Sums) {
        let art = listening::picture(s.top_songs.first().map_or("", |t| &t.art));
        let face = Face::Stats {
            range: tr(listening::RANGES[self.listening.range].0).into(),
            time: listening::length(s.ms),
            line: tf("Plays: {plays} · Songs: {songs} · Artists: {artists}", &[("plays", &s.plays.to_string()), ("songs", &s.songs.to_string()), ("artists", &s.artists.to_string())]),
            songs: s.top_songs.iter().map(|t| (t.name.clone(), t.by.clone())).collect(),
            artists: s.top_artists.iter().take(3).map(|t| t.name.as_str()).collect::<Vec<_>>().join(", "),
        };
        let card = Card { face, title: tr("Your listening").into(), artist: String::new(), square: self.v.card_square, tones: self.card_tones(&art, None) };
        self.open_card(ctx, Dialog { card, art, lines: Vec::new(), picked: BTreeSet::new(), first: 0, busy: false, kept: None, film: None, filming: false, filmed: None, opened: 0., closing: None })
    }
    fn open_card(&mut self, ctx: &mut Context, dialog: Dialog) {
        self.v.card = Some(Dialog { opened: ctx.time, ..dialog });
        ctx.request_repaint()
    }
    pub fn card_done(&mut self, ctx: &mut Context, done: Result<Done, String>) {
        if let Some(d) = &mut self.v.card {
            d.busy = false;
            d.filming = false;
            if let Ok(Done::Filmed(path)) = &done {
                d.filmed = Some(path.clone())
            }
            if let Ok(Done::Kept(path)) = &done {
                d.kept = Some(path.clone())
            }
        }
        match done {
            Ok(Done::Copied) => ctx.toast(Some(Icon::Check), tr("Picture copied")),
            Ok(Done::Kept(_) | Done::Filmed(_)) => ctx.toast(Some(Icon::Check), tr("Saved in your pictures, in the folder Onda")),
            Err(e) => {
                eprintln!("card: {e}");
                ctx.toast(Some(Icon::Warning), tr("Couldn't make the picture"))
            }
        }
        ctx.request_repaint()
    }
    pub fn card_dialog(&mut self, ctx: &mut Context) {
        let Some(mut d) = self.v.card.take() else { return };
        let (now, reduce) = (ctx.time, self.extra.reduce);
        let t = match d.closing {
            Some(_) if reduce => 0.,
            None if reduce => 1.,
            Some(at) => (1. - stage::phase(now, at, 0.2)).clamp(0., 1.),
            None => stage::phase(now, d.opened, 0.24),
        };
        if d.closing.is_some() && t <= 0.001 {
            return;
        }
        if t < 1. {
            ctx.request_repaint()
        }
        let screen = ctx.screen;
        let area = Rect::from_center_size(screen.center(), vec2((screen.width() - 48.).min(if d.lines.is_empty() { 680. } else { 780. }), (screen.height() - 48.).min(600.)));
        let block = ctx.layer(Id::new("card-scrim"), Order::Modal);
        ctx.interact(Id::new("card-block"), screen, screen, block, Sense::Click);
        let mut p = ctx.painter(block, screen);
        if !reduce && t > 0.01 {
            p.blur(screen, 0., 16. * t)
        }
        p.fill(screen, 0., Color::black(0.44 * t));
        drop(p);
        let mut close = d.closing.is_none() && ctx.pressed_outside(area) || ctx.input.take_key(Key::Escape);
        ctx.clear_focus_list();
        Panel::new(("card-dialog", d.opened.to_bits()), quick::swell(area, t, d.closing.is_none())).presence(t).order(Order::Popup).padding(22.).corner(30.).show(ctx, |ui| {
            ui.opacity = t;
            ui.spacing = 0.;
            close |= self.card_rows(ui, &mut d)
        });
        if close && d.closing.is_none() {
            d.closing = Some(now)
        }
        self.v.card = Some(d)
    }
    fn card_rows(&mut self, ui: &mut Ui, d: &mut Dialog) -> bool {
        let lyrics = !d.lines.is_empty();
        let head = row(ui, 38.);
        let title = if lyrics { tr("Lyric card") } else { tr("Share your listening") };
        mark_heading(ui, head, title);
        text(ui, sub(head, 0., 0., head.width() - 48., 38.), title, 22., Weight::Bold, WHITE);
        let close = icon(ui, "card-close", sub(head, head.width() - 38., 0., 38., 38.), Icon::Close, tr("Close"), false);
        ui.space(14.);
        let a = ui.available();
        // What was changed makes another picture than the one that was saved.
        let mut changed = false;
        if let Face::Lines(_, lines) = &mut d.card.face {
            *lines = d.picked.iter().filter_map(|n| d.lines.get(*n).cloned()).collect()
        }

        // The card, as large as it fits beside the choices.
        let size = d.card.size();
        let k = (a.width() * if lyrics { 0.47 } else { 0.54 } / size.x).min(a.height() / TALL);
        let shown = Rect::from_center_size(vec2(a.left() + WIDE * k * 0.5, a.center().y), size * k);
        let found = self.art.picture(ui.ctx, &self.jobs, &d.art, WIDE * k, self.extra.artwork);
        let soft = self.art.soft_of(&d.art);
        if let Some(tones) = self.art.tones_of(&d.art) {
            d.card.tones = tones
        }
        let glow = *self.v.card_glow.get_or_insert_with(|| glow(ui.ctx));
        ui.painter().shadow(shown, 18., 18., Color::black(0.35));
        paint(ui, shown, 18., &d.card, &Pictures { cover: found.map(|f| (f.0, f.2)), soft, glow });

        let b = Rect { min: vec2(a.left() + WIDE * k + 22., a.top()), ..a };
        let mut y = 0.;
        let mut line = |ui: &mut Ui, key: &'static str, labels: &[&'static str], on: usize| {
            let widths: Vec<f32> = labels.iter().map(|l| button_width(ui, tr(l), 13., 26., 0.)).collect();
            let at = flow(&widths, 6., b.width());
            let mut picked = None;
            for (n, l) in labels.iter().enumerate() {
                if chip(ui, (key, n), sub(b, at[n].0, y + at[n].1 as f32 * 36., widths[n], 30.), tr(l), 13., n == on) && n != on {
                    picked = Some(n)
                }
            }
            y += 36. * (at.last().map_or(0, |p| p.1) + 1) as f32 + 4.;
            picked
        };
        if let Face::Lines(look, _) = &mut d.card.face {
            let on = LOOKS.iter().position(|l| l.0 == *look).unwrap_or(0);
            if let Some(n) = line(ui, "look", &LOOKS.map(|l| l.1), on) {
                *look = LOOKS[n].0;
                self.v.card_look = LOOKS[n].0;
                changed = true
            }
        }
        if let Some(n) = line(ui, "shape", &["Tall", "Square"], d.card.square as usize) {
            d.card.square = n == 1;
            self.v.card_square = n == 1;
            changed = true
        }
        let foot = if d.film.is_some() { 94. } else { 48. };
        if lyrics {
            text(ui, sub(b, 0., y + 4., b.width(), 24.), &tf("Lines: {n} of {most}", &[("n", &d.picked.len().to_string()), ("most", &MOST.to_string())]), 13., Weight::Medium, muted_color());
            y += 32.;
            let list = Rect { min: vec2(b.left() - 6., b.top() + y), max: vec2(b.right(), b.bottom() - foot - 6.) };
            const LINE: f32 = 32.;
            ui.in_rect("card-lines", list, |ui| {
                // The line that is sung is the one that is wanted most.
                let id = ui.make_id("began");
                if ui.ctx.try_get::<f64>(id) != Some(d.opened) {
                    ui.ctx.set(id, d.opened);
                    let from = (d.first as f32 * LINE - 34.).clamp(0., (d.lines.len() as f32 * LINE - list.height()).max(0.));
                    rust_glass::widgets::scroll::restore_scroll_offset(ui, "card-list", vec2(0., from))
                }
                ScrollArea::new().id("card-list").height(list.height()).fade(8., 16.).show(ui, |ui| {
                    ui.spacing = 0.;
                    for (n, words) in d.lines.iter().enumerate() {
                        let a = row(ui, LINE);
                        if !a.intersects(&ui.clip) {
                            continue;
                        }
                        let on = d.picked.contains(&n);
                        let (r, h) = hit(ui, ("line", n), a, words);
                        let t = ui.ctx.animate_bool(r.id.with("on"), on, Tuning::SNAP).clamp(0., 1.);
                        let mut p = ui.painter();
                        p.fill(a.shrink2(vec2(0., 1.)), 10., Color::white(0.07 * h).lerp(accent_color().fade(0.22), t));
                        if t > 0.01 {
                            p.icon(vec2(a.right() - 18., a.center().y), 15., Icon::Check, accent_color().fade(t))
                        }
                        drop(p);
                        text(ui, sub(a, 10., 0., a.width() - 42., LINE), words, 13.5, Weight::Medium, muted_color().lerp(WHITE, h.max(t)));
                        if r.clicked() {
                            if on && d.picked.len() > 1 {
                                d.picked.remove(&n);
                                changed = true
                            } else if !on && d.picked.len() < MOST {
                                d.picked.insert(n);
                                changed = true
                            } else if !on {
                                ui.ctx.toast(Some(Icon::Info), tr("A card has room for six lines"))
                            }
                        }
                    }
                })
            })
        }
        if changed {
            (d.kept, d.filmed) = (None, None)
        }
        let c = sub(b, 0., b.height() - 84., b.width(), 38.);
        if let Some((film, index)) = &mut d.film {
            if d.filming {
                ui.ctx.request_repaint_after(Duration::from_millis(200))
            }
            let label = if d.filming {
                tf("Making the video: {n}%", &[("n", &film.done.load(std::sync::atomic::Ordering::Relaxed).to_string())])
            } else if d.filmed.is_some() {
                tr("Show video in folder").into()
            } else {
                tr("Save as video, without sound").to_owned()
            };
            if button(ui, "card-film", c, &label, Some(Icon::Play), 13.5, ui_kit::Tone::Main, false) && !d.busy {
                let ends = d.picked.first().zip(d.picked.last()).and_then(|(a, b)| Some((*index.get(*a)?, *index.get(*b)?)));
                if let Some(path) = d.filmed.clone() {
                    self.jobs.aside(move || css::show_folder(&path))
                } else if let Some(lines) = ends {
                    film.lines = lines;
                    film.done.store(0, std::sync::atomic::Ordering::Relaxed);
                    (d.busy, d.filming) = (true, true);
                    let card = Card { face: Face::Lines(Look::Glow, Vec::new()), ..d.card.clone() };
                    self.jobs.film(film.clone(), card, &d.art)
                }
            }
        }
        let c = sub(b, 0., b.height() - 38., b.width(), 38.);
        let w = (c.width() - 8.) * 0.5;
        let busy = d.busy;
        if button(ui, "card-copy", sub(c, 0., 0., w, 38.), tr("Copy picture"), None, 13.5, ui_kit::Tone::Main, false) && !busy {
            d.busy = true;
            self.jobs.card(d.card.clone(), &d.art, true)
        }
        let label = if busy && !d.filming { tr("One moment…") } else if d.kept.is_some() { tr("Show in folder") } else { tr("Save picture") };
        if button(ui, "card-save", sub(c, w + 8., 0., w, 38.), label, None, 13.5, ui_kit::Tone::Main, true) && !busy {
            if let Some(path) = d.kept.clone() {
                self.jobs.aside(move || css::show_folder(&path))
            } else {
                d.busy = true;
                self.jobs.card(d.card.clone(), &d.art, false)
            }
        }
        close
    }
}

#[test]
fn names_of_files_are_safe() {
    assert_eq!(file_name("AC/DC: Live?  <3"), "Onda - AC DC Live 3");
    assert_eq!(file_name("..."), "Onda - card");
    assert_eq!(file_name("Süß 夜"), "Onda - Süß 夜");
}
