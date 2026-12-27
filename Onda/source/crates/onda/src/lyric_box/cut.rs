//! Makes what the window shows out of a finished picture. Windows wants 4 bytes for a pixel: blue,
//! green, red and alpha, all multiplied by it.
use super::*;

/// The outline of the box in its picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub at: Rect,
    pub radius: f32,
    /// How firmly it hangs on the upper edge of the screen, from 0 to 1, or on the lower one, to -1.
    pub grip: f32,
    /// How strong its shadow is.
    pub shade: f32,
}
/// How far the box spreads along the edge that it hangs on.
const EAR: f32 = 12.;

#[derive(Default)]
pub struct Cutter {
    /// What `mask` was made for.
    of: Option<(usize, usize, f32, Shape)>,
    /// How much of the box is in a pixel, how much that and the shadow hide, and the light on its edge.
    mask: Vec<[u8; 3]>,
    /// Shadows of words, in half the size: one close to them and one far around them.
    near: Vec<f32>,
    far: Vec<f32>,
    spare: Vec<f32>,
}
impl Cutter {
    /// The box, its shadow, and nothing around them.
    pub fn cut(&mut self, rgba: &[u8], out: &mut [u8], wide: usize, scale: f32, shape: Shape) {
        self.shape((rgba.len() / 4, wide, scale, shape));
        for ((from, to), [cover, alpha, _]) in rgba.chunks_exact(4).zip(out.chunks_exact_mut(4)).zip(&self.mask) {
            let color = |c: u8| ((c as u32 * *cover as u32 + 127) / 255) as u8;
            to.copy_from_slice(&[color(from[2]), color(from[1]), color(from[0]), *alpha])
        }
    }
    /// The slow part, which is only needed when the box has another shape or place.
    fn shape(&mut self, of: (usize, usize, f32, Shape)) {
        if self.of.replace(of) == Some(of) {
            return;
        }
        let (count, wide, scale, shape) = of;
        let Shape { at, radius, grip, shade: strong } = shape;
        // On an edge, its round corners lie outside of the screen.
        let mut whole = at;
        let hide = radius * 1.6 * grip.abs();
        if grip > 0. {
            whole.min.y -= hide
        } else {
            whole.max.y += hide
        }
        let (rad, n) = Corner::Radius(radius).resolve(whole.size());
        let (mid, half) = (whole.center() * scale, whole.size() * 0.5 * scale);
        let (rad, soft) = (rad * scale, 34. * scale);
        // From the outline to a point, less than 0 inside. Only exact near to the outline, as that is slow.
        let least = rad.x.min(rad.y).max(0.01);
        let outside = |x: f32, y: f32, exact: bool| -> f32 {
            let (dx, dy) = ((x - mid.x).abs() - half.x, (y - mid.y).abs() - half.y);
            let (u, v) = ((dx + rad.x) / rad.x.max(0.01), (dy + rad.y) / rad.y.max(0.01));
            if u <= 0. || v <= 0. {
                return dx.max(dy);
            }
            let round = u * u + v * v;
            if !exact || round < 0.8 || u.max(v) > 1.1 {
                return (round.sqrt() - 1.) * least;
            }
            ((u.powf(n) + v.powf(n)).powf(1. / n) - 1.) * least
        };
        let (edge, ear) = (if grip > 0. { at.min.y } else { at.max.y } * scale, EAR * grip.abs() * scale);
        let (left, right) = (at.min.x * scale, at.max.x * scale);
        let pixel = |i: usize| {
            let (x, y) = ((i % wide) as f32 + 0.5, (i / wide) as f32 + 0.5);
            let out = outside(x, y, true);
            let mut cover = (0.5 - out).clamp(0., 1.);
            // The light comes from the upper left, and some of it leaves at the lower right.
            let rim = if out < -2. * scale || out > 0.5 {
                0.
            } else {
                let lit = ((x - mid.x) / half.x * 0.5 + (y - mid.y) / half.y * 0.5).clamp(-1., 1.);
                let line = 1. - ((out + 0.6 * scale).abs() / (0.6 * scale)).min(1.);
                line * (0.16 + if lit < 0. { 0.6 } else { 0.36 } * lit.abs())
            };
            let mut there = 1.;
            if grip != 0. {
                let down = (y - edge) * grip.signum();
                there = (down + 0.5).clamp(0., 1.);
                let beside = (left - x).max(x - right);
                if ear > 0.5 && beside > -0.5 && beside < ear && down < ear {
                    // What a circle leaves over in a corner.
                    cover = cover.max(((ear - beside).hypot(ear - down) - ear + 0.5).clamp(0., 1.))
                }
                cover *= there
            }
            let shade = if cover >= 1. {
                0.
            } else {
                let far = (outside(x, y - 9. * scale, false) / soft + 0.18).clamp(0., 1.);
                strong * (1. - far) * (1. - far) * there
            };
            [cover, cover + (1. - cover) * shade, rim].map(|v| (v * 255. + 0.5) as u8)
        };
        // While the box opens, this is needed for every picture, so four threads share it.
        self.mask.resize(count, [0; 3]);
        let part = count.div_ceil(4).max(1);
        std::thread::scope(|all| {
            for (n, px) in self.mask.chunks_mut(part).enumerate() {
                let pixel = &pixel;
                all.spawn(move || px.iter_mut().enumerate().for_each(|(i, p)| *p = pixel(n * part + i)));
            }
        })
    }
    /// Only what is bright, with a shadow around it. The picture has to be black where nothing is.
    /// `at` is where the pointer counts, although nothing can be seen there.
    pub fn words(&mut self, rgba: &[u8], out: &mut [u8], wide: usize, scale: f32, at: Rect) {
        self.bare(rgba, out, wide, scale, at, 1., 44.)
    }
    /// Glass without a look at the screen: what lies behind it shines through, `dark` of it held back.
    pub fn clear(&mut self, rgba: &[u8], out: &mut [u8], wide: usize, scale: f32, shape: Shape, dark: f32) {
        self.shape((rgba.len() / 4, wide, scale, shape));
        self.bare(rgba, out, wide, scale, shape.at, 0.6, 8.);
        let dark = (dark * 256.) as u32;
        for (to, [cover, alpha, rim]) in out.chunks_exact_mut(4).zip(&self.mask) {
            let (cover, alpha, rim) = (*cover as u32, *alpha as u32, *rim as u32);
            if alpha == 0 {
                to.fill(0);
                continue;
            }
            // From below: the shadow around the box or the tint in it, the light on its edge, and the words.
            let ground = (alpha - cover) + (cover * dark >> 8);
            let over = |top: u32, alpha: u32, low: u32| top + (low * (255 - alpha) + 127) / 255;
            let (low, light) = (over(rim, rim, ground), rim);
            let ink = to[3] as u32 * cover / 255;
            for c in &mut to[..3] {
                *c = over(*c as u32 * cover / 255, ink, light).min(255) as u8
            }
            to[3] = over(ink, ink, low).clamp((cover > 0) as u32, 255) as u8
        }
    }
    /// Nothing is drawn further than `reach` above and below `at`.
    #[allow(clippy::too_many_arguments)]
    fn bare(&mut self, rgba: &[u8], out: &mut [u8], wide: usize, scale: f32, at: Rect, strong: f32, reach: f32) {
        let line = wide * 4;
        let row = |y: f32| ((y * scale).max(0.) as usize / 2 * 2).min(rgba.len() / line);
        let (first, last) = (row(at.min.y - reach), row(at.max.y + reach + 2.));
        out[..first * line].fill(0);
        out[last * line..].fill(0);
        let (rgba, out) = (&rgba[first * line..last * line], &mut out[first * line..last * line]);
        let at = at.translate(vec2(0., -(first as f32) / scale));
        let high = rgba.len() / 4 / wide.max(1);
        let (w, h) = (wide / 2, high / 2);
        if w < 2 || h < 2 {
            return out.fill(0);
        }
        let bright = |x: usize, y: usize| {
            let p = &rgba[(y * wide + x) * 4..][..3];
            p[0].max(p[1]).max(p[2])
        };
        self.near.clear();
        for y in 0..h {
            for x in 0..w {
                let sum: u32 = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|(a, b)| bright(x * 2 + a, y * 2 + b) as u32).sum();
                self.near.push(sum as f32 / 1020.)
            }
        }
        blur(&mut self.near, &mut self.spare, w, (0.9 * scale).round().max(1.) as usize);
        self.far.clone_from(&self.near);
        for _ in 0..2 {
            blur(&mut self.far, &mut self.spare, w, (3.2 * scale).round().max(1.) as usize)
        }
        for (near, far) in self.near.iter_mut().zip(&self.far) {
            *near = 1. - (1. - (*near * 2.2).min(0.8) * strong) * (1. - (*far * 2.).min(0.6) * strong)
        }
        let (min, max) = (at.min * scale, at.max * scale);
        // Between four points of the small picture, which lies one point lower.
        let drop = scale;
        let shade = |x: usize, y: usize| {
            let (x, y) = (((x as f32 - 0.5) * 0.5).clamp(0., w as f32 - 1.001), ((y as f32 - 0.5 - drop) * 0.5).clamp(0., h as f32 - 1.001));
            let (a, b) = (x as usize, y as usize);
            let (u, v) = (x - a as f32, y - b as f32);
            let p = |x: usize, y: usize| self.near[y * w + x];
            (p(a, b) * (1. - u) + p(a + 1, b) * u) * (1. - v) + (p(a, b + 1) * (1. - u) + p(a + 1, b + 1) * u) * v
        };
        // Most of the picture is empty.
        let (mut first, mut last, mut top, mut bottom) = (w, 0, h, 0);
        for (y, row) in self.near.chunks_exact(w).enumerate() {
            if let Some(a) = row.iter().position(|v| *v > 0.002) {
                (first, last) = (first.min(a), last.max(row.iter().rposition(|v| *v > 0.002).unwrap_or(a)));
                (top, bottom) = (top.min(y), y)
            }
        }
        let (columns, rows) = (first.saturating_sub(2) * 2..((last + 3) * 2).min(wide), top.saturating_sub(2) * 2..((bottom + 3) * 2 + drop as usize).min(high));
        for (y, row) in out.chunks_exact_mut(wide * 4).enumerate() {
            row.fill(0);
            if y as f32 >= min.y && (y as f32) < max.y {
                let (a, b) = (min.x.max(0.) as usize, (max.x.max(0.) as usize).min(wide));
                row[a.min(b) * 4..b * 4].chunks_exact_mut(4).for_each(|p| p[3] = 1)
            }
            if !rows.contains(&y) {
                continue;
            }
            for x in columns.clone() {
                let from = &rgba[(y * wide + x) * 4..][..3];
                let ink = from[0].max(from[1]).max(from[2]);
                let alpha = if ink == 255 { 255 } else { (ink as f32 + (255 - ink) as f32 * shade(x, y) + 0.5) as u8 };
                let to = &mut row[x * 4..][..4];
                let least = to[3];
                to.copy_from_slice(&[from[2], from[1], from[0], alpha.max(ink).max(least)])
            }
        }
    }
}
/// The mean of `2 * r + 1` pixels, first along the rows and then along the columns.
fn blur(px: &mut Vec<f32>, spare: &mut Vec<f32>, wide: usize, r: usize) {
    let part = 1. / (2 * r + 1) as f32;
    // Each round turns the picture on its side, so the second one does the columns.
    for wide in [wide, px.len() / wide] {
        let high = px.len() / wide;
        spare.resize(px.len(), 0.);
        for (y, row) in px.chunks_exact(wide).enumerate() {
            let mut sum: f32 = row[..r.min(wide)].iter().sum();
            for x in 0..wide {
                sum += row.get(x + r).copied().unwrap_or(0.);
                if x > r {
                    sum -= row[x - r - 1]
                }
                spare[x * high + y] = sum.max(0.) * part
            }
        }
        std::mem::swap(px, spare)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SIZE: (usize, usize) = (200, 120);
    fn cut(grip: f32) -> Vec<[u8; 4]> {
        let mut out = vec![9u8; SIZE.0 * SIZE.1 * 4];
        let at = Rect::from_min_size(vec2(50., 40.), vec2(100., 40.));
        Cutter::default().cut(&[200; SIZE.0 * SIZE.1 * 4], &mut out, SIZE.0, 1., Shape { at, radius: 20., grip, shade: 0.3 });
        out.chunks_exact(4).map(|p| p.try_into().unwrap()).collect()
    }
    #[test]
    fn an_island_hangs_on_the_edge() {
        let px = |out: &[[u8; 4]], x: usize, y: usize| out[y * SIZE.0 + x][3];
        for (grip, edge, beyond, far) in [(1., 40, 38, 79), (-1., 79, 81, 40)] {
            let out = cut(grip);
            assert_eq!(px(&out, 51, edge), 255, "the corner on the edge is full");
            assert!(px(&out, 47, edge) > 200, "and spreads along it");
            assert_eq!(px(&out, 100, beyond), 0, "nothing lies beyond the edge, not even a shadow");
            assert!(px(&out, 51, far) < 120, "the other corners are round")
        }
        let free = cut(0.);
        assert!(px(&free, 51, 40) < 120 && px(&free, 51, 79) < 120)
    }
    #[test]
    fn clear_glass_lets_the_screen_through() {
        let from = vec![0u8; SIZE.0 * SIZE.1 * 4];
        let mut out = vec![9u8; from.len()];
        let at = Rect::from_min_size(vec2(50., 40.), vec2(100., 40.));
        Cutter::default().clear(&from, &mut out, SIZE.0, 1., Shape { at, radius: 20., grip: 0., shade: 0.2 }, 0.2);
        let px = |x: usize, y: usize| &out[(y * SIZE.0 + x) * 4..][..4];
        assert!(px(100, 60)[3] < 60 && px(100, 60)[..3] == [0; 3], "{:?}", px(100, 60));
        assert!(px(75, 40)[0] > 60, "its edge catches light: {:?}", px(75, 40));
        assert_eq!(px(2, 2), [0; 4]);
        assert!(out.chunks_exact(4).all(|p| p[..3].iter().all(|c| *c <= p[3])))
    }
    #[test]
    fn words_have_a_shadow_and_no_box() {
        let mut from = vec![0u8; SIZE.0 * SIZE.1 * 4];
        for y in 50..60 {
            for x in 80..120 {
                from[(y * SIZE.0 + x) * 4..][..3].copy_from_slice(&[255, 255, 255])
            }
        }
        let mut out = vec![9u8; from.len()];
        Cutter::default().words(&from, &mut out, SIZE.0, 1., Rect::from_min_size(vec2(50., 40.), vec2(100., 40.)));
        let px = |x: usize, y: usize| &out[(y * SIZE.0 + x) * 4..][..4];
        assert_eq!(px(100, 55), [255; 4]);
        assert!(px(100, 62)[..3] == [0; 3] && px(100, 62)[3] > 60, "{:?}", px(100, 62));
        assert_eq!(px(52, 42), [0, 0, 0, 1], "the pointer finds the box");
        assert_eq!(px(5, 5), [0; 4]);
        assert!(out.chunks_exact(4).all(|p| p[..3].iter().all(|c| *c <= p[3])))
    }
}
