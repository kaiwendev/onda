//! The lyric quiz: a word of the next line is missing, and has to be found before it is sung.
use super::*;
use rust_glass::paint::{Lit, Sung};
use std::hash::{Hash, Hasher};

/// A line has to be this far away, in milliseconds, so that there is time to read it.
const READ: u64 = 1600;

#[derive(Default)]
pub struct Quiz {
    song: String,
    /// The line that is asked for now.
    line: Option<usize>,
    /// First and last byte of the word that is missing, and when it is sung.
    word: (usize, usize),
    sung: u64,
    choices: Vec<String>,
    picked: Option<(usize, f64)>,
    asked_at: f64,
    /// Whether the answer is counted.
    done: bool,
    pub right: u32,
    pub total: u32,
    pub streak: u32,
    tried: HashSet<String>,
}
fn number(seed: impl Hash) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    seed.hash(&mut h);
    h.finish()
}
/// The words of a line that are worth asking for.
fn words(line: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut from = None;
    for (at, c) in line.char_indices().chain([(line.len(), ' ')]) {
        let in_word = c.is_alphanumeric() || matches!(c, '\'' | '’') && from.is_some();
        match (in_word, from) {
            (true, None) => from = Some(at),
            (false, Some(start)) => {
                let end = start + line[start..at].trim_end_matches(['\'', '’']).len();
                if line[start..end].chars().count() >= 4 {
                    out.push((start, end))
                }
                from = None
            }
            _ => (),
        }
    }
    out
}
/// The word to hide in a line and four words to choose from, the right one among them.
fn ask(lines: &[&str], n: usize, seed: u64) -> Option<((usize, usize), Vec<String>)> {
    let all = words(lines[n]);
    let gap = *all.get(number((seed, n)) as usize % all.len().max(1))?;
    let right = lines[n][gap.0..gap.1].to_lowercase();
    let mut others: Vec<String> = lines.iter().flat_map(|l| words(l).into_iter().map(|w| l[w.0..w.1].to_lowercase())).collect();
    others.sort();
    others.dedup();
    // Others of this line would fit as well, or be seen there.
    let here: Vec<String> = all.iter().map(|w| lines[n][w.0..w.1].to_lowercase()).collect();
    others.retain(|w| !here.contains(w));
    let long = right.chars().count();
    others.sort_by_key(|w| (w.chars().count().abs_diff(long) / 2, number((seed, n, w))));
    others.truncate(3);
    if others.len() < 3 {
        return None;
    }
    others.insert(number((seed, n, "place")) as usize % 4, right);
    Some((gap, others))
}

