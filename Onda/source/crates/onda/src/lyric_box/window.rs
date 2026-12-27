//! The window of the box: always on top, never in the task bar, and never the one that gets the keys.
use super::{face::*, *};
use rust_glass::{context::Cursor, headless::Headless, input::Event as Input};
use std::cell::{Cell, RefCell};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM},
        Graphics::Gdi::*,
        UI::{
            HiDpi::{GetDpiForMonitor, SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, MDT_EFFECTIVE_DPI},
            Input::KeyboardAndMouse::{ReleaseCapture, SetCapture},
            WindowsAndMessaging::*,
        },
    },
};

#[link(name = "dwmapi")]
unsafe extern "system" {
    /// Waits for the next picture of the screen.
    fn DwmFlush() -> i32;
}

/// From the edge of the screen to the box.
const EDGE: f32 = 18.;
/// How far the pointer moves before a press is a drag.
const DRAG: f32 = 5.;

thread_local! {
    /// Presses that began (`true`) or ended since the last look.
    static MOUSE: RefCell<Vec<bool>> = const { RefCell::new(Vec::new()) };
    static HAND: Cell<bool> = const { Cell::new(false) };
}
unsafe extern "system" fn answer(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            SetCapture(hwnd);
            MOUSE.with_borrow_mut(|m| m.push(true));
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            // This ends the press, below.
            let _ = ReleaseCapture();
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            MOUSE.with_borrow_mut(|m| m.push(false));
            LRESULT(0)
        }
        // A game keeps the keyboard.
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => {
            SetCursor(LoadCursorW(None, if HAND.get() { IDC_HAND } else { IDC_ARROW }).ok());
            LRESULT(1)
        }
        WM_CLOSE => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// A picture that both this program and Windows can draw into.
struct Sheet {
    dc: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
    bits: *mut u8,
    size: (i32, i32),
}
impl Sheet {
    fn new(size: (i32, i32)) -> Option<Self> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size.0,
                // From the top down.
                biHeight: -size.1,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let dc = CreateCompatibleDC(None);
            let mut bits = std::ptr::null_mut();
            let Some(bitmap) = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).ok().filter(|_| !bits.is_null()) else {
                let _ = DeleteDC(dc);
                return None;
            };
            let before = SelectObject(dc, bitmap.into());
            Some(Self { dc, bitmap, before, bits: bits.cast(), size })
        }
    }
    fn bytes(&mut self) -> &mut [u8] {
        // Windows draws in batches, and may not be done.
        unsafe {
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, (self.size.0 * self.size.1 * 4) as usize)
        }
    }
}
impl Drop for Sheet {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.before);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

type Pixel = (i32, i32);
/// Reads the screen on a thread of its own. Each time takes about as long as the screen shows one picture,
/// and the box would stumble if it waited for that.
struct Eye {
    ask: mpsc::Sender<(Pixel, Pixel)>,
    seen: mpsc::Receiver<Sight>,
    waits: bool,
}
/// A picture of the screen from a corner on, or nothing if it is still the same.
struct Sight {
    from: Pixel,
    size: Pixel,
    bgra: Option<Vec<u8>>,
}
impl Eye {
    fn new() -> Self {
        let ((ask, asked), (tell, seen)) = (mpsc::channel::<(Pixel, Pixel)>(), mpsc::channel());
        std::thread::spawn(move || {
            unsafe {
                SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            }
            let desk = unsafe { GetDC(None) };
            let (mut sheet, mut last) = (None::<Sheet>, None::<(Pixel, Vec<u8>)>);
            while let Ok((from, size)) = asked.recv() {
                if sheet.as_ref().is_none_or(|s| s.size != size) {
                    (sheet, last) = (Sheet::new(size), None)
                }
                let mut bgra = None;
                if let Some(sheet) = &mut sheet {
                    if unsafe { BitBlt(sheet.dc, 0, 0, size.0, size.1, Some(desk), from.0, from.1, SRCCOPY).is_ok() } {
                        let bytes = sheet.bytes();
                        bytes.chunks_exact_mut(4).for_each(|p| p[3] = 255);
                        if last.as_ref().is_none_or(|(at, old)| *at != from || old != bytes) {
                            last = Some((from, bytes.to_vec()));
                            bgra = Some(bytes.to_vec())
                        }
                    }
                }
                if tell.send(Sight { from, size, bgra }).is_err() {
                    break;
                }
            }
            unsafe {
                ReleaseDC(None, desk);
            }
        });
        Self { ask, seen, waits: false }
    }
}

