//! The moving backgrounds of the themes. The GPU paints them; what they look like comes from React
//! Bits (see LICENSE-REACT-BITS.md), and `scenes.rs` holds them in the form of the renderer.
mod scenes;
mod shapes;

use super::*;
use rust_glass::ImageId;
use std::cell::RefCell;

/// What a theme calls them, in the order of [`scenes::SCENES`].
pub const NAMES: [&str; 16] = [
    "onda-black", "midnight-drive", "toxic", "blood-moon", "ultraviolet", "thunder", "frostbite", "gold-rush",
    "lagoon", "peach-soda", "matcha", "moonlight", "pearl", "portal", "meteor", "plasma",
];
/// How the road is seen: only the lower part of its picture, so it does not end in the middle.
const ROAD: (usize, f32) = (1, 1.38);
/// More pixels than these are not painted. The picture is soft, so it may be stretched.
const MOST_PIXELS: f32 = 1600. * 900.;
/// Fewer for those that take the most work for each.
fn most_pixels(scene: usize) -> f32 {
    MOST_PIXELS * match NAMES[scene] {
        "onda-black" => 0.4,
        "ultraviolet" | "thunder" | "gold-rush" => 0.4,
        "portal" | "frostbite" => 0.25,
        _ => 1.,
    }
}
/// How fast it moves without music.
const QUIET: f32 = 0.35;
/// How long the shaders may take to be made. Until then a still picture is painted again and again.
const MAKING: f64 = 12.;

/// One moment of each, for the page of the themes.
static STILLS: [&[u8]; 16] = [
    include_bytes!("stills/onda-black.jpg"),
    include_bytes!("stills/midnight-drive.jpg"),
    include_bytes!("stills/toxic.jpg"),
    include_bytes!("stills/blood-moon.jpg"),
    include_bytes!("stills/ultraviolet.jpg"),
    include_bytes!("stills/thunder.jpg"),
    include_bytes!("stills/frostbite.jpg"),
    include_bytes!("stills/gold-rush.jpg"),
    include_bytes!("stills/lagoon.jpg"),
    include_bytes!("stills/peach-soda.jpg"),
    include_bytes!("stills/matcha.jpg"),
    include_bytes!("stills/moonlight.jpg"),
    include_bytes!("stills/pearl.jpg"),
    include_bytes!("stills/portal.jpg"),
    include_bytes!("stills/meteor.jpg"),
    include_bytes!("stills/plasma.jpg"),
];
thread_local! {
    static SHOWN: RefCell<[Option<ImageId>; 16]> = const { RefCell::new([None; 16]) };
}
pub fn still(ctx: &mut Context, scene: usize) -> Option<ImageId> {
    SHOWN.with(|all| {
        let mut all = all.borrow_mut();
        let place = all.get_mut(scene)?;
        if place.is_none() {
            let picture = image::load_from_memory(STILLS[scene]).ok()?.to_rgba8();
            let (w, h) = picture.dimensions();
            *place = Some(ctx.add_image(w, h, picture.into_raw()))
        }
        *place
    })
}
/// The graphics card holds none of them any more.
pub fn forget() {
    SHOWN.with(|all| *all.borrow_mut() = [None; 16])
}

#[derive(Default)]
pub struct Moving {
    scene: Option<usize>,
    image: Option<ImageId>,
    since: f64,
    at: f64,
    phase: f32,
    painted: f64,
    size: (u32, u32),
}

/// How large the picture is painted for a window of this many pixels.
fn size_of(scene: usize, w: f32, h: f32) -> (u32, u32) {
    let k = (most_pixels(scene) / (w * h).max(1.)).sqrt().min(1.);
    let tall = if scene == ROAD.0 { ROAD.1 } else { 1. };
    // In steps, so that not every pixel of a window that grows needs new textures.
    let step = |v: f32| ((v / 8.).round() as u32 * 8).clamp(8, 8192);
    (step(w * k), step(h * k * tall))
}

