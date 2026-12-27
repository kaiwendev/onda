//! Wallpapers of Wallpaper Engine behind the player or the whole app, for listeners who own it.
//!
//! Videos are played here. Scenes and websites are in a format of Wallpaper Engine, so it draws them
//! into a window of its own that no screen shows, and that window is filmed. The wallpapers of the
//! desktop, and the settings of Wallpaper Engine, are left alone.
use super::*;
use rust_glass::paint::Painter;
use std::{
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::Instant,
};

/// All glass over it is drawn again with each picture, so not more than needed.
const FRAME: Duration = Duration::from_millis(33);
/// Of a preview in the list, in pixels.
const THUMB: (u32, u32) = (272, 153);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Place {
    #[default]
    Off,
    Player,
    Everywhere,
}
impl Place {
    const ALL: [(Self, &'static str); 3] = [(Self::Off, "Off"), (Self::Player, "Big player"), (Self::Everywhere, "Whole app")];
}
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Wallpaper {
    pub place: Place,
    /// The folder of the chosen one.
    pub folder: PathBuf,
    pub dim: f32,
    pub blur: f32,
}
impl Default for Wallpaper {
    fn default() -> Self {
        Self { place: Place::Off, folder: PathBuf::new(), dim: 0.45, blur: 0. }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Video,
    Scene,
    Web,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub folder: PathBuf,
    pub title: String,
    pub kind: Kind,
    file: PathBuf,
    preview: Option<PathBuf>,
}
/// A file in `folder`. What is in there was written by strangers, and leads nowhere else.
fn inside(folder: &Path, name: &str) -> Option<PathBuf> {
    let name = Path::new(name);
    let plain = name.components().all(|c| matches!(c, std::path::Component::Normal(_) | std::path::Component::CurDir));
    let path = folder.join(name);
    (plain && path.is_file()).then_some(path)
}
/// Reads the wallpaper in a folder. `None` for programs, presets, and what is not for everyone.
fn entry(folder: &Path) -> Option<Entry> {
    let text = std::fs::read_to_string(folder.join("project.json")).ok()?;
    let d: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let word = |key: &str| d.get(key).and_then(|v| v.as_str()).unwrap_or_default();
    let kind = match word("type").to_lowercase().as_str() {
        "video" => Kind::Video,
        "scene" => Kind::Scene,
        "web" => Kind::Web,
        _ => return None,
    };
    if !matches!(word("contentrating").to_lowercase().as_str(), "" | "everyone") {
        return None;
    }
    let file = match kind {
        Kind::Video => inside(folder, word("file"))?,
        _ => folder.join("project.json"),
    };
    let title: String = word("title").chars().filter(|c| !c.is_control()).take(120).collect();
    let title = if title.trim().is_empty() { folder.file_name()?.to_string_lossy().into_owned() } else { title.trim().to_owned() };
    Some(Entry { folder: folder.into(), title, kind, file, preview: inside(folder, word("preview")) })
}
/// The folders Steam keeps games in, from its list of them.
fn libraries(list: &str) -> Vec<PathBuf> {
    list.lines()
        .filter_map(|l| {
            let mut parts = l.trim().split('"').filter(|p| !p.trim().is_empty());
            (parts.next()? == "path").then(|| parts.next()).flatten()
        })
        .map(|p| PathBuf::from(p.replace("\\\\", "\\")))
        .collect()
}
/// Where wallpapers are.
fn places() -> Vec<PathBuf> {
    if let Some(dir) = cfg!(test).then(|| std::env::var_os("ONDA_WALLPAPERS")).flatten() {
        return vec![dir.into()];
    }
    let Some(steam) = steam() else { return Vec::new() };
    let mut all = libraries(&std::fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")).unwrap_or_default());
    if all.is_empty() {
        all.push(steam)
    }
    all.iter()
        .flat_map(|l| {
            let own = l.join("steamapps/common/wallpaper_engine/projects");
            [l.join("steamapps/workshop/content/431960"), own.join("myprojects"), own.join("defaultprojects")]
        })
        .collect()
}
#[cfg(windows)]
fn steam() -> Option<PathBuf> {
    windows_registry::CURRENT_USER.open("Software\\Valve\\Steam").ok()?.get_string("SteamPath").ok().map(PathBuf::from)
}
#[cfg(not(windows))]
fn steam() -> Option<PathBuf> {
    None
}
fn installed() -> Vec<Entry> {
    let mut all: Vec<Entry> = places().iter().filter_map(|p| std::fs::read_dir(p).ok()).flatten().flatten().filter_map(|d| entry(&d.path())).collect();
    all.sort_by_key(|e| e.title.to_lowercase());
    all
}

/// One picture, in BGRA.
struct Frame {
    w: u32,
    h: u32,
    bgra: Vec<u8>,
}
fn preview(path: &Path, most: Option<(u32, u32)>) -> Option<image::RgbaImage> {
    let mut reader = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    (limits.max_image_width, limits.max_image_height, limits.max_alloc) = (Some(8192), Some(8192), Some(300 << 20));
    reader.limits(limits);
    let img = reader.decode().ok()?;
    Some(match most {
        Some((w, h)) => img.resize_to_fill(w, h, image::imageops::FilterType::Triangle),
        None => img,
    }
    .into_rgba8())
}

/// Between the thread that makes the pictures and the window that shows them.
struct Link {
    next: Mutex<Option<Frame>>,
    stop: AtomicBool,
    /// One picture is enough: the listener wants no movement, or saves energy.
    still: AtomicBool,
    /// Wallpaper Engine is needed, and does not run.
    missing: AtomicBool,
    wake: Option<rust_glass::context::Waker>,
}
impl Link {
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
    fn full(&self) -> bool {
        self.next.lock().unwrap().is_some()
    }
    fn put(&self, f: Frame) {
        *self.next.lock().unwrap() = Some(f);
        if let Some(w) = &self.wake {
            w.wake()
        }
    }
    /// Waits until the last picture was shown, which a hidden window does not do, and while all
    /// should stand still. `false` if that took longer than `most`, or it is over.
    fn wanted(&self, most: Duration) -> bool {
        let since = Instant::now();
        while !self.stopped() && since.elapsed() < most {
            if !self.full() && !self.still.load(Ordering::Relaxed) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(if since.elapsed().as_millis() < 100 { 4 } else { 60 }))
        }
        false
    }
}
/// A wallpaper that is shown. It ends when this is dropped.
struct Run {
    folder: PathBuf,
    link: Arc<Link>,
}
impl Drop for Run {
    fn drop(&mut self) {
        self.link.stop.store(true, Ordering::Relaxed)
    }
}
impl Run {
    fn start(folder: PathBuf, wake: Option<rust_glass::context::Waker>, still: bool) -> Self {
        let link = Arc::new(Link { next: Mutex::new(None), stop: AtomicBool::new(false), still: AtomicBool::new(still), missing: AtomicBool::new(false), wake });
        let (l, dir) = (link.clone(), folder.clone());
        let work = move || {
            let Some(e) = entry(&dir) else { return };
            // Something to see at once, and all there is if the rest fails.
            if let Some(p) = e.preview.as_deref().and_then(|p| preview(p, None)) {
                let (w, h) = p.dimensions();
                let mut bgra = p.into_raw();
                bgra.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
                l.put(Frame { w, h, bgra })
            }
            #[cfg(windows)]
            film::run(&e, &l)
        };
        if let Err(e) = std::thread::Builder::new().name("wallpaper".into()).spawn(work) {
            eprintln!("wallpaper: {e}")
        }
        Self { folder, link }
    }
}

/// Closes the hidden windows of Wallpaper Engine this app has opened, as it ends.
pub fn close_all() {
    #[cfg(windows)]
    film::sweep(true)
}

#[cfg(windows)]
mod film {
    use super::*;
    use std::{os::windows::process::CommandExt, process::Command};
    use windows::{
        core::{factory, Interface, BOOL, GUID, HSTRING, PWSTR},
        Graphics::{
            Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem},
            DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
        },
        Win32::{
            Foundation::{CloseHandle, HMODULE, HWND, LPARAM, WPARAM},
            Graphics::{Direct3D::*, Direct3D11::*, Dxgi::IDXGIDevice},
            Media::MediaFoundation::*,
            System::{
                Com::StructuredStorage::PROPVARIANT,
                ProcessStatus::EnumProcesses,
                Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION},
                WinRT::{
                    Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess},
                    Graphics::Capture::IGraphicsCaptureItemInterop,
                    RoInitialize, RO_INIT_MULTITHREADED,
                },
            },
            UI::WindowsAndMessaging::*,
        },
    };
    type Res<T> = windows::core::Result<T>;
    /// What the names of the hidden windows begin with. The number of this process follows.
    const NAME: &str = "Onda wallpaper ";
    const FOREVER: Duration = Duration::from_secs(1 << 32);

