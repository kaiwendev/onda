//! Game mode: while a game or video fills a screen, Onda saves energy by itself. Windows only.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(windows)]
use windows::Win32::{
    Foundation::{HWND, LPARAM, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST},
    UI::WindowsAndMessaging::*,
};

/// Looks once a second, on a thread of its own, until it is dropped.
pub struct Watch {
    on: Arc<AtomicBool>,
    _stop: mpsc::Sender<()>,
}
impl Watch {
    fn start(look: impl Fn() -> bool + Send + 'static, every: Duration, waker: Option<rust_glass::Waker>) -> Self {
        let (stop, stopped) = mpsc::channel::<()>();
        let on = Arc::new(AtomicBool::new(false));
        let told = on.clone();
        std::thread::spawn(move || loop {
            let now = look();
            if told.swap(now, Ordering::Relaxed) != now {
                if let Some(w) = &waker {
                    w.wake()
                }
            }
            if stopped.recv_timeout(every) != Err(mpsc::RecvTimeoutError::Timeout) {
                break;
            }
        });
        Self { on, _stop: stop }
    }
    fn on(&self) -> bool {
        self.on.load(Ordering::Relaxed)
    }
}
impl Desk {
    /// Keeps the watch only while something needs it.
    pub fn watch_games(&mut self, waker: Option<&rust_glass::Waker>) {
        let wanted = cfg!(windows) && !self.extra.no_game_mode;
        if !wanted {
            self.v.game = None
        } else if self.v.game.is_none() {
            #[cfg(windows)]
            {
                self.v.game = Some(Watch::start(a_game_runs, Duration::from_secs(1), waker.cloned()))
            }
        }
        let _ = waker;
        let boost = self.boosts();
        if std::mem::replace(&mut self.v.boosted, boost) != boost {
            step_back(boost)
        }
    }
    /// Whether Onda leaves the computer to a game, as far as the listener does not use it.
    pub fn boosts(&self) -> bool {
        !self.extra.no_boost && self.in_game()
    }
    /// Gives back what is not needed while a game runs. It comes again by itself.
    pub fn free_for_game(&mut self, ctx: &mut Context) {
        let boost = self.boosts();
        if std::mem::replace(&mut self.v.freed, boost) != boost && boost {
            self.movie.release_video(ctx);
            self.v.wall.pause();
            memory::give_back()
        }
    }
    /// Whether a game is on, and Onda is to step back for it.
    pub fn in_game(&self) -> bool {
        !self.extra.no_game_mode && self.v.game.as_ref().is_some_and(Watch::on)
    }
    /// Whether to save energy: because the listener wants that, or because of a game.
    pub fn eco(&self) -> bool {
        self.extra.eco || self.in_game()
    }
}

/// The least time between two pictures. `away` is a window that another one took the keys from: more
/// than 60 a second are not seen there.
pub fn frame_time(boost: bool, eco: bool, away: bool, usual: Option<Duration>) -> Option<Duration> {
    match (boost && away, eco) {
        (true, _) => Some(Duration::from_millis(125)),
        (_, true) => Some(Duration::from_micros(33_333)),
        // `None` is the least of all.
        _ => usual.max(away.then_some(Duration::from_micros(16_600))),
    }
}
/// The thread that draws gets the processor after others. The sound has threads of its own, which stay.
fn step_back(on: bool) {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL, THREAD_PRIORITY_NORMAL};
        let _ = SetThreadPriority(GetCurrentThread(), if on { THREAD_PRIORITY_BELOW_NORMAL } else { THREAD_PRIORITY_NORMAL });
    }
    let _ = on;
}
/// The graphics card does the work of games and of the desktop first, and that of Onda after it.
#[cfg(windows)]
pub fn draw_after_others() {
    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn D3DKMTSetProcessSchedulingPriorityClass(process: windows::Win32::Foundation::HANDLE, class: i32) -> i32;
    }
    const BELOW_NORMAL: i32 = 1;
    unsafe {
        D3DKMTSetProcessSchedulingPriorityClass(windows::Win32::System::Threading::GetCurrentProcess(), BELOW_NORMAL);
    }
}