impl Desk {
    /// Paints the moving background of the theme. Without one there is nothing, and it says so.
    pub fn scene(&mut self, ctx: &mut Context) -> bool {
        let theme = css::active();
        let away = self.in_game() || ctx.theme.reduce_motion || self.extra.still_background || ctx.quality == Quality::Low;
        let wants = !away && ctx.input.focused;
        let playing = self.audio.is_playing();
        let beat = self.v.living.pulse();
        let live = &mut self.v.moving;
        if live.scene != theme.scene {
            *live = Moving { scene: theme.scene, image: live.image, since: ctx.time, at: ctx.time, ..Default::default() };
            if theme.scene.is_none() {
                live.image.take().into_iter().for_each(|i| ctx.remove_image(i))
            }
        }
        let Some(scene) = live.scene else { return false };
        let to = if !wants { 0. } else if playing { 1. } else { QUIET };
        let speed = ctx.animate(Id::new("moving"), to, Tuning::new(1.2, 1.)).clamp(0., 1.);
        let passed = (ctx.time - live.at).clamp(0., 0.1) as f32;
        live.at = ctx.time;
        live.phase = (live.phase + passed * speed * (1. + 1.4 * beat)) % 10_000.;
        let s = ctx.screen;
        let size = size_of(scene, s.width() * ctx.pixels_per_point, s.height() * ctx.pixels_per_point);
        let moves = speed > 0.002;
        let making = ctx.time - live.since < MAKING;
        let pace = if moves { if self.extra.eco { 1. / 30. } else { 1. / 60. } } else { 0.1 };
        let due = ctx.time - live.painted >= pace * 0.8 && (moves || making);
        let bottom = theme.bg_bottom.unwrap_or(Color::BLACK);
        if due || live.image.is_none() || live.size != size {
            (live.painted, live.size) = (ctx.time, size);
            let glow = if moves { beat * 0.3 } else { 0. };
            let values = scenes::values(scene, live.phase, size.0 as f32, size.1 as f32, glow);
            live.image = ctx.play_scene(live.image, scenes::SCENES[scene], size.0, size.1, values, bottom);
        }
        if moves || making {
            ctx.request_repaint_after(Duration::from_secs_f64(pace))
        }
        let top = theme.bg_top.unwrap_or(bottom);
        let mut p = ctx.background();
        p.gradient(s, 0., top, bottom, vec2(0.25, 1.));
        if let Some(image) = live.image {
            // It is stored with its lowest row first.
            let shown = if scene == ROAD.0 { 1. / ROAD.1 } else { 1. };
            p.image(s, 0., image, rect(0., shown, 1., -shown), Color::white(1.));
            let veil = theme.bg_overlay_opacity.unwrap_or(0.3);
            p.gradient(s, 0., bottom.fade(veil * 0.85), bottom.fade(veil), vec2(0.2, 1.))
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_gets_the_values_its_draws_ask_for() {
        for (n, scene) in scenes::SCENES.iter().enumerate() {
            assert_eq!(scene.key.replace('_', "-"), NAMES[n]);
            for (w, h) in [(1280., 760.), (400., 900.)] {
                let values = scenes::values(n, 3., w, h, 0.);
                assert_eq!(values.len(), scene.draws.iter().map(|d| d.slots).sum::<usize>(), "{}", scene.key);
                assert!(values.iter().flatten().all(|v| v.is_finite()), "{}", scene.key);
            }
        }
    }
    #[test]
    fn a_large_window_is_painted_with_fewer_pixels() {
        assert_eq!(size_of(2, 1280., 760.), (1280, 760));
        let (w, h) = size_of(2, 3840., 2160.);
        assert!(w * h <= 1_460_000 && (w as f32 / h as f32 - 16. / 9.).abs() < 0.02);
        assert!(size_of(1, 1280., 760.).1 > 1000 && size_of(0, 1., 1.) == (8, 8));
    }
    struct Only(usize, f32, Option<ImageId>, (u32, u32));
    impl rust_glass::App for Only {
        fn update(&mut self, ctx: &mut Context, _: &rust_glass::FrameInfo) {
            self.1 += 1. / 60.;
            let values = scenes::values(self.0, self.1, self.3.0 as f32, self.3.1 as f32, 0.);
            self.2 = ctx.play_scene(self.2, scenes::SCENES[self.0], self.3.0, self.3.1, values, Color::BLACK);
            let shown = if self.0 == ROAD.0 { 1. / ROAD.1 } else { 1. };
            let s = ctx.screen;
            if let Some(i) = self.2 {
                ctx.background().image(s, 0., i, rect(0., shown, 1., -shown), Color::white(1.))
            }
        }
    }
    /// Writes a picture of each to the folder in `ONDA_SCENES`, and says what it costs.
    #[test]
    #[ignore = "needs a GPU"]
    fn all_of_them_as_pictures() {
        let folder = PathBuf::from(std::env::var_os("ONDA_SCENES").expect("a folder"));
        let (w, h) = (1280, 760);
        for (n, name) in NAMES.iter().enumerate().filter(|n| std::env::var("ONDA_SCENE").is_ok_and(|s| s == *n.1) || std::env::var("ONDA_SCENE").is_err()) {
            let mut window = rust_glass::headless::Headless::new(w, h, 1.).unwrap();
            let mut app = Only(n, 0., None, size_of(n, w as f32, h as f32));
            window.step(&mut app, 0.016, &[]);
            // Time for the shaders to be made.
            std::thread::sleep(Duration::from_millis(1500));
            window.step(&mut app, 0.016, &[]);
            app.1 = std::env::var("ONDA_TIME").ok().and_then(|t| t.parse().ok()).unwrap_or(3.);
            window.step(&mut app, 0.016, &[]);
            let pixels = window.pixels();
            image::save_buffer(folder.join(format!("{name}.png")), &pixels, w, h, image::ColorType::Rgba8).unwrap();
            let begun = std::time::Instant::now();
            for _ in 0..90 {
                window.step(&mut app, 0.016, &[]);
            }
            window.pixels();
            println!("{name}: {:.2} ms a picture", begun.elapsed().as_secs_f32() / 0.09);
        }
    }
}