    pub fn run(e: &Entry, link: &Link) {
        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
        }
        while !link.stopped() {
            let done = match e.kind {
                Kind::Video => video(&e.file, link),
                _ => scene(&e.file, link),
            };
            if let Err(e) = done {
                eprintln!("wallpaper: {e}");
                // The preview stays. Wallpaper Engine may still be on its way.
                for _ in 0..50 {
                    if link.stopped() {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(100))
                }
            }
        }
    }
    fn device() -> Res<(ID3D11Device, ID3D11DeviceContext)> {
        let (mut dev, mut ctx) = (None, None);
        let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT;
        unsafe { D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), flags, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx))? }
        let (dev, ctx) = (dev.unwrap(), ctx.unwrap());
        // Media Foundation uses it from threads of its own.
        unsafe {
            let _ = dev.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
        }
        Ok((dev, ctx))
    }
    /// Copies rows that may have more bytes than pixels, or go upwards. Nothing is see-through.
    unsafe fn rows(from: *const u8, pitch: isize, w: u32, h: u32) -> Frame {
        let line = w as usize * 4;
        let mut bgra = Vec::with_capacity(line * h as usize);
        for y in 0..h as isize {
            bgra.extend_from_slice(std::slice::from_raw_parts(from.offset(y * pitch), line))
        }
        bgra.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        Frame { w, h, bgra }
    }

    // ----- videos -----

    /// No larger than Full HD. It lies behind everything, and each picture is copied.
    pub fn fit(w: u32, h: u32) -> (u32, u32) {
        let k = (1920. / w.max(1) as f32).min(1200. / h.max(1) as f32).min(1.);
        (((w as f32 * k) as u32 & !1).max(2), ((h as f32 * k) as u32 & !1).max(2))
    }
    fn open(path: &Path, on_card: bool) -> Res<(IMFSourceReader, u32, u32)> {
        const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
        unsafe {
            let mut attrs = None;
            MFCreateAttributes(&mut attrs, 3)?;
            let attrs = attrs.unwrap();
            // Also makes it smaller, and RGB of it.
            attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
            if on_card {
                let (mut token, mut manager) = (0, None);
                MFCreateDXGIDeviceManager(&mut token, &mut manager)?;
                let manager = manager.unwrap();
                manager.ResetDevice(&device()?.0, token)?;
                attrs.SetUnknown(&MF_SOURCE_READER_D3D_MANAGER, &manager)?;
                attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?
            }
            let reader = MFCreateSourceReaderFromURL(&HSTRING::from(path), &attrs)?;
            // The sound of a wallpaper would lie over the music.
            reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
            reader.SetStreamSelection(VIDEO, true)?;
            let size = reader.GetNativeMediaType(VIDEO, 0)?.GetUINT64(&MF_MT_FRAME_SIZE)?;
            let (w, h) = fit((size >> 32) as u32, size as u32);
            let mt = MFCreateMediaType()?;
            mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            mt.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
            mt.SetUINT64(&MF_MT_FRAME_SIZE, (w as u64) << 32 | h as u64)?;
            reader.SetCurrentMediaType(VIDEO, None, &mt)?;
            let size = reader.GetCurrentMediaType(VIDEO)?.GetUINT64(&MF_MT_FRAME_SIZE)?;
            Ok((reader, (size >> 32) as u32, size as u32))
        }
    }
    struct Media;
    impl Drop for Media {
        fn drop(&mut self) {
            unsafe {
                let _ = MFShutdown();
            }
        }
    }
    fn video(path: &Path, link: &Link) -> Res<()> {
        unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL)? }
        let _media = Media;
        // The first picture tells whether the graphics card can do it.
        match play(open(path, true), link) {
            Err(e) if !link.stopped() => {
                eprintln!("wallpaper: without the graphics card, {e}");
                play(open(path, false), link)
            }
            done => done,
        }
    }
    fn play(reader: Res<(IMFSourceReader, u32, u32)>, link: &Link) -> Res<()> {
        let (reader, w, h) = reader?;
        let (mut start, mut last, mut any) = (Instant::now(), i64::MIN / 2, false);
        while !link.stopped() {
            let (mut flags, mut at, mut sample) = (0, 0, None);
            unsafe { reader.ReadSample(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32, 0, None, Some(&mut flags), Some(&mut at), Some(&mut sample))? }
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                if !any {
                    return Err(MF_E_INVALID_FILE_FORMAT.into());
                }
                // From the beginning again.
                unsafe { reader.SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::from(0i64))? }
                (start, last, any) = (Instant::now(), i64::MIN / 2, false);
                continue;
            }
            let Some(sample) = sample else { continue };
            // Times are in tenths of a microsecond.
            if at - last < FRAME.as_nanos() as i64 / 100 - 20_000 {
                continue;
            }
            last = at;
            any = true;
            let frame = unsafe {
                let buf = sample.ConvertToContiguousBuffer()?;
                let plane = buf.cast::<IMF2DBuffer>()?;
                let (mut data, mut pitch) = (std::ptr::null_mut(), 0);
                plane.Lock2D(&mut data, &mut pitch)?;
                let frame = rows(data, pitch as isize, w, h);
                plane.Unlock2D()?;
                frame
            };
            let due = Duration::from_nanos(at.max(0) as u64 * 100);
            let late = !link.wanted(Duration::ZERO) && {
                let since = Instant::now();
                link.wanted(FOREVER);
                since.elapsed() > FRAME * 2
            };
            let now = start.elapsed();
            if late || now > due + Duration::from_millis(400) {
                // Nobody looked for a while, so it goes on from here.
                start = Instant::now().checked_sub(due).unwrap_or(start)
            } else {
                std::thread::sleep(due.saturating_sub(now).min(Duration::from_millis(500)))
            }
            if !link.stopped() {
                link.put(frame)
            }
        }
        Ok(())
    }

    // ----- scenes and websites -----

    /// The program of Wallpaper Engine that runs. It is not started here: that would also change
    /// the desktop.
    pub fn engine() -> Option<PathBuf> {
        let (mut ids, mut used) = (vec![0u32; 4096], 0);
        unsafe { EnumProcesses(ids.as_mut_ptr(), (ids.len() * 4) as u32, &mut used).ok()? }
        ids[..used as usize / 4].iter().find_map(|id| unsafe {
            let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, *id).ok()?;
            let (mut name, mut len) = ([0u16; 1024], 1024);
            let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_FORMAT(0), PWSTR(name.as_mut_ptr()), &mut len);
            let _ = CloseHandle(p);
            ok.ok()?;
            let path = PathBuf::from(String::from_utf16_lossy(&name[..len as usize]));
            let file = path.file_name()?.to_str()?.to_lowercase();
            matches!(file.as_str(), "wallpaper64.exe" | "wallpaper32.exe").then_some(path)
        })
    }
    fn find(name: &str) -> Option<HWND> {
        unsafe { FindWindowW(None, &HSTRING::from(name)).ok() }
    }
    fn close(h: HWND) {
        // Its own command closes the wallpapers of the desktop, too, if it does not know the name.
        unsafe {
            let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
    /// Closes hidden windows: `own` ones, or those of an app that did not come to do it.
    pub fn sweep(own: bool) {
        unsafe extern "system" fn each(h: HWND, own: LPARAM) -> BOOL {
            let mut name = [0u16; 64];
            let n = GetWindowTextW(h, &mut name) as usize;
            let name = String::from_utf16_lossy(&name[..n]);
            if let Some(id) = name.strip_prefix(NAME).and_then(|r| r.split('-').next()?.parse::<u32>().ok()) {
                let ours = id == std::process::id();
                let gone = || match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) {
                    Ok(p) => {
                        let _ = CloseHandle(p);
                        false
                    }
                    Err(_) => true,
                };
                if if own.0 != 0 { ours } else { !ours && gone() } {
                    close(h)
                }
            }
            true.into()
        }
        unsafe {
            let _ = EnumWindows(Some(each), LPARAM(own as isize));
        }
    }
    /// Silences the window `name` alone. The rules for this argument are its own, so it is not quoted.
    /// Waits for it, so that it never comes after the window is gone and means another one.
    fn hush(exe: &Path, name: &str) {
        if find(name).is_none() {
            return;
        }
        let _ = Command::new(exe).raw_arg(format!(r#"-control applyProperties -properties RAW~({{"volume":0}})~END -location "{name}""#)).status();
    }
    fn reap(mut child: std::process::Child) {
        std::thread::spawn(move || child.wait());
    }
    struct Hidden(HWND);
    impl Drop for Hidden {
        fn drop(&mut self) {
            close(self.0)
        }
    }
    /// Beyond the right edge of all screens.
    fn beyond() -> i32 {
        unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) + GetSystemMetrics(SM_CXVIRTUALSCREEN) + 200 }
    }
    fn scene(project: &Path, link: &Link) -> Res<()> {
        static SWEPT: std::sync::Once = std::sync::Once::new();
        static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        SWEPT.call_once(|| sweep(false));
        // Not before somebody looks.
        if !link.wanted(FOREVER) {
            return Ok(());
        }
        let exe = engine();
        link.missing.store(exe.is_none(), Ordering::Relaxed);
        let Some(exe) = exe else { return Err(windows::core::Error::new(windows::Win32::Foundation::E_FAIL, "Wallpaper Engine does not run")) };
        let name = format!("{NAME}{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let size = ["-width", "1920", "-height", "1080", "-y", "0", "-borderless", "-x"];
        let file = project.to_string_lossy().replace('\\', "/");
        let opened = Command::new(&exe).args(["-control", "openWallpaper", "-file", &file, "-playInWindow", &name]).args(size).arg(beyond().to_string()).spawn();
        reap(opened.map_err(|_| windows::core::Error::from(windows::Win32::Foundation::E_ACCESSDENIED))?);
        let since = Instant::now();
        let window = loop {
            if let Some(h) = find(&name) {
                break Hidden(h);
            }
            // Also when it is over meanwhile, or the window would stay.
            if since.elapsed() > Duration::from_secs(12) {
                return Err(windows::core::Error::new(windows::Win32::Foundation::E_FAIL, "no window"));
            }
            std::thread::sleep(Duration::from_millis(25))
        };
        hush(&exe, &name);
        unsafe {
            // Not in the taskbar, and not among the windows Alt+Tab goes through.
            let _ = ShowWindow(window.0, SW_HIDE);
            let style = GetWindowLongPtrW(window.0, GWL_EXSTYLE) | (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE).0 as isize;
            SetWindowLongPtrW(window.0, GWL_EXSTYLE, style);
            let _ = ShowWindow(window.0, SW_SHOWNOACTIVATE);
        }
        film(&window, link, || hush(&exe, &name))
    }
    fn film(window: &Hidden, link: &Link, hush: impl Fn()) -> Res<()> {
        let (dev, ctx) = device()?;
        let shared: IDirect3DDevice = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dev.cast::<IDXGIDevice>()?)?.cast()? };
        let item: GraphicsCaptureItem = unsafe { factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?.CreateForWindow(window.0)? };
        let size = item.Size()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&shared, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, size)?;
        let session = pool.CreateCaptureSession(&item)?;
        let _ = session.SetIsCursorCaptureEnabled(false);
        let _ = session.SetIsBorderRequired(false);
        session.StartCapture()?;
        let (began, mut hushed, mut due) = (Instant::now(), 0, Instant::now());
        let mut copy: Option<(ID3D11Texture2D, D3D11_TEXTURE2D_DESC)> = None;
        let done = loop {
            if link.stopped() {
                break Ok(());
            }
            if !unsafe { IsWindow(Some(window.0)) }.as_bool() {
                break Err(windows::core::Error::new(windows::Win32::Foundation::E_FAIL, "Wallpaper Engine closed the window"));
            }
            // Large ones take a while to load, and their sound comes last.
            if hushed < 4 && began.elapsed() > Duration::from_millis([300, 1000, 2500, 6000][hushed]) {
                hushed += 1;
                hush()
            }
            // Hidden for long, it costs too much. It opens again later. The first ones are dark.
            if began.elapsed() > Duration::from_millis(600) && !link.wanted(Duration::from_secs(4)) {
                break Ok(());
            }
            std::thread::sleep(due.saturating_duration_since(Instant::now()).max(Duration::from_millis(3)));
            let mut newest = None;
            while let Ok(f) = pool.TryGetNextFrame() {
                newest = Some(f)
            }
            let Some(f) = newest.filter(|_| began.elapsed() > Duration::from_millis(600)) else { continue };
            due = Instant::now() + FRAME;
            let frame = unsafe {
                let tex: ID3D11Texture2D = f.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()?;
                let mut d = D3D11_TEXTURE2D_DESC::default();
                tex.GetDesc(&mut d);
                if copy.as_ref().is_none_or(|c| (c.1.Width, c.1.Height) != (d.Width, d.Height)) {
                    (d.Usage, d.BindFlags, d.CPUAccessFlags, d.MiscFlags) = (D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32, 0);
                    let mut t = None;
                    dev.CreateTexture2D(&d, None, Some(&mut t))?;
                    copy = Some((t.unwrap(), d))
                }
                let (to, d) = copy.as_ref().unwrap();
                ctx.CopyResource(to, &tex);
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                ctx.Map(to, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                let frame = rows(m.pData as _, m.RowPitch as isize, d.Width, d.Height);
                ctx.Unmap(to, 0);
                frame
            };
            link.put(frame)
        };
        let _ = session.Close();
        let _ = pool.Close();
        done
    }
}

