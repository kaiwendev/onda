//! Lyric videos: a few lines in the moving style of the lyrics, as a silent file to share. It is
//! drawn picture by picture without the window, so it is as smooth on a slow computer.
use super::*;
use std::{
    path::Path,
    rc::Rc,
    sync::atomic::{AtomicU32, Ordering},
};
use sung::Row;
use wording::{LyricLook, Style};

const FPS: u32 = 30;
/// Before the first line and after the last one, in milliseconds.
const LEAD: u64 = 500;
const REST: u64 = 900;
/// Lines can lie far apart. No video is longer than this.
const LONGEST: u64 = 90_000;

#[derive(Clone)]
pub struct Film {
    pub lyrics: Arc<lyrics::Lyrics>,
    pub duration: u64,
    /// The first and the last line.
    pub lines: (usize, usize),
    pub look: LyricLook,
    pub line: bool,
    pub accent: Color,
    pub other: Color,
    /// How much is done, in percent.
    pub done: Arc<AtomicU32>,
}
/// The style it is drawn in: only those that move as a whole can be filmed.
pub fn style(s: Style) -> Style {
    if s.is_show() { s } else { Style::Vine }
}
/// The rows from one line to another and the time they take.
fn part(all: Vec<Row>, (first, last): (usize, usize)) -> Option<(Vec<Row>, u64, u64)> {
    let has = |r: &Row, n: usize| r.line == Some(n) || r.also.iter().any(|a| a.0 == n);
    let (a, b) = (all.iter().position(|r| has(r, first))?, all.iter().rposition(|r| has(r, last))?);
    let rows: Vec<Row> = all.into_iter().skip(a).take((b + 1).checked_sub(a)?).collect();
    let from = rows.first()?.from.saturating_sub(LEAD);
    // The last row may last until the next one, long after it was sung.
    let end = rows.last()?;
    let sung = end.words.last().map_or(end.until, |w| w.until.min(end.until)).max(end.from);
    Some((rows, from, (sung + REST).min(from + LONGEST)))
}

struct Scene {
    film: Film,
    back: cards::Shot,
    rows: Rc<Vec<(Row, f32)>>,
    now: u64,
}
impl App for Scene {
    fn update(&mut self, ctx: &mut Context, info: &rust_glass::app::FrameInfo) {
        self.back.update(ctx, info);
        let (layer, a) = (ctx.layer(Id::new("film"), Order::Background), ctx.screen);
        let halo = self.back.glow();
        let mut ui = Ui::new(ctx, layer, Id::new("film"), a);
        let f = &self.film;
        let show = kinetic::Show { laid: &self.rows, lyrics: &f.lyrics, look: f.look, line: f.line, accent: f.accent, other: f.other, halo, beat: 0., now: self.now };
        // The song stands below.
        kinetic::show(&mut ui, rect(a.left(), a.top(), a.width(), a.height() - 230.), 88. * f.look.size, &show)
    }
}

/// Films it into `path`. Takes as long as a part of the song.
pub fn shoot(mut film: Film, card: cards::Card, cover: Option<Vec<u8>>, path: &Path) -> Result<(), String> {
    film.look.style = style(film.look.style);
    let (rows, from, until) = part(sung::rows(&film.lyrics, film.duration), film.lines).ok_or("no such lines")?;
    let rows = Rc::new(rows.into_iter().map(|r| (r, 0.)).collect());
    let (w, h) = (card.size().x as usize, card.size().y as usize);
    let (mut host, back) = cards::studio(card, cover)?;
    let done = film.done.clone();
    let mut scene = Scene { film, back, rows, now: from };
    for _ in 0..3 {
        host.step(&mut scene, 1. / FPS as f64, &[])
    }
    let count = (until - from) * FPS as u64 / 1000;
    let mut frame = 0;
    let out = write(path, w, h, &mut || {
        if frame >= count {
            return None;
        }
        scene.now = from + frame * 1000 / FPS as u64;
        host.step(&mut scene, 1. / FPS as f64, &[]);
        frame += 1;
        done.store((frame * 100 / count) as u32, Ordering::Relaxed);
        Some(host.pixels())
    });
    if out.is_err() {
        // Half a film is of no use.
        let _ = std::fs::remove_file(path);
    }
    out
}