impl Desk {
    pub fn toggle_quiz(&mut self) {
        self.v.quiz = match self.v.quiz.take() {
            Some(_) => None,
            None => Some(Quiz::default()),
        }
    }
    pub fn quiz_page(&mut self, ui: &mut Ui, b: Rect, song: &Track, l: &lyrics::Lyrics, now: u64, playing: bool) {
        let Some(mut q) = self.v.quiz.take() else { return };
        if q.song != song.uri {
            q.song = song.uri.clone();
            (q.line, q.picked, q.done) = (None, None, false);
            q.tried.clear()
        }
        let time = ui.ctx.time;
        let rows = sung::rows(l, song.duration_ms);
        let lines: Vec<&str> = l.lines.iter().map(|l| l.words.as_str()).collect();
        // Someone went back or far ahead.
        if q.line.is_some_and(|n| l.lines.get(n).is_none_or(|x| x.start_ms > now + 30_000)) {
            q.line = None
        }
        let over = q.line.is_none_or(|n| rows.iter().find(|r| r.line == Some(n)).is_none_or(|r| now >= r.until.max(q.sung + 700)));
        if over {
            q.line = None;
            let seed = number(&song.uri);
            for r in rows.iter().filter(|r| r.from > now + READ) {
                let Some(n) = r.line else { continue };
                // What is sung again and again is asked for once.
                if q.tried.contains(&lines[n].to_lowercase()) {
                    continue;
                }
                let Some((word, choices)) = ask(&lines, n, seed) else { continue };
                q.sung = r.words.iter().find(|w| w.start < word.1 && w.end > word.0).map_or(r.from, |w| w.from);
                q.tried.insert(lines[n].to_lowercase());
                (q.line, q.word, q.choices) = (Some(n), word, choices);
                (q.picked, q.done, q.asked_at) = (None, false, time);
                break;
            }
        }
        if playing {
            ui.ctx.request_repaint_after(Duration::from_millis(if self.eco() || self.extra.reduce { 50 } else { 16 }))
        }
        // Beside the controls of a small window there is only room for the line and the words.
        let low = b.height() < 220.;
        let score = tf("Right: {right} of {total}", &[("right", &q.right.to_string()), ("total", &q.total.to_string())]);
        let a = sub(b, 8., 4., b.width() - 16., 30.);
        if !low {
            text(ui, a, &score, 15., Weight::Bold, WHITE)
        }
        if q.streak > 1 && !low {
            right(ui, a, &tf("{n} in a row", &[("n", &q.streak.to_string())]), 15., Weight::Bold, self.visualizer_colors()[0].lerp(WHITE, 0.4))
        }
        let Some(n) = q.line else {
            let words = if q.total == 0 { tr("This song has no more words to guess.") } else { tr("That was the last one.") };
            center(ui, b, words, 20., Weight::Bold, WHITE);
            self.v.quiz = Some(q);
            return;
        };
        let line = lines[n];
        let right_word = line[q.word.0..q.word.1].to_lowercase();
        let known = q.picked.is_some() || now >= q.sung;
        let won = q.picked.is_some_and(|p| q.choices[p.0] == right_word);
        if known && !q.done {
            q.done = true;
            q.total += 1;
            q.right += won as u32;
            q.streak = if won { q.streak + 1 } else { 0 }
        }
        let (good, bad) = (Color::hex(0x5ee08a), Color::hex(0xff6b6b));
        let still = self.extra.reduce;
        let since = q.picked.map_or(9., |p| (time - p.1) as f32);
        if since < 0.6 {
            ui.ctx.request_repaint()
        }
        let comes = if still { 1. } else { ((time - q.asked_at) / 0.35).clamp(0., 1.) as f32 };
        let comes = 1. - (1. - comes).powi(3);
        if comes < 1. {
            ui.ctx.request_repaint()
        }
        let tight = b.height() < 330.;
        let (tall, gap) = if low { (30., 6.) } else if tight { (38., 8.) } else { (50., 12.) };
        let four = low || b.width() > 760.;
        let table = if four { tall } else { tall * 2. + gap };
        let foot = sub(b, 0., b.height() - table - if low { 2. } else { 14. }, b.width(), table);
        let top = if low { rect(b.left(), b.top(), b.width(), foot.top() - b.top()) } else { rect(b.left(), b.top() + 36., b.width(), foot.top() - b.top() - 60.) };
        // The line before, for the thread.
        if let Some(before) = rows.iter().filter_map(|r| r.line).take_while(|i| *i != n).last().filter(|_| top.height() > 120.) {
            center(ui, sub(top, 20., 0., top.width() - 40., 30.), lines[before], 17., Weight::Semibold, Color::white(0.45))
        }
        let size = (b.width() * 0.05).clamp(22., 46.);
        let mut style = TextStyle::new(size).weight(Weight::Bold).wrap(top.width() - 32.).align(TextAlign::Center);
        let mut laid = ui.layout_text(line, &style);
        let room = top.height() - if low { 8. } else { 30. };
        if laid.size.y > room {
            style.size = (size * (room / laid.size.y).sqrt()).max(16.);
            laid = ui.layout_text(line, &style)
        }
        let shift = if since < 0.45 && !won && !still { (since * 46.).sin() * 9. * (1. - since / 0.45) } else { 0. };
        let at = top.center() - laid.size * 0.5 + vec2(shift, if low { 0. } else { 14. } + (1. - comes) * 26.);
        let was = ui.opacity;
        ui.opacity *= comes;
        let (from, to) = q.word;
        let part = |inside: bool| move |byte: usize| Sung { lit: Lit::Part(((from..to).contains(&byte) == inside) as u8 as f32), ..Default::default() };
        ui.painter().text_sung(at, &laid, [WHITE.fade(0.), WHITE], 1., top.center(), part(false));
        if let Some((x0, x1)) = laid.span(from, to) {
            let (_, y, h) = laid.caret(from);
            let hole = rect(at.x + x0 - 5., at.y + y, x1 - x0 + 10., h);
            let color = if !known { WHITE } else if won { good } else { bad };
            let mut p = ui.painter();
            p.fill(hole, 10., color.fade(if known { 0.16 } else { 0.12 }));
            p.stroke(hole, 10., 1.5, color.fade(0.6));
            if known {
                let grow = if won && !still && since < 0.5 { 1. + 0.12 * (since / 0.5 * std::f32::consts::PI).sin() } else { 1. };
                p.text_sung(at, &laid, [WHITE.fade(0.), color.lerp(WHITE, 0.25)], grow, hole.center(), part(true))
            }
        }
        // How long there is.
        let left = if known { 0. } else { (q.sung.saturating_sub(now) as f32 / 8000.).min(1.) };
        let bar = Rect::from_center_size(vec2(b.center().x, foot.top() - 14.), vec2((b.width() * 0.5).min(360.), 4.));
        if !low {
            let mut p = ui.painter();
            p.fill(bar, 2., Color::white(0.12));
            p.fill(sub(bar, 0., 0., bar.width() * left, 4.), 2., if left < 0.2 { bad } else { WHITE })
        }
        let wide = ((foot.width() - 32.) / if four { 4. } else { 2. } - gap).min(320.).max(40.);
        let columns = if four { 4 } else { 2 };
        let start = b.center().x - (wide * columns as f32 + gap * (columns - 1) as f32) * 0.5;
        let mut pick = None;
        for (i, word) in q.choices.iter().enumerate() {
            let (x, y) = ((i % columns) as f32, (i / columns) as f32);
            let c = rect(start + x * (wide + gap), foot.top() + y * (tall + gap), wide, tall);
            let (r, h) = hit(ui, ("quiz", i), c, word);
            let gel = PressEffect::update(ui.ctx, &r, 1.);
            let (mark, much) = if known && *word == right_word {
                (good, 0.34)
            } else if q.picked.is_some_and(|p| p.0 == i) {
                (bad, 0.34)
            } else {
                (WHITE, if known { 0.05 } else { 0.1 + 0.08 * h })
            };
            let mut p = ui.painter();
            p.fill(gel.rect, tall * 0.36, mark.fade(much));
            p.stroke(gel.rect, tall * 0.36, 1., mark.fade(much * 0.9));
            drop(p);
            center(ui, gel.rect, &format!("{}  {word}", i + 1), if tight { 15. } else { 17. }, Weight::Semibold, if known && mark == WHITE { Color::white(0.45) } else { WHITE });
            let key = [Key::Char('1'), Key::Char('2'), Key::Char('3'), Key::Char('4')][i];
            if r.clicked() || ui.ctx.input.take_key(key) {
                pick = Some(i)
            }
        }
        if let Some(i) = pick.filter(|_| !known) {
            q.picked = Some((i, time));
            ui.ctx.request_repaint()
        }
        ui.opacity = was;
        self.v.quiz = Some(q)
    }
}

#[test]
fn a_question_has_one_right_answer() {
    let lines = ["The kettle hums a little song", "Rain is walking on the roof", "Don’t tell the morning", "Oh oh"];
    let ((a, b), choices) = ask(&lines, 0, 7).unwrap();
    let word = &lines[0][a..b];
    assert!(["kettle", "hums", "little", "song"].contains(&word));
    assert_eq!(choices.len(), 4);
    assert_eq!(choices.iter().filter(|c| *c == word).count(), 1);
    assert!(!choices.iter().any(|c| c != word && lines[0].contains(c.as_str())), "{choices:?}");
    assert!(ask(&lines, 3, 7).is_none(), "nothing worth asking");
    assert_eq!(words("Don’t tell' me").iter().map(|w| &"Don’t tell' me"[w.0..w.1]).collect::<Vec<_>>(), ["Don’t", "tell"]);
    assert!(ask(&lines[..1], 0, 7).is_none(), "nothing to choose from")
}