struct Pane(HWND);
impl Pane {
    fn new() -> Option<Self> {
        unsafe {
            let class = WNDCLASSW { lpfnWndProc: Some(answer), lpszClassName: w!("OndaLyricBox"), ..Default::default() };
            // It is there already when the box was open before.
            RegisterClassW(&class);
            let title: Vec<u16> = tr("Floating lyrics").encode_utf16().chain(Some(0)).collect();
            let style = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT;
            CreateWindowExW(style, w!("OndaLyricBox"), PCWSTR(title.as_ptr()), WS_POPUP, 0, 0, 1, 1, None, None, None, None).ok().map(Self)
        }
    }
    /// Whether the pointer and its clicks go to what lies below.
    fn pass(&self, on: bool) {
        unsafe {
            let old = GetWindowLongPtrW(self.0, GWL_EXSTYLE);
            let bit = WS_EX_TRANSPARENT.0 as isize;
            SetWindowLongPtrW(self.0, GWL_EXSTYLE, if on { old | bit } else { old & !bit });
        }
    }
    /// Leaves the box out of every picture of the screen, or it would see itself.
    fn unseen(&self, on: bool) -> bool {
        unsafe { SetWindowDisplayAffinity(self.0, if on { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE }).is_ok() }
    }
    fn present(&self, sheet: &Sheet, at: (i32, i32), alpha: f32) -> bool {
        let (at, size, from) = (POINT { x: at.0, y: at.1 }, SIZE { cx: sheet.size.0, cy: sheet.size.1 }, POINT::default());
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: (alpha * 255.) as u8, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
        unsafe { UpdateLayeredWindow(self.0, None, Some(&at), Some(&size), Some(sheet.dc), Some(&from), COLORREF(0), Some(&blend), ULW_ALPHA).is_ok() }
    }
    fn show(&self, on: bool) {
        unsafe {
            let _ = ShowWindow(self.0, if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
    }
    /// Others that want to be on top too may have come later.
    fn raise(&self) {
        unsafe {
            let _ = SetWindowPos(self.0, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
        }
    }
}
impl Drop for Pane {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Spring {
    at: f32,
    speed: f32,
}
impl Spring {
    fn go(&mut self, to: f32, (k, c): (f32, f32), dt: f32) {
        for _ in 0..4 {
            let dt = dt * 0.25;
            self.speed += (k * (to - self.at) - c * self.speed) * dt;
            self.at += self.speed * dt
        }
    }
    fn put(&mut self, to: f32) {
        *self = Self { at: to, speed: 0. }
    }
    /// Stops when it is as good as there. Returns whether it still moves.
    fn moves(&mut self, to: f32, near: f32) -> bool {
        if (self.at - to).abs() < near && self.speed.abs() < near * 20. {
            self.put(to);
            return false;
        }
        true
    }
}

/// The part of a screen that is free, and how many pixels one point has there.
#[derive(Clone, Copy, Debug)]
struct Screen {
    free: RECT,
    scale: f32,
}
fn screen(at: (i32, i32)) -> Option<Screen> {
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: at.0, y: at.1 }, MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        GetMonitorInfoW(monitor, &mut info).ok().ok()?;
        let (mut x, mut y) = (96, 96);
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        Some(Screen { free: info.rcWork, scale: x as f32 / 96. })
    }
}
impl Screen {
    /// Where the middle and the upper edge of the small box are at `spot`. `scale` is that of the box.
    fn place(&self, spot: Spot, look: Look, scale: f32) -> (f32, f32) {
        let (r, edge, half, low) = (self.free, EDGE * self.scale, look.wide(1.) * 0.5 * scale, look.high(0.));
        let (left, right) = (r.left as f32, r.right as f32);
        let x = [left + edge + half, (left + right) * 0.5, right - edge - half][spot.column()];
        // An island grows out of the edge.
        let edge = if look.hangs() { 0. } else { edge };
        (x, if spot.low() { r.bottom as f32 - edge - low * scale } else { r.top as f32 + edge })
    }
    fn nearest(&self, at: (f32, f32), look: Look, scale: f32) -> Spot {
        let far = |s: Spot| {
            let p = self.place(s, look, scale);
            (p.0 - at.0).powi(2) + (p.1 - at.1).powi(2)
        };
        Spot::ALL.map(|s| s.0).into_iter().min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or_default()
    }
}

struct Hold {
    /// Where the pointer went down, and where the box was then.
    from: (f32, f32),
    place: (f32, f32),
    drags: bool,
}

pub fn run(shared: &Shared, graphics: Graphics, pressed: mpsc::Sender<Press>, waker: rust_glass::Waker) {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let Some(pane) = Pane::new() else {
        eprintln!("no window for the lyrics");
        return;
    };
    let stopped = || shared.stop.load(Ordering::Acquire) || graphics.lost();
    let mut eye: Option<Eye> = None;
    // Where the picture of the screen begins.
    let mut sight_from = (0, 0);
    let mut host: Option<(Headless, Face)> = None;
    let mut sheet: Option<Sheet> = None;
    let (mut x, mut y, mut low, mut high, mut alpha) = (Spring::default(), Spring::default(), Spring::default(), Spring::default(), Spring::default());
    let mut hold: Option<Hold> = None;
    // Where it was thrown, until the app knows.
    let mut thrown: Option<(Spot, (i32, i32), Instant)> = None;
    let (mut last, mut drawn, mut looked, mut told, mut raised) = (Instant::now(), Instant::now(), None::<Instant>, Instant::now(), Instant::now());
    let (mut visible, mut passes, mut inside, mut hovered, mut unseen, mut busy_behind) = (false, true, false, Instant::now(), None::<bool>, false);
    let mut before: Option<Arc<Tune>> = None;
    let mut clock = 0f64;
    let (mut ear, mut heard) = (None::<ear::Ear>, Instant::now());
    let mut cutter = cut::Cutter::default();
    let mut known = (false, false);
    let (mut checked, mut covered) = (None::<Instant>, true);
    MOUSE.with_borrow_mut(Vec::clear);
    while !stopped() {
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
        }
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().min(0.05);
        last = now;
        // The window of the app may be covered or closed, and does not notice a new song then.
        if now.duration_since(told) > Duration::from_millis(400) {
            told = now;
            waker.wake()
        }
        let tune = lock(&shared.tune).clone();
        let gone = tune.is_none();
        let (Some(tune), false) = (tune.clone().or_else(|| before.clone()), tune.is_none() && alpha.at <= 0.01) else {
            if visible {
                pane.show(false);
                visible = false;
                host = None;
                sheet = None;
                eye = None
            }
            (hold, before, alpha, inside) = (None, None, Spring::default(), false);
            shared.hover.store(false, Ordering::Relaxed);
            wait(200);
            continue;
        };
        let still = tune.still;
        let set = tune.set;
        if thrown.is_some_and(|t| (t.0, t.1) == (set.spot, set.screen) || now.duration_since(t.2) > Duration::from_secs(2)) {
            thrown = None
        }
        let (spot, on) = thrown.map_or((set.spot, set.screen), |t| (t.0, t.1));
        let Some(monitor) = screen(on) else {
            wait(200);
            continue;
        };
        let scale = monitor.scale * if set.size.is_finite() { set.size.clamp(0.8, 1.5) } else { 1. };
        let size = ((PICTURE.x * scale).ceil() as i32, (PICTURE.y * scale).ceil() as i32);
        if sheet.as_ref().is_none_or(|s| s.size != size) {
            sheet = Sheet::new(size);
            looked = None
        }
        let Some(shown) = &mut sheet else {
            wait(200);
            continue;
        };
        let fresh = host.is_none();
        let (host, face) = host.get_or_insert_with(|| {
            let mut host = Headless::shared(&graphics, size.0 as u32, size.1 as u32, scale);
            let mut face = Face::new(tune.clone());
            face.ready(&mut host.ctx);
            (host, face)
        });
        host.resize(size.0 as u32, size.1 as u32, scale);

        // Where the box wants to be, and how it gets there.
        let look = set.look;
        let mut goal = monitor.place(spot, look, scale);
        // News come out of the edge of the screen, and go back into it.
        let hidden = if look == Look::Pop { (look.high(0.) + 6.) * scale * if spot.low() { 1. } else { -1. } } else { 0. };
        let rest = goal;
        if gone {
            goal.1 += hidden
        }
        let pointer = pointer();
        let at = (pointer.x as f32, pointer.y as f32);
        let mut events: Vec<Input> = Vec::new();
        if fresh {
            x.put(goal.0);
            y.put(if still { goal.1 } else { rest.1 + hidden });
            low.put(spot.low() as u8 as f32);
            high.put(0.)
        }
        let top = |low: f32, open: f32| ROOM + low * (look.high(1.) - look.high(open));
        // From the picture to the screen.
        let origin = |x: f32, y: f32, low: f32| ((x - PICTURE.x * 0.5 * scale).round() as i32, (y - (ROOM + low * (look.high(1.) - look.high(0.))) * scale).round() as i32);
        let corner_at = origin(x.at, y.at, low.at);
        let mouse = vec2((at.0 - corner_at.0 as f32) / scale, (at.1 - corner_at.1 as f32) / scale);
        for down in MOUSE.with_borrow_mut(std::mem::take) {
            events.push(Input::PointerMoved(mouse));
            if down {
                hold = Some(Hold { from: at, place: (x.at, y.at), drags: false });
                events.push(Input::PointerDown)
            } else if let Some(h) = hold.take() {
                if h.drags {
                    let to = (x.at + x.speed * 0.12, y.at + y.speed * 0.12);
                    let on = (pointer.x, pointer.y);
                    if let Some(s) = screen(on) {
                        let spot = s.nearest(to, look, scale);
                        thrown = Some((spot, on, now));
                        let _ = pressed.send(Press::Put(spot, on));
                        waker.wake()
                    }
                } else {
                    events.push(Input::PointerUp)
                }
            }
        }
        let held = hold.is_some();
        if let Some(h) = &mut hold {
            if !h.drags && (at.0 - h.from.0).hypot(at.1 - h.from.1) > DRAG * scale {
                h.drags = true;
                events.push(Input::PointerCanceled)
            }
        }
        shared.hover.store(inside, Ordering::Relaxed);
        let dragged = hold.as_ref().filter(|h| h.drags).map(|h| (h.place.0 + at.0 - h.from.0, h.place.1 + at.1 - h.from.1));
        let to = dragged.unwrap_or(goal);
        let sits = if dragged.is_some() { low.at } else { spot.low() as u8 as f32 };
        let on_box = face.at.contains(mouse) && !gone;
        if on_box && !set.locked {
            hovered = now
        }
        let was = inside;
        inside = held || !set.locked && visible && (on_box || was && now.duration_since(hovered) < Duration::from_millis(220));
        if inside && on_box {
            events.push(Input::PointerMoved(mouse))
        } else if was {
            events.push(Input::PointerLeft)
        }
        let pass = !held && (set.locked || !on_box);
        if pass != passes {
            passes = pass;
            pane.pass(pass)
        }
        let open = inside as u8 as f32;
        if still {
            x.put(to.0);
            y.put(to.1);
            low.put(sits);
            high.put(open);
            alpha.put(!gone as u8 as f32)
        } else {
            let pull = if dragged.is_some() { (900., 46.) } else { (230., 23.) };
            x.go(to.0, pull, dt);
            y.go(to.1, pull, dt);
            low.go(sits, (230., 28.), dt);
            high.go(open, (260., 24.), dt);
            alpha.go(!gone as u8 as f32, (180., 27.), dt)
        }
        let mut moving = x.moves(to.0, 0.3) | y.moves(to.1, 0.3);
        moving |= low.moves(sits, 0.002);
        moving |= high.moves(open, 0.002);
        let fading = alpha.moves(!gone as u8 as f32, 0.004);
        // It gets longer in the direction it moves.
        let speed = (x.speed.hypot(y.speed) / scale).max(0.001);
        let stretch = if still { 0. } else { (speed / 9000.).min(0.13) };
        let along = (x.speed.abs() / scale / speed).powi(2);
        // An island holds on to the edge that it is near to, and lets go of it when it is pulled away.
        let grip = if look.hangs() {
            let (over, under) = (y.at - monitor.free.top as f32, monitor.free.bottom as f32 - y.at - look.high(0.) * scale);
            // Beyond the edge it is as firm as on it.
            let near = |far: f32| (1. - far / (26. * scale)).clamp(0., 1.);
            if low.at < 0.5 { near(over) } else { -near(under) }
        } else {
            0.
        };
        let stretch = stretch * (1. - grip.abs());
        let grow = vec2(1. + stretch * (along * 1.6 - 0.6), 1. + stretch * (1. - along * 1.6));
        let full = vec2(look.wide(high.at), look.high(high.at));
        let middle = vec2(PICTURE.x * 0.5, top(low.at, high.at) + full.y * 0.5);
        face.at = Rect::from_center_size(middle, vec2(full.x * grow.x, full.y * grow.y));
        face.open = high.at;
        let corner_at = origin(x.at, y.at, low.at);

        // The screen behind the box.
        if look == Look::Glass && checked.is_none_or(|t| now.duration_since(t) > Duration::from_millis(250)) {
            checked = Some(now);
            covered = game::a_screen_is_covered()
        }
        let glass = look == Look::Glass && !tune.eco && !covered;
        if unseen.is_none_or(|u| u != glass) {
            unseen = Some(glass);
            looked = None
        }
        let glass = pane.unseen(glass) && glass;
        let mut changed = false;
        if glass {
            let eye = eye.get_or_insert_with(Eye::new);
            while let Ok(sight) = eye.seen.try_recv() {
                eye.waits = false;
                busy_behind = sight.bgra.is_some();
                if let Some(bgra) = sight.bgra.filter(|_| sight.size == size) {
                    let light = brightness(&bgra, size.0 as usize, face.at, scale);
                    // Not back and forth on something in between.
                    face.bright = light > if face.bright { 0.44 } else { 0.54 };
                    // It has another size after a change of the scale, which needs a new image.
                    face.behind = host.ctx.upload_bgra(face.behind, size.0 as u32, size.1 as u32, bgra);
                    sight_from = sight.from;
                    changed = true
                }
            }
            // As often as it can while something moves, and else often enough to notice that.
            let often = Duration::from_millis(if moving || busy_behind { 0 } else { 60 });
            if !eye.waits && looked.is_none_or(|t| now.duration_since(t) >= often) {
                looked = Some(now);
                eye.waits = eye.ask.send((corner_at, size)).is_ok()
            }
            // The box may have moved on since.
            face.shift = vec2((sight_from.0 - corner_at.0) as f32, (sight_from.1 - corner_at.1) as f32) / scale;
        } else if let Some(id) = face.behind.take() {
            host.ctx.remove_image(id);
            eye = None;
            changed = true
        }

        // The song.
        let told_time = tune.now(now);
        let off = told_time - clock - if tune.playing { dt as f64 * 1000. * tune.speed as f64 } else { 0. };
        clock = if off.abs() > 250. || !tune.playing || before.as_ref().is_none_or(|b| b.uri != tune.uri) { told_time } else { (told_time - off * 0.88).max(clock) };
        face.now = clock;
        let bars = look.hangs() && tune.playing && !still;
        face.heard = tune.sound.as_ref().filter(|_| bars).map(|sound| {
            let ear = ear.get_or_insert_default();
            let gone = now.duration_since(heard).as_secs_f32();
            if gone >= 0.025 || face.heard.is_none() {
                heard = now;
                return ear.hear(sound, gone.min(0.2));
            }
            face.heard.unwrap()
        });
        let news = before.as_ref().is_none_or(|b| !b.same(&tune));
        face.tune = tune.clone();
        let loaded = {
            let extra = lock(&shared.extra);
            let state = (extra.lyrics.is_some(), extra.cover.is_some());
            if extra.uri == tune.uri && (state != known || face.extra.uri != extra.uri) {
                known = state;
                face.extra = extra.clone();
                true
            } else if let (Some(Some(_)), Some(None)) = (&extra.lyrics, &face.extra.lyrics) {
                face.extra = extra.clone();
                true
            } else {
                false
            }
        };
        before = Some(tune.clone());

        let waited = now.duration_since(drawn).as_secs_f64();
        let due = host.ctx.wants_repaint() || host.ctx.repaint_deadline().is_some_and(|at| host.ctx.time + waited >= at);
        let pace = if tune.eco { 0.032 } else { 0.0145 };
        let urgent = fresh || moving || changed || news || loaded || !events.is_empty();
        if urgent || due && waited >= pace {
            drawn = now;
            host.step(face, waited.min(0.1), &events);
            if stopped() {
                break;
            }
            HAND.set(host.ctx.cursor == Cursor::Pointer);
            let rgba = host.pixels();
            if rgba.len() == shown.bytes().len() {
                face.show(&mut cutter, &rgba, shown.bytes(), size.0 as usize, scale, grip);
            }
            pane.present(shown, corner_at, alpha.at.clamp(0., 1.));
        } else if fading {
            pane.present(shown, corner_at, alpha.at.clamp(0., 1.));
        }
        for p in face.pressed.drain(..) {
            let _ = pressed.send(p);
            waker.wake()
        }
        if !visible {
            visible = true;
            pane.show(true)
        }
        if now.duration_since(raised) > Duration::from_secs(2) {
            raised = now;
            pane.raise()
        }
        // As fast as the screen while something moves, and else only as often as the pointer needs it.
        if moving || fading || host.ctx.wants_repaint() {
            if tune.eco {
                wait(28)
            } else if unsafe { DwmFlush() } != 0 {
                wait(12)
            }
        } else {
            let next = host.ctx.repaint_deadline().map_or(50., |at| ((at - host.ctx.time - drawn.elapsed().as_secs_f64()) * 1000.).clamp(1., 50.));
            let next = if glass && eye.as_ref().is_some_and(|e| e.waits) { next.min(3.) } else { next };
            wait(next as u32)
        }
    }
}
/// How bright the part of a picture is that lies under the box, from 0 to 1.
fn brightness(bgra: &[u8], wide: usize, at: Rect, scale: f32) -> f32 {
    let (from, to) = (at.min * scale, at.max * scale);
    let (mut sum, mut count) = (0u64, 0u64);
    for y in (from.y.max(0.) as usize..to.y.max(0.) as usize).step_by(6) {
        for x in (from.x.max(0.) as usize..(to.x.max(0.) as usize).min(wide)).step_by(6) {
            if let Some(p) = bgra.get((y * wide + x) * 4..(y * wide + x) * 4 + 3) {
                sum += p[2] as u64 * 30 + p[1] as u64 * 59 + p[0] as u64 * 11;
                count += 1
            }
        }
    }
    sum as f32 / (count.max(1) * 25_500) as f32
}
fn pointer() -> POINT {
    #[cfg(test)]
    if let Some((x, y)) = *lock(&tests::POINTER) {
        return POINT { x, y };
    }
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    p
}
/// Waits, but not longer than until the mouse does something.
fn wait(ms: u32) {
    unsafe {
        MsgWaitForMultipleObjects(None, false, ms, QS_ALLINPUT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The tests leave the real pointer alone.
    pub static POINTER: Mutex<Option<(i32, i32)>> = Mutex::new(None);

    /// The real window, for some seconds. `LYRIC_BOX_OUT` gets pictures of the screen around it.
    #[test]
    #[ignore = "needs a GPU and shows a window"]
    fn the_window_can_be_opened_pressed_and_thrown() {
        let out = PathBuf::from(std::env::var("LYRIC_BOX_OUT").expect("LYRIC_BOX_OUT"));
        // Nobody wants a box to jump around over a game.
        assert!(!game::a_screen_is_covered(), "something fills the screen, so this test shows nothing");
        let graphics = Headless::new(8, 8, 1.).unwrap().graphics();
        let shared = Arc::new(Shared::default());
        *lock(&shared.extra) = face::tests::extra();
        let mut tune = face::tests::tune(Style::Classic);
        (tune.pos, tune.set.spot) = (1500., Spot::TopRight);
        let tell = |tune: &Tune| *lock(&shared.tune) = Some(Arc::new(tune.clone()));
        tell(&tune);
        *lock(&POINTER) = Some((-5000, -5000));
        let (tx, rx) = mpsc::channel();
        let theirs = shared.clone();
        let box_thread = std::thread::spawn(move || run(&theirs, graphics, tx, rust_glass::Waker::new(|| ())));
        let sleep = |ms| std::thread::sleep(Duration::from_millis(ms));
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let on = screen((0, 0)).unwrap();
        let picture = |name: &str, spot: Spot| {
            let at = on.place(spot, Look::Cover, on.scale);
            let (w, h) = ((460. * on.scale) as i32, (300. * on.scale) as i32);
            let (x, y) = (at.0 as i32 - w / 2, at.1 as i32 - (if spot.low() { 200. } else { 18. } * on.scale) as i32);
            let mut sheet = Sheet::new((w, h)).unwrap();
            unsafe {
                let dc = GetDC(None);
                BitBlt(sheet.dc, 0, 0, w, h, Some(dc), x, y, SRCCOPY).unwrap();
                ReleaseDC(None, dc);
            }
            let px: Vec<u8> = sheet.bytes().chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], 255]).collect();
            image::RgbaImage::from_raw(w as u32, h as u32, px).unwrap().save(out.join(format!("window-{name}.png"))).unwrap()
        };
        sleep(1500);
        picture("small", Spot::TopRight);
        let hwnd = unsafe { FindWindowW(w!("OndaLyricBox"), None) }.expect("the window is there");
        let passes = || unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } & WS_EX_TRANSPARENT.0 as isize != 0;
        assert!(passes(), "clicks go through while the pointer is elsewhere");
        let post = |msg| unsafe { PostMessageW(Some(hwnd), msg, WPARAM(0), LPARAM(0)).unwrap() };
        let at = on.place(Spot::TopRight, Look::Cover, on.scale);
        let point = |x: f32, y: f32| *lock(&POINTER) = Some(((at.0 + x * on.scale) as i32, (at.1 + y * on.scale) as i32));
        point(0., 40.);
        sleep(900);
        assert!(!passes());
        picture("open", Spot::TopRight);
        // The button in the middle.
        point(WIDE * 0.5 - 72., 128.);
        sleep(120);
        post(WM_LBUTTONDOWN);
        sleep(80);
        post(WM_LBUTTONUP);
        sleep(200);
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), [Press::Toggle]);
        // Dragged from its cover and thrown to the other side.
        point(-130., 40.);
        sleep(80);
        post(WM_LBUTTONDOWN);
        for n in 0..20 {
            point(-130. - n as f32 * 25., 40. + n as f32 * 25.);
            if n == 12 {
                picture("dragged", Spot::Top)
            }
            sleep(16)
        }
        *lock(&POINTER) = Some((on.free.left + 200, on.free.bottom - 100));
        sleep(350);
        post(WM_LBUTTONUP);
        sleep(100);
        let put: Vec<_> = rx.try_iter().collect();
        assert!(matches!(put[..], [Press::Put(Spot::BottomLeft, _)]), "{put:?}");
        let Press::Put(spot, on_screen) = put[0] else { return };
        (tune.set.spot, tune.set.screen, tune.set.look, tune.set.locked) = (spot, on_screen, Look::Glass, true);
        (tune.pos, tune.at) = (9000., Instant::now());
        tell(&tune);
        *lock(&POINTER) = Some((-5000, -5000));
        sleep(1200);
        // Locked, it lets go of the pointer.
        let low = on.place(spot, Look::Glass, on.scale);
        *lock(&POINTER) = Some((low.0 as i32, low.1 as i32 + 30));
        sleep(400);
        assert!(passes());
        // It does not see itself, and so nothing of it is in this picture.
        picture("glass-is-not-in-pictures", spot);
        *lock(&shared.tune) = None;
        sleep(900);
        assert!(!unsafe { IsWindowVisible(hwnd) }.as_bool(), "nothing plays");
        shared.stop.store(true, Ordering::Release);
        box_thread.join().unwrap();
        assert!(unsafe { FindWindowW(w!("OndaLyricBox"), None) }.is_err());
        *lock(&POINTER) = None
    }
    #[test]
    fn a_box_goes_to_the_nearest_place() {
        let s = Screen { free: RECT { left: -1920, top: 0, right: 0, bottom: 1040 }, scale: 1. };
        for (spot, _) in Spot::ALL {
            let at = s.place(spot, Look::Cover, 1.2);
            assert_eq!(s.nearest(at, Look::Cover, 1.2), spot);
            assert!(at.0 - WIDE * 0.6 >= -1920. + EDGE - 0.1 && at.0 + WIDE * 0.6 <= -EDGE + 0.1);
            assert!(at.1 >= EDGE - 0.1 && at.1 + 104. * 1.2 <= 1040. - EDGE + 0.1)
        }
        // An island touches the edge.
        assert_eq!((s.place(Spot::Top, Look::Island, 1.).1, s.place(Spot::Bottom, Look::Island, 1.).1 + 44.), (0., 1040.));
        assert_eq!(s.nearest((-1700., 900.), Look::Cover, 1.), Spot::BottomLeft);
        assert_eq!(s.nearest((-900., 100.), Look::Cover, 1.), Spot::Top);
    }
    #[test]
    fn a_white_page_is_bright() {
        let at = Rect::from_min_size(vec2(2., 2.), vec2(20., 10.));
        assert!(brightness(&[255; 40 * 20 * 4], 40, at, 1.) > 0.99);
        assert_eq!(brightness(&[0; 40 * 20 * 4], 40, at, 1.), 0.);
        // A box that hangs over the edge of the picture is no reason to break down.
        assert!(brightness(&[255; 40 * 20 * 4], 40, at, 3.) > 0.99)
    }
    #[test]
    fn springs_come_to_rest() {
        let mut s = Spring::default();
        let steps = (0..400).take_while(|_| {
            s.go(500., (230., 23.), 1. / 60.);
            s.moves(500., 0.3)
        });
        assert!(steps.count() < 120);
        assert_eq!((s.at, s.speed), (500., 0.))
    }
}
