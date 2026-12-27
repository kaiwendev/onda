//! The dock of the glass version: a slim floating bar with the places and the latest of the
//! library as covers. It is as tall as what it holds, and unfolds into the library.
use super::*;
use library::{place_color, RAIL_ITEM};
use rust_glass::geometry::lerp;

const PAD: f32 = 10.;
const SLOT: f32 = 42.;
/// Around the line between two groups.
const RULE: f32 = 13.;
/// It shows no more covers than this at once. The rest scrolls.
const COVERS: usize = 5;
/// Every place but Home, which is above the page.
const PLACES: usize = 7;
/// How far from an icon the pointer makes it grow, and by how much right on it.
const REACH: f32 = 76.;
const SWELL: f32 = 0.34;

/// Height for the covers in a dock of the height `h`, and whether the settings fit below them.
fn split(h: f32, covers: bool) -> (f32, bool) {
    let free = h - 2. * PAD - PLACES as f32 * SLOT;
    let settings = free >= RULE + SLOT + if covers { RULE + RAIL_ITEM } else { 0. };
    let left = free - RULE - if settings { RULE + SLOT } else { 0. };
    (if covers && left >= RAIL_ITEM { left } else { 0. }, settings)
}
/// The height of a dock with `count` library entries, where there is room for `most`.
fn height(count: usize, most: f32) -> f32 {
    let covers = if count > 0 { RULE + count.min(COVERS) as f32 * RAIL_ITEM + 12. } else { 0. };
    (2. * PAD + (PLACES + 1) as f32 * SLOT + RULE + covers).min(most)
}

impl Desk {
    pub fn dock_height(&mut self, most: f32) -> f32 {
        // While the library loads there is a spinner in the place of the covers.
        let count = self.found(true).map_or(1, |all| all.len());
        height(count, most)
    }
    pub fn dock(&mut self, ui: &mut Ui) {
        let a = ui.available();
        self.v.liked_apart = true;
        let some = self.found(true).is_none_or(|all| !all.is_empty());
        let (covers, settings) = split(a.height(), some);
        let at = sidebar_index(&self.route).filter(|n| (1..=PLACES).contains(n));
        self.dock_mark(ui, a, at);

        let near = ui.ctx.input.pointer.filter(|p| a.contains(*p));
        let awake = ui.ctx.animate_bool(ui.make_id("awake"), near.is_some() && !ui.ctx.theme.reduce_motion, Tuning::SNAP).clamp(0., 1.);
        // The icons shrink from where the pointer was last.
        let last = ui.make_id("pointer");
        if let Some(p) = near {
            ui.ctx.set(last, p.y)
        }
        let y: f32 = ui.ctx.get(last);
        let line = |ui: &mut Ui, b: Rect, i: Icon, label: &'static str, on: bool| {
            let (r, h) = hit(ui, label, b, tr(label));
            let down = press(ui, &r);
            let t = ui.ctx.animate_bool(r.id.with("on"), on, Tuning::SNAP).clamp(0., 1.);
            let close = (1. - (y - b.center().y).abs() / REACH).clamp(0., 1.);
            let size = 19. * (1. + SWELL * awake * close * close * (3. - 2. * close)) - down * 2.;
            ui.painter().icon(b.center(), size, i, place_color(i, h, t));
            if r.hovered {
                beside(ui, r.id, b, tr(label))
            }
            r.clicked()
        };
        let slot = |y: f32| sub(a, a.width() * 0.5 - 24., y, 48., SLOT);
        let rule = |ui: &mut Ui, y: f32| ui.painter().fill(sub(a, a.width() * 0.5 - 15., y + RULE * 0.5, 30., 1.), 0., Color::white(0.13));
        let mut y = PAD;
        for (n, (i, label, route)) in self.places().into_iter().enumerate().skip(1) {
            if line(ui, slot(y), i, label, at == Some(n)) {
                self.visit(route)
            }
            y += SLOT
        }
        if covers > 0. {
            rule(ui, y);
            self.items(ui, sub(a, 0., y + RULE, a.width(), covers), true)
        }
        if settings {
            let b = slot(a.height() - PAD - SLOT);
            rule(ui, a.height() - PAD - SLOT - RULE);
            let on = self.route == Route::Settings;
            let t = ui.ctx.animate_bool(ui.make_id("settings-on"), on, Tuning::SNAP).clamp(0., 1.);
            ui.painter().fill(b.shrink2(vec2(0., 2.)), 14., accent_color().fade(0.18 * t));
            if line(ui, b, Icon::Gear, "Settings", on) {
                self.visit(Route::Settings)
            }
        }
    }
    /// The mark of the open place flows from one to the next like a drop: the end in front hurries,
    /// the one behind follows.
    fn dock_mark(&self, ui: &mut Ui, a: Rect, at: Option<usize>) {
        let last = ui.make_id("place-last");
        if let Some(n) = at {
            ui.ctx.set(last, PAD + (n - 1) as f32 * SLOT)
        }
        let to: f32 = ui.ctx.try_get(last).unwrap_or(PAD);
        let [front, back] = [("front", 0.2), ("back", 0.42)].map(|(key, time)| ui.ctx.animate(ui.make_id(key), to, Tuning::new(time, 0.9)));
        let shown = ui.ctx.animate_bool(ui.make_id("place-shown"), at.is_some(), Tuning::SNAP).clamp(0., 1.);
        let (top, bottom) = (front.min(back), front.max(back) + SLOT);
        // It gets thinner as it stretches.
        let thin = ((bottom - top - SLOT) / (3. * SLOT)).clamp(0., 1.);
        let b = Rect::from_center_size(vec2(a.center().x, a.top() + (top + bottom) * 0.5), vec2(lerp(48., 34., thin), bottom - top - 4.));
        ui.painter().fill(b, 14., accent_color().fade(0.18 * shown))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_dock_is_as_tall_as_what_it_holds() {
        let small = height(0, 2000.);
        assert_eq!(split(small, false), (0., true), "without a library there are the places and the settings");
        let three = height(3, 2000.);
        assert!(three > small && split(three, true) == (3. * RAIL_ITEM + 12., true));
        assert_eq!(height(400, 2000.), height(COVERS, 2000.), "a large library scrolls");
        assert_eq!(height(400, 390.), 390., "never taller than its room");
        let (covers, settings) = split(390., true);
        assert!(covers >= RAIL_ITEM && !settings, "a low window keeps a cover rather than the settings");
    }
}