/// What the window keeps of it.
#[derive(Default)]
pub struct Wall {
    run: Option<Run>,
    shown: Option<(ImageId, f32)>,
    pub picker: Option<Picker>,
}
impl Wall {
    /// Drops the picture and stops what makes it.
    pub fn release(&mut self, ctx: &mut Context) {
        self.run = None;
        if let Some((id, _)) = self.shown.take() {
            ctx.remove_image(id)
        }
    }
}
/// The list to choose from.
pub struct Picker {
    opened: f64,
    closing: Option<f64>,
    query: String,
    all: Option<Vec<Entry>>,
    found: mpsc::Receiver<Found>,
    thumbs: HashMap<PathBuf, ImageId>,
    over: Arc<AtomicBool>,
}
impl Drop for Picker {
    fn drop(&mut self) {
        self.over.store(true, Ordering::Relaxed)
    }
}
enum Found {
    All(Vec<Entry>),
    Thumb(PathBuf, Vec<u8>),
}

impl Wall {
    /// Ends what makes the pictures. The last one stays.
    pub fn pause(&mut self) {
        self.run = None
    }
}
impl Desk {
    /// The picture of now, if there is one. Whoever asks for it keeps it moving.
    fn wall(&mut self, ctx: &mut Context) -> Option<(ImageId, f32)> {
        let want = &self.extra.wallpaper;
        if want.place == Place::Off || want.folder.as_os_str().is_empty() {
            self.v.wall.release(ctx);
            return None;
        }
        if self.boosts() {
            // The last picture stays, and nothing makes new ones.
            return self.v.wall.shown;
        }
        // Like the living background, it rests while another window is in front.
        let still = self.extra.reduce || ctx.theme.reduce_motion || self.eco() || !ctx.input.focused;
        let wall = &mut self.v.wall;
        if wall.run.as_ref().is_none_or(|r| r.folder != want.folder) {
            wall.run = Some(Run::start(want.folder.clone(), ctx.waker(), still))
        }
        let link = &wall.run.as_ref()?.link;
        link.still.store(still, Ordering::Relaxed);
        if let Some(f) = link.next.lock().unwrap().take() {
            let aspect = f.w as f32 / f.h.max(1) as f32;
            if let Some(id) = ctx.upload_bgra(wall.shown.map(|s| s.0), f.w, f.h, f.bgra) {
                wall.shown = Some((id, aspect))
            }
        }
        wall.shown
    }
    fn paint_wall(&self, p: &mut Painter, a: Rect, (id, aspect): (ImageId, f32)) {
        let look = &self.extra.wallpaper;
        let shown = p.opacity;
        p.image(a, 0., id, fill_uv(aspect, a), WHITE);
        p.blur(a, 0., look.blur * 40. * shown);
        p.fill(a, 0., Color::black(look.dim))
    }
    /// Behind the whole app. `false` if there is nothing to show there.
    pub fn wall_everywhere(&mut self, ctx: &mut Context) -> bool {
        if self.extra.wallpaper.place != Place::Everywhere {
            return false;
        }
        let Some(wall) = self.wall(ctx) else { return false };
        let a = ctx.screen;
        self.paint_wall(&mut ctx.background(), a, wall);
        true
    }
    /// Behind the big player, as far as that is open.
    pub fn wall_player(&mut self, ctx: &mut Context, shown: f32) {
        let there = self.extra.wallpaper.place == Place::Everywhere && !css::spotify();
        if there || shown < 0.002 {
            return;
        }
        if let Some(wall) = self.wall(ctx) {
            let a = ctx.screen;
            let mut p = ctx.background();
            p.opacity *= shown;
            self.paint_wall(&mut p, a, wall)
        }
    }
    /// On the page with the lyrics, which has a color of its own otherwise.
    pub fn wall_page(&mut self, ui: &mut Ui, a: Rect, corner: f32) -> bool {
        let Some(wall) = self.wall(ui.ctx) else { return false };
        let mask = ui.painter().add_mask(a, corner, false, Default::default());
        let old = std::mem::replace(&mut ui.mask, mask);
        self.paint_wall(&mut ui.painter(), a, wall);
        ui.mask = old;
        true
    }