/// Whether the window that gets the keys is one of ours.
#[cfg(windows)]
pub fn we_are_in_front() -> bool {
    let mut owner = 0;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut owner)) };
    owner == std::process::id()
}
/// Whether another program fills a whole screen, as games do. The box with the lyrics never
/// looks at the screen then: it may not be liked by what guards a game against cheats.
#[cfg(windows)]
pub fn a_screen_is_covered() -> bool {
    fills_a_screen(false)
}
/// The same, without windows that are only maximized where there is no taskbar, and without overlays.
#[cfg(windows)]
fn a_game_runs() -> bool {
    fills_a_screen(true)
}
#[cfg(windows)]
fn ordinary(style: u32, ex: u32, maximized: bool) -> bool {
    maximized && style & WS_CAPTION.0 == WS_CAPTION.0 || ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0
}
#[cfg(windows)]
fn fills_a_screen(games: bool) -> bool {
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmGetWindowAttribute(hwnd: HWND, attribute: u32, value: *mut u32, size: u32) -> i32;
    }
    const CLOAKED: u32 = 14;
    unsafe extern "system" fn look(hwnd: HWND, found: LPARAM) -> windows::core::BOOL {
        let next = true.into();
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return next;
        }
        // Overlays that let the pointer through cover a screen, but do not hide it.
        if GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 != 0 {
            return next;
        }
        let (mut r, mut owner) = (RECT::default(), 0);
        GetWindowThreadProcessId(hwnd, Some(&mut owner));
        if owner == std::process::id() || GetWindowRect(hwnd, &mut r).is_err() {
            return next;
        }
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info).as_bool() || !covers(r, info.rcMonitor) {
            return next;
        }
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(hwnd, CLOAKED, &mut cloaked, 4) == 0 && cloaked != 0 {
            return next;
        }
        let mut name = [0u16; 64];
        let long = GetClassNameW(hwnd, &mut name).max(0) as usize;
        // The desktop itself.
        if matches!(String::from_utf16_lossy(&name[..long]).as_str(), "Progman" | "WorkerW") {
            return next;
        }
        let found = &mut *(found.0 as *mut (bool, bool));
        let style = |n| GetWindowLongPtrW(hwnd, n) as u32;
        if found.0 && ordinary(style(GWL_STYLE), style(GWL_EXSTYLE), IsZoomed(hwnd).as_bool()) {
            return next;
        }
        found.1 = true;
        false.into()
    }
    let mut found = (games, false);
    // It says that it failed when it is stopped early.
    let _ = unsafe { EnumWindows(Some(look), LPARAM(&mut found as *mut (bool, bool) as isize)) };
    found.1
}
#[cfg(windows)]
fn covers(a: RECT, b: RECT) -> bool {
    a.left <= b.left && a.top <= b.top && a.right >= b.right && a.bottom >= b.bottom
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_game_gets_the_most_until_onda_is_clicked() {
        let ms = |d: Option<Duration>| d.map(|d| d.as_millis());
        let fps90 = Some(Duration::from_micros(11_111));
        assert_eq!(ms(frame_time(true, true, true, fps90)), Some(125));
        assert_eq!(ms(frame_time(true, true, false, fps90)), Some(33), "clicked");
        assert_eq!(ms(frame_time(false, true, true, None)), Some(33), "game mode alone");
        assert_eq!(ms(frame_time(false, false, true, None)), Some(16));
        assert_eq!(frame_time(false, false, false, fps90), fps90);
        assert_eq!(frame_time(false, false, false, None), None);
    }
    #[cfg(windows)]
    #[test]
    fn a_maximized_window_is_no_game() {
        let (caption, bare) = (WS_CAPTION.0 | WS_VISIBLE.0, WS_POPUP.0 | WS_VISIBLE.0);
        assert!(ordinary(caption, 0, true), "a browser on a screen without a taskbar");
        assert!(!ordinary(bare, 0, true) && !ordinary(bare, WS_EX_TOPMOST.0, false), "a game without a border");
        assert!(ordinary(bare, WS_EX_NOACTIVATE.0, false), "an overlay")
    }
    #[test]
    fn a_watch_tells_when_a_game_begins_and_ends() {
        let game = Arc::new(AtomicBool::new(false));
        let theirs = game.clone();
        let watch = Watch::start(move || theirs.load(Ordering::Relaxed), Duration::from_millis(5), None);
        for on in [true, false, true] {
            game.store(on, Ordering::Relaxed);
            let start = Instant::now();
            while watch.on() != on {
                assert!(start.elapsed() < Duration::from_secs(5));
                std::thread::sleep(Duration::from_millis(2))
            }
        }
        // The thread, which has the other half, ends with it.
        drop(watch);
        let start = Instant::now();
        while Arc::strong_count(&game) > 1 {
            assert!(start.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(2))
        }
    }
    #[cfg(windows)]
    #[test]
    fn a_game_covers_a_screen_and_a_window_does_not() {
        let screen = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        assert!(covers(screen, screen));
        assert!(!covers(RECT { left: -8, top: -8, right: 1928, bottom: 1040 }, screen), "the task bar is still there");
    }
}
