//! Hears how loud the low and the high notes are, for the bars of the island.
use onda_player::{EqShared, Spectrum};

/// From a kick drum to a cymbal, in Hz.
const EDGES: [f32; 6] = [40., 130., 400., 1200., 3600., 11_000.];
pub type Bars = [f32; 5];

#[derive(Default)]
pub struct Ear {
    spectrum: Spectrum,
    loud: Bars,
    /// The quietest and the loudest of the last seconds. High notes are always quieter than low ones.
    range: Option<[(f32, f32); 5]>,
}
impl Ear {
    /// How high the bars are, from 0 to 1.
    pub fn hear(&mut self, sound: &EqShared, dt: f32) -> Bars {
        self.spectrum.read(sound, &EDGES, &mut self.loud);
        self.scale(dt)
    }
    fn scale(&mut self, dt: f32) -> Bars {
        let range = self.range.get_or_insert(self.loud.map(|v| (v, v)));
        let slow = (dt * 0.35).min(1.);
        std::array::from_fn(|i| {
            let (v, (low, high)) = (self.loud[i], &mut range[i]);
            *low = if v < *low { v } else { *low + (v - *low) * slow };
            *high = if v > *high { v } else { *high + (v - *high) * slow };
            // Silence and a steady hum do not fill the bars.
            ((v - *low) / (*high - *low).max(0.12)).clamp(0., 1.)
        })
    }
}

#[test]
fn bars_follow_each_note_by_itself() {
    let mut ear = Ear::default();
    let mut swing = [(1f32, 0f32); 5];
    for n in 0..600 {
        let beat = if n % 30 < 6 { 1. } else { 0. };
        // A loud kick, a quiet cymbal, and silence between them.
        ear.loud = [0.5 + 0.4 * beat, 0., 0., 0., 0.1 + 0.2 * beat];
        let bars = ear.scale(1. / 60.);
        if n > 120 {
            for (s, b) in swing.iter_mut().zip(bars) {
                *s = (s.0.min(b), s.1.max(b))
            }
        }
    }
    assert!(swing[0].0 < 0.2 && swing[0].1 > 0.9, "{swing:?}");
    assert!(swing[4].0 < 0.2 && swing[4].1 > 0.9, "the quiet ones move as much: {swing:?}");
    assert_eq!(swing[2], (0., 0.))
}
