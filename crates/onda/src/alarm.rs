//! Wakes with music that gets louder slowly. The computer has to be on and Onda has to run.
use super::*;
use library::settings_hit_any;

/// How many seconds it takes to be as loud as usual.
const RAMP: f32 = 120.;
/// So late it still rings, in minutes: the computer may have slept.
const LATE: i64 = 10;
/// It is never quieter than this at the end, or nobody would wake.
const LEAST: f32 = 0.3;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Alarm {
    pub on: bool,
    /// Minutes after midnight.
    pub at: u32,
    /// Monday is the first bit. None means once.
    pub days: u8,
    /// Address and name of a list. Empty is the liked songs.
    pub list: (String, String),
    /// The minute since 1970, by the clock on the wall, up to which it has rung or was set.
    pub done: i64,
}
impl Default for Alarm {
    fn default() -> Self {
        Self { on: false, at: 7 * 60, days: 0, list: Default::default(), done: 0 }
    }
}
/// The alarm while it gets louder.
pub struct Ringing {
    since: Instant,
    /// How loud it was before.
    pub to: f32,
    set: f32,
    started: bool,
}
impl Alarm {
    /// The minute at which it rings next, after `from`.
    fn next(&self, from: i64) -> i64 {
        let today = from.div_euclid(1440);
        (today..today + 9)
            // 1970 began on a Thursday.
            .filter(|day| self.days == 0 || self.days >> (day + 3).rem_euclid(7) & 1 == 1)
            .map(|day| day * 1440 + self.at as i64)
            .find(|at| *at > from)
            .unwrap_or(i64::MAX)
    }
    /// Whether it rings now. Remembers that it did.
    fn due(&mut self, now: i64) -> bool {
        if !self.on {
            return false;
        }
        let at = self.next(self.done.max(now - 1440));
        if at > now {
            return false;
        }
        self.done = now;
        // One that was missed by far waits for the next time.
        let rings = now - at <= LATE;
        self.on = self.days != 0;
        rings
    }
}
/// Minutes since 1970 by the clock on the wall.
fn wall() -> i64 {
    (session::now_ms() / 60_000) as i64 + native::minutes_ahead() as i64
}