/// From RGBA to what video is made of: how bright each pixel is, then the color of every four.
fn nv12(rgba: &[u8], w: usize, h: usize, out: &mut [u8]) {
    let (light, color) = out.split_at_mut(w * h);
    for (p, y) in rgba.chunks_exact(4).zip(light) {
        let [r, g, b] = [p[0] as i32, p[1] as i32, p[2] as i32];
        // BT.709 in 16 to 235, in parts of 65536.
        *y = ((11966 * r + 40254 * g + 4064 * b + (16 << 16) + 32768) >> 16) as u8
    }
    for (n, uv) in color.chunks_exact_mut(2).enumerate() {
        let (x, y) = (n % (w / 2) * 2, n / (w / 2) * 2);
        let mut sum = [0i32; 3];
        for at in [y * w + x, y * w + x + 1, (y + 1) * w + x, (y + 1) * w + x + 1] {
            for (s, c) in sum.iter_mut().zip(&rgba[at * 4..]) {
                *s += *c as i32
            }
        }
        let [r, g, b] = sum;
        uv[0] = ((-6596 * r - 22189 * g + 28784 * b + (128 << 18) + (1 << 17)) >> 18).clamp(16, 240) as u8;
        uv[1] = ((28784 * r - 26145 * g - 2639 * b + (128 << 18) + (1 << 17)) >> 18).clamp(16, 240) as u8
    }
}

#[cfg(not(windows))]
fn write(_: &Path, _: usize, _: usize, _: &mut dyn FnMut() -> Option<Vec<u8>>) -> Result<(), String> {
    Err("videos are only made on Windows".into())
}
/// Lets Windows pack the pictures into an MP4.
#[cfg(windows)]
fn write(path: &Path, w: usize, h: usize, next: &mut dyn FnMut() -> Option<Vec<u8>>) -> Result<(), String> {
    use windows::{
        core::{GUID, HSTRING},
        Win32::{
            Media::MediaFoundation::*,
            System::Com::{CoInitializeEx, COINIT_MULTITHREADED},
        },
    };
    let kind = |sub: &GUID| unsafe {
        let t = MFCreateMediaType()?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        t.SetGUID(&MF_MT_SUBTYPE, sub)?;
        t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        t.SetUINT64(&MF_MT_FRAME_SIZE, (w as u64) << 32 | h as u64)?;
        t.SetUINT64(&MF_MT_FRAME_RATE, (FPS as u64) << 32 | 1)?;
        t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, 1 << 32 | 1)?;
        t.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
        t.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)?;
        windows::core::Result::Ok(t)
    };
    let mut film = || unsafe {
        let writer = MFCreateSinkWriterFromURL(&HSTRING::from(path), None, None)?;
        let packed = kind(&MFVideoFormat_H264)?;
        packed.SetUINT32(&MF_MT_AVG_BITRATE, 8_000_000)?;
        let stream = writer.AddStream(&packed)?;
        writer.SetInputMediaType(stream, &kind(&MFVideoFormat_NV12)?, None)?;
        writer.BeginWriting()?;
        let size = w * h * 3 / 2;
        let mut n = 0i64;
        while let Some(rgba) = next() {
            let buffer = MFCreateMemoryBuffer(size as u32)?;
            let mut to = std::ptr::null_mut();
            buffer.Lock(&mut to, None, None)?;
            // The buffer has room for `size` bytes, and nobody else has it while it is locked.
            nv12(&rgba, w, h, std::slice::from_raw_parts_mut(to, size));
            buffer.Unlock()?;
            buffer.SetCurrentLength(size as u32)?;
            let sample = MFCreateSample()?;
            sample.AddBuffer(&buffer)?;
            let at = |n: i64| n * 10_000_000 / FPS as i64;
            sample.SetSampleTime(at(n))?;
            sample.SetSampleDuration(at(n + 1) - at(n))?;
            writer.WriteSample(stream, &sample)?;
            n += 1
        }
        writer.Finalize()
    };
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        MFStartup(MF_VERSION, MFSTARTUP_FULL).map_err(|e| e.to_string())?;
        let done = film().map_err(|e| e.to_string());
        let _ = MFShutdown();
        done
    }
}

#[test]
fn colors_become_those_of_video() {
    let of = |r, g, b| {
        let mut out = [0; 6];
        nv12(&[r, g, b, 255].repeat(4), 2, 2, &mut out);
        [out[0], out[4], out[5]]
    };
    assert_eq!(of(255, 255, 255), [235, 128, 128]);
    assert_eq!(of(0, 0, 0), [16, 128, 128]);
    assert_eq!(of(255, 0, 0), [63, 102, 240]);
}
#[test]
fn a_film_ends_when_the_lines_are_sung() {
    let row = |n, from, until| Row { line: Some(n), from, until, words: Vec::new(), also: Vec::new() };
    let all = || vec![row(0, 1000, 2000), row(1, 2000, 4000), row(2, 4000, 300_000), row(3, 300_000, 301_000)];
    let of = |a, b| part(all(), (a, b)).map(|p| (p.0.len(), p.1, p.2));
    assert_eq!(of(0, 1), Some((2, 500, 4900)));
    assert_eq!(of(2, 3), Some((2, 3500, 93_500)), "no longer than a minute and a half");
    assert_eq!(of(1, 0), None);
    assert_eq!(of(1, 9), None);
}