    // ----- choosing -----

    pub fn choose_wallpaper(&mut self, ctx: &mut Context) {
        let (tx, found) = mpsc::channel();
        let over = Arc::new(AtomicBool::new(false));
        let (stop, wake) = (over.clone(), ctx.waker());
        std::thread::spawn(move || {
            let all = installed();
            let pictures: Vec<_> = all.iter().filter_map(|e| Some((e.folder.clone(), e.preview.clone()?))).collect();
            let say = |f| {
                let ok = tx.send(f).is_ok();
                if let Some(w) = &wake {
                    w.wake()
                }
                ok
            };
            say(Found::All(all));
            for (folder, path) in pictures {
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                if let Some(p) = preview(&path, Some(THUMB)) {
                    if !say(Found::Thumb(folder, p.into_raw())) {
                        return;
                    }
                }
            }
        });
        ctx.close_popups();
        self.v.wall.picker = Some(Picker { opened: ctx.time, closing: None, query: String::new(), all: None, found, thumbs: HashMap::new(), over });
        ctx.request_repaint()
    }
    pub fn close_wallpapers(&mut self, now: f64) -> bool {
        self.v.wall.picker.as_mut().is_some_and(|p| {
            p.closing.get_or_insert(now);
            true
        })
    }
    pub fn wallpaper_dialog(&mut self, ctx: &mut Context) {
        let Some(mut d) = self.v.wall.picker.take() else { return };
        let (now, reduce) = (ctx.time, self.extra.reduce);
        let t = match d.closing {
            Some(_) if reduce => 0.,
            None if reduce => 1.,
            Some(at) => (1. - stage::phase(now, at, 0.2)).clamp(0., 1.),
            None => stage::phase(now, d.opened, 0.24),
        };
        if d.closing.is_some() && t <= 0.001 {
            for id in d.thumbs.values() {
                ctx.remove_image(*id)
            }
            return;
        }
        if t < 1. {
            ctx.request_repaint()
        }
        for f in d.found.try_iter().take(12) {
            match f {
                Found::All(all) => d.all = Some(all),
                Found::Thumb(folder, rgba) => {
                    let id = ctx.add_image(THUMB.0, THUMB.1, rgba);
                    if let Some(old) = d.thumbs.insert(folder, id) {
                        ctx.remove_image(old)
                    }
                    ctx.request_repaint()
                }
            }
        }
        let screen = ctx.screen;
        let area = Rect::from_center_size(screen.center(), vec2((screen.width() - 48.).min(860.), (screen.height() - 48.).min(660.)));
        let block = ctx.layer(Id::new("wallpaper-scrim"), Order::Modal);
        ctx.interact(Id::new("wallpaper-block"), screen, screen, block, Sense::Click);
        // Not much, so that the chosen one is seen behind it.
        ctx.painter(block, screen).fill(screen, 0., Color::black(0.3 * t));
        let mut close = d.closing.is_none() && ctx.pressed_outside(area) || ctx.input.take_key(Key::Escape);
        ctx.clear_focus_list();
        Panel::new(("wallpaper-dialog", d.opened.to_bits()), quick::swell(area, t, d.closing.is_none())).presence(t).order(Order::Popup).padding(22.).corner(30.).show(ctx, |ui| {
            ui.opacity = t;
            ui.spacing = 0.;
            close |= self.wallpaper_rows(ui, &mut d)
        });
        if close && d.closing.is_none() {
            d.closing = Some(now)
        }
        self.v.wall.picker = Some(d)
    }
    fn wallpaper_rows(&mut self, ui: &mut Ui, d: &mut Picker) -> bool {
        let head = row(ui, 38.);
        mark_heading(ui, head, tr("Live wallpaper"));
        text(ui, sub(head, 0., 0., head.width() - 48., 38.), tr("Live wallpaper"), 22., Weight::Bold, WHITE);
        let close = icon(ui, "wallpaper-close", sub(head, head.width() - 38., 0., 38., 38.), Icon::Close, tr("Close"), false);
        ui.space(8.);
        let was = self.extra.wallpaper.clone();
        // Where it is shown, and next to it a field to search in.
        let widths = Place::ALL.map(|p| button_width(ui, tr(p.1), 13., 26., 0.));
        let taken = widths.iter().sum::<f32>() + 12.;
        let wide = ui.available_width() > taken + 240.;
        let a = row(ui, if wide { 38. } else { 78. });
        let mut x = 0.;
        for ((place, name), w) in Place::ALL.into_iter().zip(widths) {
            if chip(ui, ("place", name), sub(a, x, 4., w, 30.), tr(name), 13., was.place == place) {
                self.extra.wallpaper.place = place
            }
            x += w + 6.
        }
        let field = if wide { sub(a, a.width() - 220., 1., 220., 36.) } else { sub(a, 0., 41., a.width(), 36.) };
        self.v.editing |= ui.in_rect("wallpaper-search", field, |ui| ui.add(TextEdit::new(&mut d.query).search().hint(tr("Search wallpapers")).width(field.width())).focused);
        if was.place != Place::Off {
            let a = row(ui, 40.);
            let half = (a.width() - 12.) * 0.5;
            // The flat surfaces of the Spotify version blur nothing.
            for (n, name, range) in [(0, "Dim", 0. ..=0.9), (1, "Blur", 0. ..=1.)].into_iter().take(if css::spotify() { 1 } else { 2 }) {
                let look = &self.extra.wallpaper;
                let value = [look.dim, look.blur][n];
                let b = sub(a, n as f32 * (half + 12.) - 10., 2., half + 10., 36.);
                let new = ui.in_rect(name, b, |ui| self.sound_slider(ui, name, value, range, 0.01, format!("{:.0}%", value * 100.), true));
                if let Some(v) = new {
                    let look = &mut self.extra.wallpaper;
                    *[&mut look.dim, &mut look.blur][n] = v
                }
            }
        }
        let say = |ui: &mut Ui, s: &str| {
            let l = ui.layout_text(s, &TextStyle::new(13.).wrap(ui.available_width()));
            let a = row(ui, l.size.y + 10.);
            ui.painter().text(a.min + vec2(0., 2.), &l, muted_color())
        };
        if self.v.wall.run.as_ref().is_some_and(|r| r.link.missing.load(Ordering::Relaxed)) {
            say(ui, tr("Start Wallpaper Engine to see this one move. Until then its preview is shown."));
            ui.ctx.request_repaint_after(Duration::from_secs(1))
        } else if was.place != Place::Off && (self.extra.eco || self.extra.reduce) {
            say(ui, tr("It stands still while energy is saved or movement is reduced."))
        } else if was.place == Place::Everywhere && css::spotify() {
            say(ui, tr("In the Spotify version it is shown behind the big player and the lyrics."))
        } else {
            say(ui, tr("Moving wallpapers use more of the graphics card, scenes the most."))
        }
        let query = d.query.trim().to_lowercase();
        let shown: Vec<&Entry> = d.all.iter().flatten().filter(|e| e.title.to_lowercase().contains(&query)).collect();
        let rest = ui.available();
        if shown.is_empty() {
            let words = match &d.all {
                None => tr("Looking for wallpapers…"),
                Some(all) if all.is_empty() => tr("No wallpapers found. Get Wallpaper Engine on Steam, and a few wallpapers in it."),
                _ => tr("No wallpaper has this name."),
            };
            let l = ui.layout_text(words, &TextStyle::new(15.).wrap(rest.width().min(420.)).align(TextAlign::Center));
            ui.painter().text(rest.center() - l.size * 0.5, &l, muted_color())
        } else {
            let mut picked = None;
            let columns = ((rest.width() + 12.) / 190.).floor().max(2.);
            let w = (rest.width() - 12. * (columns - 1.)) / columns;
            let (tall, step) = (w * 9. / 16., w * 9. / 16. + 38.);
            ScrollArea::new().id("wallpapers").height(rest.height()).fade(8., 20.).show(ui, |ui| {
                ui.spacing = 0.;
                ui.space(6.);
                for line in shown.chunks(columns as usize) {
                    let a = row(ui, step);
                    // Rows out of sight still take their place.
                    if !a.intersects(&ui.clip) {
                        continue;
                    }
                    for (n, e) in line.iter().enumerate() {
                        let b = sub(a, n as f32 * (w + 12.), 0., w, tall);
                        let on = was.folder == e.folder && was.place != Place::Off;
                        let (r, h) = hit(ui, ("wallpaper", &e.folder), b, &e.title);
                        let mut p = ui.painter();
                        p.fill(b, 12., Color::white(0.08));
                        if let Some(id) = d.thumbs.get(&e.folder) {
                            p.image(b, 12., *id, UV, WHITE)
                        }
                        p.fill(b, 12., Color::white(0.1 * h));
                        if on {
                            p.stroke(b, 12., 2.5, accent_color())
                        }
                        drop(p);
                        let kind = tr(match e.kind {
                            Kind::Video => "Video",
                            Kind::Scene => "Scene",
                            Kind::Web => "Website",
                        });
                        let kw = ui.ctx.measure(kind, 11., Weight::Semibold).x + 14.;
                        let k = sub(b, b.width() - kw - 7., 7., kw, 19.);
                        ui.painter().fill(k, 9.5, Color::black(0.62));
                        center(ui, k, kind, 11., Weight::Semibold, Color::white(0.92));
                        text(ui, sub(b, 2., tall + 3., w - 4., 22.), &e.title, 12.5, Weight::Medium, if on { accent_color() } else { WHITE });
                        if r.clicked() {
                            picked = Some(e.folder.clone())
                        }
                    }
                }
            });
            if let Some(folder) = picked {
                let look = &mut self.extra.wallpaper;
                look.folder = folder;
                if look.place == Place::Off {
                    look.place = Place::Player
                }
                // Another background would hide it behind the lyrics.
                self.extra.lyric_look.back = Default::default()
            }
        }
        let slid = std::mem::take(&mut self.v.sound_unsaved);
        let look = &self.extra.wallpaper;
        if slid || (look.place, &look.folder) != (was.place, &was.folder) {
            self.save()
        }
        if self.extra.wallpaper != was {
            ui.ctx.request_repaint()
        }
        close
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn folder(name: &str, json: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("onda-wall-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("project.json"), json).unwrap();
        std::fs::write(dir.join("a.mp4"), b"x").unwrap();
        dir
    }
    #[test]
    fn projects_are_read_and_strangers_stay_in_their_folder() {
        let ok = folder("ok", "\u{feff}{\"type\":\"Video\",\"file\":\"a.mp4\",\"title\":\" Sea\\n \",\"contentrating\":\"Everyone\"}");
        let e = entry(&ok).unwrap();
        assert_eq!((e.title.as_str(), e.kind, e.file), ("Sea", Kind::Video, ok.join("a.mp4")));
        for (n, json) in [
            r#"{"type":"video","file":"../ok/a.mp4"}"#,
            r#"{"type":"video","file":"C:\\Windows\\win.ini"}"#,
            r#"{"type":"application","file":"a.mp4"}"#,
            r#"{"type":"scene","contentrating":"Mature"}"#,
            r#"{"preset":{}}"#,
            "no json",
        ]
        .iter()
        .enumerate()
        {
            let dir = folder(&n.to_string(), json);
            assert!(entry(&dir).is_none(), "{json}");
            std::fs::remove_dir_all(dir).unwrap()
        }
        std::fs::remove_dir_all(ok).unwrap()
    }
    #[test]
    fn steam_folders_are_found() {
        let list = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t\t\"label\"\t\t\"\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\Games\"\n\t}\n}";
        assert_eq!(libraries(list), [PathBuf::from("C:\\Program Files (x86)\\Steam"), PathBuf::from("D:\\Games")]);
        assert!(libraries("").is_empty());
    }
    #[test]
    fn it_is_off_until_it_is_chosen() {
        assert_eq!(serde_json::from_str::<Wallpaper>("{}").unwrap().place, Place::Off);
        let own = Wallpaper { place: Place::Everywhere, folder: "a/b".into(), dim: 0.2, blur: 1. };
        assert_eq!(serde_json::from_str::<Wallpaper>(&serde_json::to_string(&own).unwrap()).unwrap(), own);
    }
    #[cfg(windows)]
    #[test]
    fn large_videos_get_smaller() {
        assert_eq!(film::fit(3840, 2160), (1920, 1080));
        assert_eq!(film::fit(1280, 721), (1280, 720));
        assert_eq!(film::fit(1080, 1920), (674, 1200));
    }
    /// With real ones: `WALLPAPER` names their folders, with `;` between them.
    #[cfg(windows)]
    #[test]
    #[ignore = "needs WALLPAPER, and Wallpaper Engine for scenes"]
    fn real_ones_move() {
        for dir in std::env::var("WALLPAPER").unwrap().split(';') {
            let run = Run::start(dir.into(), None, false);
            let (since, mut n, mut different, mut last, mut size) = (Instant::now(), 0, HashSet::new(), None, (0, 0));
            while since.elapsed() < Duration::from_secs(7) {
                if let Some(f) = run.link.next.lock().unwrap().take() {
                    n += 1;
                    size = (f.w, f.h);
                    different.insert(f.bgra.iter().step_by(1009).fold(0u64, |a, b| a.wrapping_mul(31) + *b as u64));
                    last = Some(f)
                }
                std::thread::sleep(Duration::from_millis(4))
            }
            println!("{dir}: {n} pictures, {} different, {size:?}, {:?}", different.len(), entry(Path::new(dir)).map(|e| e.kind));
            if let (Ok(out), Some(mut f)) = (std::env::var("LAB_OUT"), last) {
                f.bgra.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
                let name = Path::new(dir).file_name().unwrap().to_string_lossy().into_owned();
                image::save_buffer(Path::new(&out).join(format!("real-{name}.png")), &f.bgra, f.w, f.h, image::ColorType::Rgba8).unwrap()
            }
            drop(run);
            std::thread::sleep(Duration::from_millis(700));
        }
    }
}