impl Desk {
    pub fn set_alarm(&mut self, change: impl FnOnce(&mut Alarm)) {
        change(&mut self.extra.alarm);
        // What is set now does not ring for a time that is over.
        self.extra.alarm.done = wall();
        self.save()
    }
    /// Runs every moment, also while the window is hidden.
    pub fn alarm_poll(&mut self, ctx: Option<&mut Context>) {
        if self.extra.alarm.on {
            let mut alarm = self.extra.alarm.clone();
            let rings = alarm.due(wall());
            if alarm != self.extra.alarm {
                self.extra.alarm = alarm;
                self.save()
            }
            if rings {
                self.ring();
                if let Some(ctx) = ctx {
                    ctx.toast(Some(Icon::Clock), tr("Good morning! Your alarm is playing."))
                }
            }
        }
        let Some(r) = &mut self.v.ringing else { return };
        let part = (r.since.elapsed().as_secs_f32() / RAMP).min(1.);
        r.started |= self.local.is_playing();
        // Whoever turns it, pauses it or lets another device play knows best.
        let turned = r.since.elapsed().as_secs() > 2 && (self.local.volume - r.set).abs() > 0.03;
        let stopped = r.started && self.local.paused;
        if turned || stopped {
            let to = r.to;
            self.v.ringing = None;
            if stopped {
                self.player.set_volume(to)
            }
            return;
        }
        let next = 0.04 + (r.to - 0.04) * part * part;
        if (next - r.set).abs() > 0.01 || part >= 1. {
            r.set = next;
            self.player.set_volume(next)
        }
        if part >= 1. {
            self.v.ringing = None
        }
    }
    fn ring(&mut self) {
        let to = self.local.volume.max(LEAST);
        self.v.ringing = Some(Ringing { since: Instant::now(), to, set: 0.04, started: false });
        self.player.set_volume(0.04);
        // The computer itself wakes the listener, not a phone that played last.
        if self.local.is_playing() {
            return;
        }
        let list = self.extra.alarm.list.0.clone();
        self.v.sleep = None;
        self.v.restore = None;
        let route = Route::item(if list.is_empty() { LIKED } else { &list });
        // What failed last evening may work now.
        self.errors.remove(&route);
        self.v.waking = Some((route, Instant::now()));
    }
    /// Plays the list of the alarm as soon as it is loaded.
    pub fn wake_poll(&mut self) {
        let Some((route, since)) = self.v.waking.clone() else { return };
        if self.errors.contains_key(&route) || since.elapsed() > Duration::from_secs(45) {
            // Without a connection what was there last is better than silence.
            self.v.waking = None;
            if self.local.now_playing.is_some() && !self.local.is_playing() {
                self.player.toggle_pause()
            }
            return;
        }
        self.ensure(&route);
        let Some(page) = self.pages.get(&route).cloned() else { return };
        self.v.waking = None;
        if let Some((name, uri, songs)) = page.playback() {
            let first = session::now_ms() as usize % songs.len().max(1);
            self.start(name, uri, songs, first)
        }
    }
    pub fn alarm_settings(&mut self, ui: &mut Ui, q: &str, note: &dyn Fn(&mut Ui, &str)) {
        if !settings_hit_any(q, &["Music alarm", "Alarm time", "Days", "Wake with"]) {
            return;
        }
        let was = self.extra.alarm.clone();
        if self.setting_switch(ui, tr("Music alarm"), was.on) {
            self.set_alarm(|a| a.on ^= true)
        }
        note(ui, tr("Wakes you with music that gets louder over two minutes. The computer must be on and awake, and Onda must be running. It may be hidden in the tray."));
        if !was.on {
            return;
        }
        if let Some(b) = self.setting(ui, tr("Alarm time")) {
            let half = (b.width() - 14.) * 0.5;
            let (mut hour, mut minute) = ((was.at / 60) as usize, (was.at % 60 / 5) as usize);
            let hours: Vec<String> = (0..24).map(|h| format!("{h:02}")).collect();
            let minutes: Vec<String> = (0..12).map(|m| format!("{:02}", m * 5)).collect();
            let (hours, minutes): (Vec<&str>, Vec<&str>) = (hours.iter().map(String::as_str).collect(), minutes.iter().map(String::as_str).collect());
            let one = ui.in_rect("alarm-hour", sub(b, 0., 0., half, b.height()), |ui| ComboBox::new(&mut hour, &hours).width(half).max_height(240.).show(ui));
            center(ui, sub(b, half, 0., 14., b.height()), ":", 15., Weight::Bold, text_color());
            let two = ui.in_rect("alarm-minute", sub(b, half + 14., 0., half, b.height()), |ui| ComboBox::new(&mut minute, &minutes).width(half).max_height(240.).show(ui));
            if one || two {
                self.set_alarm(|a| a.at = (hour * 60 + minute * 5) as u32)
            }
        }
        if let Some(b) = self.setting(ui, tr("Days")) {
            const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
            let w = (b.width() - 6. * 4.) / 7.;
            for (n, day) in DAYS.into_iter().enumerate() {
                let c = sub(b, n as f32 * (w + 4.), (b.height() - 28.) * 0.5, w, 28.);
                let on = was.days >> n & 1 == 1;
                let letter: String = tr(day).chars().take(if w > 30. { 2 } else { 1 }).collect();
                if chip(ui, ("alarm-day", n), c, &letter, 12., on) {
                    self.set_alarm(|a| a.days ^= 1 << n)
                }
            }
        }
        if let Some(b) = self.setting(ui, tr("Wake with")) {
            let mut lists = vec![(String::new(), tr("Liked Songs").to_owned())];
            lists.extend(self.library().iter().filter(|i| i.kind == LibraryKind::Playlist).take(80).map(|i| (i.uri.clone(), i.name.clone())));
            if !lists.iter().any(|l| l.0 == was.list.0) {
                lists.push(was.list.clone())
            }
            let mut on = lists.iter().position(|l| l.0 == was.list.0).unwrap_or(0);
            let names: Vec<&str> = lists.iter().map(|l| l.1.as_str()).collect();
            if ui.in_rect("alarm-list", b, |ui| ComboBox::new(&mut on, &names).width(b.width()).max_height(260.).show(ui)) {
                let list = lists.swap_remove(on);
                self.set_alarm(|a| a.list = list)
            }
        }
        let left = was.next(wall()) - wall();
        if was.days == 0 {
            note(ui, &tf("Rings once, in {h} h {m} min.", &[("h", &(left / 60).to_string()), ("m", &(left % 60).to_string())]))
        } else {
            note(ui, &tf("Rings next in {h} h {m} min.", &[("h", &(left / 60).to_string()), ("m", &(left % 60).to_string())]))
        }
    }
}

#[test]
fn it_rings_once_and_on_its_days() {
    // Monday, 5 January 1970, is day 4.
    let monday = 4 * 1440;
    let mut a = Alarm { on: true, at: 420, done: monday + 300, ..Default::default() };
    assert!(!a.due(monday + 419));
    assert!(a.due(monday + 420) && !a.on && !a.due(monday + 421));
    let mut a = Alarm { on: true, at: 420, days: 0b11, done: monday + 500, ..Default::default() };
    assert_eq!(a.next(monday + 500), monday + 1440 + 420);
    assert!(a.due(monday + 1440 + 425) && a.on, "a little late");
    assert!(!a.due(monday + 1440 + 426), "not twice");
    assert_eq!(a.next(monday + 1440 + 426), monday + 7 * 1440 + 420);
    assert!(!a.due(monday + 7 * 1440 + 900) && a.on, "too late");
}
