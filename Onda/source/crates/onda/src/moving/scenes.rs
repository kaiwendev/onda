//! Made by a script from the backgrounds of React Bits (see LICENSE-REACT-BITS.md). Do not edit.
#![cfg_attr(rustfmt, rustfmt_skip)]
#![allow(clippy::excessive_precision, clippy::approx_constant, unused_variables)]
use super::shapes::*;
use rust_glass::scene::{Attribute, Blend, Mesh, Scene, SceneDraw, SceneTarget, BLACK, FINAL};

static MESH: &[u8] = include_bytes!("meshes.bin");
static ONDA_BLACK: Scene = Scene {
    key: "onda_black",
    targets: &[],
    draws: &[
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("onda_black_0.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 10 },
    ],
};
static MIDNIGHT_DRIVE: Scene = Scene {
    key: "midnight_drive",
    targets: &[SceneTarget { scale: 0.5, deep: true, mips: false }, SceneTarget { scale: 0.25, deep: true, mips: false }, SceneTarget { scale: 0.125, deep: true, mips: false }, SceneTarget { scale: 0.0625, deep: true, mips: false }, SceneTarget { scale: 0.03125, deep: true, mips: false }],
    draws: &[
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("midnight_drive_0.fs.wgsl"), mesh: Some(Mesh { shader: include_str!("midnight_drive_0.vs.wgsl"), data: MESH, attributes: &[Attribute { location: 0, floats: 3, instance: false, start: 0, bytes: 5304 }], index: Some(5304), count: 1320, instances: 1, lines: false }), blend: Some(Blend::Over), slots: 11 },
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("midnight_drive_1.fs.wgsl"), mesh: Some(Mesh { shader: include_str!("midnight_drive_1.vs.wgsl"), data: MESH, attributes: &[Attribute { location: 0, floats: 3, instance: false, start: 10584, bytes: 2400 }, Attribute { location: 1, floats: 3, instance: false, start: 12984, bytes: 2400 }, Attribute { location: 2, floats: 2, instance: false, start: 15384, bytes: 1600 }, Attribute { location: 3, floats: 4, instance: true, start: 16984, bytes: 5120 }, Attribute { location: 4, floats: 4, instance: true, start: 22104, bytes: 5120 }, Attribute { location: 5, floats: 1, instance: true, start: 27224, bytes: 1280 }, Attribute { location: 6, floats: 1, instance: true, start: 28504, bytes: 1280 }], index: Some(29784), count: 1008, instances: 80, lines: false }), blend: Some(Blend::Glow), slots: 23 },
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("midnight_drive_2.fs.wgsl"), mesh: Some(Mesh { shader: include_str!("midnight_drive_2.vs.wgsl"), data: MESH, attributes: &[Attribute { location: 0, floats: 3, instance: false, start: 33816, bytes: 2400 }, Attribute { location: 1, floats: 3, instance: false, start: 36216, bytes: 2400 }, Attribute { location: 2, floats: 2, instance: false, start: 38616, bytes: 1600 }, Attribute { location: 3, floats: 4, instance: true, start: 40216, bytes: 5120 }, Attribute { location: 4, floats: 4, instance: true, start: 45336, bytes: 5120 }, Attribute { location: 5, floats: 1, instance: true, start: 50456, bytes: 1280 }, Attribute { location: 6, floats: 1, instance: true, start: 51736, bytes: 1280 }], index: Some(53016), count: 1008, instances: 80, lines: false }), blend: Some(Blend::Glow), slots: 23 },
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("midnight_drive_3.fs.wgsl"), mesh: Some(Mesh { shader: include_str!("midnight_drive_3.vs.wgsl"), data: MESH, attributes: &[Attribute { location: 0, floats: 3, instance: false, start: 57048, bytes: 216 }, Attribute { location: 1, floats: 3, instance: false, start: 57264, bytes: 216 }, Attribute { location: 3, floats: 4, instance: true, start: 57480, bytes: 2560 }, Attribute { location: 4, floats: 1, instance: true, start: 60040, bytes: 640 }, Attribute { location: 5, floats: 1, instance: true, start: 60680, bytes: 640 }], index: Some(61320), count: 48, instances: 40, lines: false }), blend: Some(Blend::Glow), slots: 23 },
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("midnight_drive_4.fs.wgsl"), mesh: Some(Mesh { shader: include_str!("midnight_drive_4.vs.wgsl"), data: MESH, attributes: &[Attribute { location: 0, floats: 3, instance: false, start: 61512, bytes: 2400 }, Attribute { location: 1, floats: 3, instance: false, start: 63912, bytes: 2400 }, Attribute { location: 2, floats: 2, instance: false, start: 66312, bytes: 1600 }, Attribute { location: 3, floats: 4, instance: true, start: 67912, bytes: 5120 }, Attribute { location: 4, floats: 4, instance: true, start: 73032, bytes: 5120 }, Attribute { location: 5, floats: 1, instance: true, start: 78152, bytes: 1280 }, Attribute { location: 6, floats: 1, instance: true, start: 79432, bytes: 1280 }], index: Some(80712), count: 1008, instances: 80, lines: false }), blend: Some(Blend::Glow), slots: 23 },
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("midnight_drive_5.fs.wgsl"), mesh: Some(Mesh { shader: include_str!("midnight_drive_5.vs.wgsl"), data: MESH, attributes: &[Attribute { location: 0, floats: 3, instance: false, start: 84744, bytes: 2400 }, Attribute { location: 1, floats: 3, instance: false, start: 87144, bytes: 2400 }, Attribute { location: 2, floats: 2, instance: false, start: 89544, bytes: 1600 }, Attribute { location: 3, floats: 4, instance: true, start: 91144, bytes: 5120 }, Attribute { location: 4, floats: 4, instance: true, start: 96264, bytes: 5120 }, Attribute { location: 5, floats: 1, instance: true, start: 101384, bytes: 1280 }, Attribute { location: 6, floats: 1, instance: true, start: 102664, bytes: 1280 }], index: Some(103944), count: 1008, instances: 80, lines: false }), blend: Some(Blend::Glow), slots: 23 },
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("midnight_drive_6.fs.wgsl"), mesh: Some(Mesh { shader: include_str!("midnight_drive_6.vs.wgsl"), data: MESH, attributes: &[Attribute { location: 0, floats: 3, instance: false, start: 107976, bytes: 216 }, Attribute { location: 1, floats: 3, instance: false, start: 108192, bytes: 216 }, Attribute { location: 3, floats: 4, instance: true, start: 108408, bytes: 2560 }, Attribute { location: 4, floats: 1, instance: true, start: 110968, bytes: 640 }, Attribute { location: 5, floats: 1, instance: true, start: 111608, bytes: 640 }], index: Some(112248), count: 48, instances: 40, lines: false }), blend: Some(Blend::Glow), slots: 23 },
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("midnight_drive_7.fs.wgsl"), mesh: Some(Mesh { shader: include_str!("midnight_drive_7.vs.wgsl"), data: MESH, attributes: &[Attribute { location: 3, floats: 4, instance: false, start: 112440, bytes: 48000 }, Attribute { location: 4, floats: 1, instance: false, start: 160440, bytes: 12000 }], index: None, count: 200, instances: 1, lines: true }), blend: Some(Blend::Glow), slots: 11 },
        SceneDraw { target: 0, inputs: &[], shader: include_str!("midnight_drive_8.fs.wgsl"), mesh: Some(Mesh { shader: include_str!("midnight_drive_0.vs.wgsl"), data: MESH, attributes: &[Attribute { location: 0, floats: 3, instance: false, start: 172440, bytes: 5304 }], index: Some(177744), count: 1320, instances: 1, lines: false }), blend: Some(Blend::Over), slots: 11 },
        SceneDraw { target: 0, inputs: &[], shader: include_str!("midnight_drive_9.fs.wgsl"), mesh: Some(Mesh { shader: include_str!("midnight_drive_4.vs.wgsl"), data: MESH, attributes: &[Attribute { location: 0, floats: 3, instance: false, start: 183024, bytes: 2400 }, Attribute { location: 1, floats: 3, instance: false, start: 185424, bytes: 2400 }, Attribute { location: 2, floats: 2, instance: false, start: 187824, bytes: 1600 }, Attribute { location: 3, floats: 4, instance: true, start: 189424, bytes: 5120 }, Attribute { location: 4, floats: 4, instance: true, start: 194544, bytes: 5120 }, Attribute { location: 5, floats: 1, instance: true, start: 199664, bytes: 1280 }, Attribute { location: 6, floats: 1, instance: true, start: 200944, bytes: 1280 }], index: Some(202224), count: 1008, instances: 80, lines: false }), blend: Some(Blend::Glow), slots: 23 },
        SceneDraw { target: 0, inputs: &[], shader: include_str!("midnight_drive_10.fs.wgsl"), mesh: Some(Mesh { shader: include_str!("midnight_drive_5.vs.wgsl"), data: MESH, attributes: &[Attribute { location: 0, floats: 3, instance: false, start: 206256, bytes: 2400 }, Attribute { location: 1, floats: 3, instance: false, start: 208656, bytes: 2400 }, Attribute { location: 2, floats: 2, instance: false, start: 211056, bytes: 1600 }, Attribute { location: 3, floats: 4, instance: true, start: 212656, bytes: 5120 }, Attribute { location: 4, floats: 4, instance: true, start: 217776, bytes: 5120 }, Attribute { location: 5, floats: 1, instance: true, start: 222896, bytes: 1280 }, Attribute { location: 6, floats: 1, instance: true, start: 224176, bytes: 1280 }], index: Some(225456), count: 1008, instances: 80, lines: false }), blend: Some(Blend::Glow), slots: 23 },
        SceneDraw { target: 0, inputs: &[], shader: include_str!("midnight_drive_11.fs.wgsl"), mesh: Some(Mesh { shader: include_str!("midnight_drive_6.vs.wgsl"), data: MESH, attributes: &[Attribute { location: 0, floats: 3, instance: false, start: 229488, bytes: 216 }, Attribute { location: 1, floats: 3, instance: false, start: 229704, bytes: 216 }, Attribute { location: 3, floats: 4, instance: true, start: 229920, bytes: 2560 }, Attribute { location: 4, floats: 1, instance: true, start: 232480, bytes: 640 }, Attribute { location: 5, floats: 1, instance: true, start: 233120, bytes: 640 }], index: Some(233760), count: 48, instances: 40, lines: false }), blend: Some(Blend::Glow), slots: 23 },
        SceneDraw { target: 1, inputs: &[0], shader: include_str!("midnight_drive_12.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 2, inputs: &[1], shader: include_str!("midnight_drive_12.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 3, inputs: &[2], shader: include_str!("midnight_drive_12.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 4, inputs: &[3], shader: include_str!("midnight_drive_12.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 3, inputs: &[4], shader: include_str!("midnight_drive_16.fs.wgsl"), mesh: None, blend: Some(Blend::Add), slots: 3 },
        SceneDraw { target: 2, inputs: &[3], shader: include_str!("midnight_drive_16.fs.wgsl"), mesh: None, blend: Some(Blend::Add), slots: 3 },
        SceneDraw { target: 1, inputs: &[2], shader: include_str!("midnight_drive_16.fs.wgsl"), mesh: None, blend: Some(Blend::Add), slots: 3 },
        SceneDraw { target: FINAL, inputs: &[1], shader: include_str!("midnight_drive_19.fs.wgsl"), mesh: None, blend: Some(Blend::Add), slots: 3 },
    ],
};
static TOXIC: Scene = Scene {
    key: "toxic",
    targets: &[],
    draws: &[
        SceneDraw { target: FINAL, inputs: &[BLACK], shader: include_str!("toxic_0.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 10 },
    ],
};
static BLOOD_MOON: Scene = Scene {
    key: "blood_moon",
    targets: &[],
    draws: &[
        SceneDraw { target: FINAL, inputs: &[BLACK], shader: include_str!("blood_moon_0.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 10 },
    ],
};
static ULTRAVIOLET: Scene = Scene {
    key: "ultraviolet",
    targets: &[SceneTarget { scale: 0.7, deep: true, mips: false }],
    draws: &[
        SceneDraw { target: 0, inputs: &[], shader: include_str!("ultraviolet_0.fs.wgsl"), mesh: None, blend: None, slots: 13 },
        SceneDraw { target: FINAL, inputs: &[0, BLACK, BLACK, BLACK, BLACK], shader: include_str!("ultraviolet_1.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 3 },
    ],
};
static THUNDER: Scene = Scene {
    key: "thunder",
    targets: &[],
    draws: &[
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("thunder_0.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 11 },
    ],
};
static FROSTBITE: Scene = Scene {
    key: "frostbite",
    targets: &[],
    draws: &[
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("frostbite_0.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 8 },
    ],
};
static GOLD_RUSH: Scene = Scene {
    key: "gold_rush",
    targets: &[],
    draws: &[
        SceneDraw { target: FINAL, inputs: &[BLACK], shader: include_str!("gold_rush_0.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 5 },
    ],
};
static LAGOON: Scene = Scene {
    key: "lagoon",
    targets: &[],
    draws: &[
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("lagoon_0.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 11 },
    ],
};
static PEACH_SODA: Scene = Scene {
    key: "peach_soda",
    targets: &[],
    draws: &[
        SceneDraw { target: FINAL, inputs: &[], shader: include_str!("peach_soda_0.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 16 },
    ],
};
static MATCHA: Scene = Scene {
    key: "matcha",
    targets: &[SceneTarget { scale: 0.25, deep: false, mips: true }],
    draws: &[
        SceneDraw { target: 0, inputs: &[], shader: include_str!("matcha_0.fs.wgsl"), mesh: None, blend: None, slots: 7 },
        SceneDraw { target: FINAL, inputs: &[0], shader: include_str!("matcha_1.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 8 },
    ],
};
static MOONLIGHT: Scene = Scene {
    key: "moonlight",
    targets: &[SceneTarget { scale: 0.75, deep: true, mips: true }],
    draws: &[
        SceneDraw { target: 0, inputs: &[], shader: include_str!("moonlight_0.fs.wgsl"), mesh: None, blend: None, slots: 6 },
        SceneDraw { target: FINAL, inputs: &[0], shader: include_str!("moonlight_1.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 2 },
    ],
};
static PEARL: Scene = Scene {
    key: "pearl",
    targets: &[],
    draws: &[
        SceneDraw { target: FINAL, inputs: &[BLACK], shader: include_str!("pearl_0.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 9 },
    ],
};
static PORTAL: Scene = Scene {
    key: "portal",
    targets: &[SceneTarget { scale: 0.6, deep: true, mips: true }],
    draws: &[
        SceneDraw { target: 0, inputs: &[], shader: include_str!("portal_0.fs.wgsl"), mesh: None, blend: None, slots: 5 },
        SceneDraw { target: FINAL, inputs: &[0], shader: include_str!("portal_1.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 7 },
    ],
};
static METEOR: Scene = Scene {
    key: "meteor",
    targets: &[SceneTarget { scale: 1.0, deep: true, mips: false }, SceneTarget { scale: 0.5, deep: true, mips: false }, SceneTarget { scale: 0.5, deep: true, mips: false }, SceneTarget { scale: 0.25, deep: true, mips: false }, SceneTarget { scale: 0.25, deep: true, mips: false }, SceneTarget { scale: 0.125, deep: true, mips: false }, SceneTarget { scale: 0.125, deep: true, mips: false }, SceneTarget { scale: 0.0625, deep: true, mips: false }, SceneTarget { scale: 0.0625, deep: true, mips: false }],
    draws: &[
        SceneDraw { target: 0, inputs: &[], shader: include_str!("meteor_0.fs.wgsl"), mesh: None, blend: None, slots: 12 },
        SceneDraw { target: 1, inputs: &[0], shader: include_str!("meteor_1.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 2, inputs: &[1], shader: include_str!("meteor_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 1, inputs: &[2], shader: include_str!("meteor_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 3, inputs: &[1], shader: include_str!("meteor_1.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 4, inputs: &[3], shader: include_str!("meteor_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 3, inputs: &[4], shader: include_str!("meteor_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 5, inputs: &[3], shader: include_str!("meteor_1.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 6, inputs: &[5], shader: include_str!("meteor_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 5, inputs: &[6], shader: include_str!("meteor_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 7, inputs: &[5], shader: include_str!("meteor_1.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 8, inputs: &[7], shader: include_str!("meteor_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 7, inputs: &[8], shader: include_str!("meteor_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: FINAL, inputs: &[0, 1, 3, 5, 7], shader: include_str!("meteor_13.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 2 },
    ],
};
static PLASMA: Scene = Scene {
    key: "plasma",
    targets: &[SceneTarget { scale: 0.33359375, deep: true, mips: false }, SceneTarget { scale: 1.0, deep: true, mips: false }, SceneTarget { scale: 0.5, deep: true, mips: false }, SceneTarget { scale: 0.25, deep: true, mips: false }, SceneTarget { scale: 0.125, deep: true, mips: false }, SceneTarget { scale: 0.0625, deep: true, mips: false }, SceneTarget { scale: 0.03125, deep: true, mips: false }, SceneTarget { scale: 0.0625, deep: true, mips: false }, SceneTarget { scale: 0.125, deep: true, mips: false }, SceneTarget { scale: 0.25, deep: true, mips: false }],
    draws: &[
        SceneDraw { target: 0, inputs: &[], shader: include_str!("plasma_0.fs.wgsl"), mesh: None, blend: None, slots: 4 },
        SceneDraw { target: 1, inputs: &[0], shader: include_str!("plasma_1.fs.wgsl"), mesh: None, blend: None, slots: 6 },
        SceneDraw { target: 2, inputs: &[1], shader: include_str!("plasma_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 3, inputs: &[2], shader: include_str!("plasma_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 4, inputs: &[3], shader: include_str!("plasma_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 5, inputs: &[4], shader: include_str!("plasma_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 6, inputs: &[5], shader: include_str!("plasma_2.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 7, inputs: &[6, 5], shader: include_str!("plasma_7.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 8, inputs: &[7, 4], shader: include_str!("plasma_7.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: 9, inputs: &[8, 3], shader: include_str!("plasma_7.fs.wgsl"), mesh: None, blend: None, slots: 3 },
        SceneDraw { target: FINAL, inputs: &[1, 9], shader: include_str!("plasma_10.fs.wgsl"), mesh: None, blend: Some(Blend::Premultiplied), slots: 4 },
    ],
};
/// In the order of the themes.
pub static SCENES: [&Scene; 16] = [&ONDA_BLACK, &MIDNIGHT_DRIVE, &TOXIC, &BLOOD_MOON, &ULTRAVIOLET, &THUNDER, &FROSTBITE, &GOLD_RUSH, &LAGOON, &PEACH_SODA, &MATCHA, &MOONLIGHT, &PEARL, &PORTAL, &METEOR, &PLASMA];

/// What each draw of a scene wants to know, one after another.
pub fn values(scene: usize, t: f32, w: f32, h: f32, beat: f32) -> Vec<[f32; 4]> {
    let mut out: Vec<[f32; 4]> = Vec::with_capacity(64);
    let size = |target: usize| {
        let (w, h) = SCENES[scene].targets[target].size(w as u32, h as u32);
        (w as f32, h as f32)
    };
    match scene {
        0 => {
            {
            out.push([beat, 0., 0., 0.]);
            out.push([(12.043533333333308 + t * 1.0), 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([(0.6021766666666647 + t * 0.05), 0., 0., 0.]);
            out.push([(1.441566236964801 + t * 0.05), 0., 0., 0.]);
            out.push([(1.2043533333333294 + t * 0.1), 0., 0., 0.]);
            out.push([1.0, 1.0, 1.0, 0.0]);
            out.push([0.8117647171020508, 0.8470588326454163, 1.0, 0.0]);
            out.push([1.0, 0.9137254953384399, 0.7882353067398071, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            }
        }
        1 => {
            {
            out.push([beat, 0., 0., 0.]);
            out.extend(projection(w / h));
            out.extend(road_view(3.5182000000000038 + t * 1.0));
            out.push([(3.5182000000000038 + t * 1.0), 0., 0., 0.]);
            out.push([0., 1., 0., 0.]);
            }
            {
            let (tw, th) = (w, h);
            out.push([beat, 0., 0., 0.]);
            out.extend(columns3(road_view(3.5182000000000038 + t * 1.0)));
            out.extend(projection(w / h));
            out.extend(road_view(3.5182000000000038 + t * 1.0));
            out.push([(3.5182000000000038 + t * 1.0), 0., 0., 0.]);
            out.push([0., 1., 0., 0.]);
            out.push([2. / th, 0., 0., 0.]);
            out.push([1.0, 0.18039216101169586, 0.5411764979362488, 0.0]);
            out.push([0.6901960968971252, 0.14901961386203766, 1.0, 0.0]);
            out.push([1.0, 0.37254902720451355, 0.8156862854957581, 0.0]);
            out.push([1.0, 0.18039216101169586, 0.5411764979362488, 0.0]);
            out.push([0.6901960968971252, 0.14901961386203766, 1.0, 0.0]);
            out.push([1.0, 0.37254902720451355, 0.8156862854957581, 0.0]);
            out.push([1.0, 0.18039216101169586, 0.5411764979362488, 0.0]);
            out.push([0.6901960968971252, 0.14901961386203766, 1.0, 0.0]);
            }
            {
            let (tw, th) = (w, h);
            out.push([beat, 0., 0., 0.]);
            out.extend(columns3(road_view(3.5182000000000038 + t * 1.0)));
            out.extend(projection(w / h));
            out.extend(road_view(3.5182000000000038 + t * 1.0));
            out.push([(3.5182000000000038 + t * 1.0), 0., 0., 0.]);
            out.push([0., 1., 0., 0.]);
            out.push([2. / th, 0., 0., 0.]);
            out.push([0.21960784494876862, 0.8823529481887817, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.48235294222831726, 1.0, 0.0]);
            out.push([0.6235294342041016, 0.95686274766922, 1.0, 0.0]);
            out.push([0.21960784494876862, 0.8823529481887817, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.48235294222831726, 1.0, 0.0]);
            out.push([0.6235294342041016, 0.95686274766922, 1.0, 0.0]);
            out.push([0.21960784494876862, 0.8823529481887817, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.48235294222831726, 1.0, 0.0]);
            }
            {
            let (tw, th) = (w, h);
            out.push([beat, 0., 0., 0.]);
            out.extend(columns3(road_view(3.5182000000000038 + t * 1.0)));
            out.extend(projection(w / h));
            out.extend(road_view(3.5182000000000038 + t * 1.0));
            out.push([(3.5182000000000038 + t * 1.0), 0., 0., 0.]);
            out.push([0., 1., 0., 0.]);
            out.push([2. / th, 0., 0., 0.]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            }
            {
            let (tw, th) = (w, h);
            out.push([beat, 0., 0., 0.]);
            out.extend(columns3(road_view(3.5182000000000038 + t * 1.0)));
            out.extend(projection(w / h));
            out.extend(road_view(3.5182000000000038 + t * 1.0));
            out.push([(3.5182000000000038 + t * 1.0), 0., 0., 0.]);
            out.push([0., 1., 0., 0.]);
            out.push([2. / th, 0., 0., 0.]);
            out.push([1.0, 0.18039216101169586, 0.5411764979362488, 0.0]);
            out.push([0.6901960968971252, 0.14901961386203766, 1.0, 0.0]);
            out.push([1.0, 0.37254902720451355, 0.8156862854957581, 0.0]);
            out.push([1.0, 0.18039216101169586, 0.5411764979362488, 0.0]);
            out.push([0.6901960968971252, 0.14901961386203766, 1.0, 0.0]);
            out.push([1.0, 0.37254902720451355, 0.8156862854957581, 0.0]);
            out.push([1.0, 0.18039216101169586, 0.5411764979362488, 0.0]);
            out.push([0.6901960968971252, 0.14901961386203766, 1.0, 0.0]);
            }
            {
            let (tw, th) = (w, h);
            out.push([beat, 0., 0., 0.]);
            out.extend(columns3(road_view(3.5182000000000038 + t * 1.0)));
            out.extend(projection(w / h));
            out.extend(road_view(3.5182000000000038 + t * 1.0));
            out.push([(3.5182000000000038 + t * 1.0), 0., 0., 0.]);
            out.push([0., 1., 0., 0.]);
            out.push([2. / th, 0., 0., 0.]);
            out.push([0.21960784494876862, 0.8823529481887817, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.48235294222831726, 1.0, 0.0]);
            out.push([0.6235294342041016, 0.95686274766922, 1.0, 0.0]);
            out.push([0.21960784494876862, 0.8823529481887817, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.48235294222831726, 1.0, 0.0]);
            out.push([0.6235294342041016, 0.95686274766922, 1.0, 0.0]);
            out.push([0.21960784494876862, 0.8823529481887817, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.48235294222831726, 1.0, 0.0]);
            }
            {
            let (tw, th) = (w, h);
            out.push([beat, 0., 0., 0.]);
            out.extend(columns3(road_view(3.5182000000000038 + t * 1.0)));
            out.extend(projection(w / h));
            out.extend(road_view(3.5182000000000038 + t * 1.0));
            out.push([(3.5182000000000038 + t * 1.0), 0., 0., 0.]);
            out.push([0., 1., 0., 0.]);
            out.push([2. / th, 0., 0., 0.]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            }
            {
            out.push([beat, 0., 0., 0.]);
            out.extend(projection(w / h));
            out.extend(road_view(3.5182000000000038 + t * 1.0));
            out.push([(3.5182000000000038 + t * 1.0), 0., 0., 0.]);
            out.push([0., 1., 0., 0.]);
            }
            {
            out.push([beat, 0., 0., 0.]);
            out.extend(projection(w / h));
            out.extend(road_view(3.5182000000000038 + t * 1.0));
            out.push([(3.5182000000000038 + t * 1.0), 0., 0., 0.]);
            out.push([0., 1., 0., 0.]);
            }
            {
            let (tw, th) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.extend(columns3(road_view(3.5182000000000038 + t * 1.0)));
            out.extend(projection(w / h));
            out.extend(road_view(3.5182000000000038 + t * 1.0));
            out.push([(3.5182000000000038 + t * 1.0), 0., 0., 0.]);
            out.push([0., 1., 0., 0.]);
            out.push([2. / th, 0., 0., 0.]);
            out.push([1.0, 0.18039216101169586, 0.5411764979362488, 0.0]);
            out.push([0.6901960968971252, 0.14901961386203766, 1.0, 0.0]);
            out.push([1.0, 0.37254902720451355, 0.8156862854957581, 0.0]);
            out.push([1.0, 0.18039216101169586, 0.5411764979362488, 0.0]);
            out.push([0.6901960968971252, 0.14901961386203766, 1.0, 0.0]);
            out.push([1.0, 0.37254902720451355, 0.8156862854957581, 0.0]);
            out.push([1.0, 0.18039216101169586, 0.5411764979362488, 0.0]);
            out.push([0.6901960968971252, 0.14901961386203766, 1.0, 0.0]);
            }
            {
            let (tw, th) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.extend(columns3(road_view(3.5182000000000038 + t * 1.0)));
            out.extend(projection(w / h));
            out.extend(road_view(3.5182000000000038 + t * 1.0));
            out.push([(3.5182000000000038 + t * 1.0), 0., 0., 0.]);
            out.push([0., 1., 0., 0.]);
            out.push([2. / th, 0., 0., 0.]);
            out.push([0.21960784494876862, 0.8823529481887817, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.48235294222831726, 1.0, 0.0]);
            out.push([0.6235294342041016, 0.95686274766922, 1.0, 0.0]);
            out.push([0.21960784494876862, 0.8823529481887817, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.48235294222831726, 1.0, 0.0]);
            out.push([0.6235294342041016, 0.95686274766922, 1.0, 0.0]);
            out.push([0.21960784494876862, 0.8823529481887817, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.48235294222831726, 1.0, 0.0]);
            }
            {
            let (tw, th) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.extend(columns3(road_view(3.5182000000000038 + t * 1.0)));
            out.extend(projection(w / h));
            out.extend(road_view(3.5182000000000038 + t * 1.0));
            out.push([(3.5182000000000038 + t * 1.0), 0., 0., 0.]);
            out.push([0., 1., 0., 0.]);
            out.push([2. / th, 0., 0., 0.]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            out.push([0.3019607961177826, 0.9411764740943909, 1.0, 0.0]);
            }
            {
            let (tw, th) = size(1);
            let (iw, ih) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(2);
            let (iw, ih) = size(1);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(3);
            let (iw, ih) = size(2);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(4);
            let (iw, ih) = size(3);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(3);
            let (iw, ih) = size(4);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(2);
            let (iw, ih) = size(3);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(1);
            let (iw, ih) = size(2);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = (w, h);
            let (iw, ih) = size(1);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
        }
        2 => {
            {
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([1., 0., 0., 0.]);
            out.push([(40.996199999999426 + t * 7.7), 0., 0., 0.]);
            out.push([0.; 4]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            }
        }
        3 => {
            {
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([1., 0., 0., 0.]);
            out.push([(36.07961000001408 + t * 6.3), 0., 0., 0.]);
            out.push([0.; 4]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            }
        }
        4 => {
            {
            let (tw, th) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([(3.5390333333333257 + t * 1.0), 0., 0., 0.]);
            out.push([(2.965424144504084 + t * 0.5), 0., 0., 0.]);
            out.extend(columns3(burst_turn(2.965424144504084 + t * 0.5)));
            out.push([0., th, 0., 0.45]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([10., 0., 0., 0.]);
            }
            {
            let (iw, ih) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.push([iw, ih, 0., 0.]);
            out.push([w, h, 0., 0.]);
            }
        }
        5 => {
            {
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([(0.5607100000002235 + t * 0.1) % 1., 0., 0., 0.]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            }
        }
        6 => {
            {
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([(3.5375333333333185 + t * 1.0), 0., 0., 0.]);
            out.push([0.8075157999992371, 0.14028432965278625, -2.4320578575134277, 0.0]);
            out.push([0.896174430847168, 0.1661178469657898, -3.3882904052734375, 0.0]);
            out.push([0.584926962852478, 0.23220396041870117, -1.391141653060913, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            }
        }
        7 => {
            {
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([(28.999619672723256 + t * 0.2), 0., 0., 0.]);
            out.push([0.; 4]);
            out.push([0.; 4]);
            }
        }
        8 => {
            {
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([1., 0., 0., 0.]);
            out.push([(3.506100000001477 + t * 1.0), 0., 0., 0.]);
            out.push([w * 0.5, h * -0.2, 0., 0.]);
            out.push([w.max(h), 0., 0., 0.]);
            out.push([w * 0.5, h * 0.5, 0., 16.]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            }
        }
        9 => {
            {
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([(3.5101999999999838 + t * 1.0), 0., 0., 0.]);
            out.push([0.3529411852359772, 0.12156862765550613, 0.29019609093666077, 0.0]);
            out.push([0.7607843279838562, 0.2549019753932953, 0.41960784792900085, 0.0]);
            out.push([1.0, 0.47843137383461, 0.3607843220233917, 0.0]);
            out.push([1.0, 0.6901960968971252, 0.47843137383461, 0.0]);
            out.push([1.0, 0.8901960849761963, 0.7215686440467834, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([(t * 60.).floor() % 997., 0., 0., 0.]);
            out.push([(3.5101999999999838 + t * 1.0), 0., 0., 0.]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            }
        }
        10 => {
            {
            let (tw, th) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([(1.4185733333333321 + t * 0.4), 0., 0., 0.]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            }
            {
            let (tw, th) = (w, h);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([(1.4185733333333321 + t * 0.4), 0., 0., 0.]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([1. / w, 1. / h, 0., 0.]);
            }
        }
        11 => {
            {
            let (tw, th) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([w / tw, h / th, 0., 0.]);
            out.push([(0.42519999999999886 + t * 0.12) % 289., 0., 0., 0.]);
            out.push([h * 1.866, 0., 0., 0.]);
            out.push([0., h, 0., w.max(h) * 0.28]);
            }
            {
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            }
        }
        12 => {
            {
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([(3.5320333333333203 + t * 1.0), 0., 0., 0.]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            }
        }
        13 => {
            {
            let (tw, th) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.push([(1.0191551999999997 + t * 0.288), 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([((1.0191551999999997 + t * 0.288) * 0.3).cos(), ((1.0191551999999997 + t * 0.288) * 0.3).sin(), 0., 0.]);
            }
            {
            let (iw, ih) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.push([iw, ih, 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([w / h, 1., 0., 0.]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            out.push([0.0, 0.0, 0.0, 0.0]);
            }
        }
        14 => {
            {
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([(9.339374615592819 + t * 0.03), 0., 0., 0.]);
            out.push([(3.0561893084132326 + t * 0.03), 0., 0., 0.]);
            out.push([0.3144790530204773, 0.5206612944602966, 1.0, 0.0]);
            out.push([1.0, 1.0, 1.0, 0.0]);
            out.push([0.22889657318592072, 0.13016532361507416, 1.0, 0.0]);
            out.push([0.22889657318592072, 0.13016532361507416, 1.0, 0.0]);
            out.push([0.22889657318592072, 0.13016532361507416, 1.0, 0.0]);
            out.push([0.22889657318592072, 0.13016532361507416, 1.0, 0.0]);
            out.push([0.22889657318592072, 0.13016532361507416, 1.0, 0.0]);
            out.push([0.22889657318592072, 0.13016532361507416, 1.0, 0.0]);
            }
            {
            let (tw, th) = size(1);
            let (iw, ih) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            }
            {
            let (tw, th) = size(2);
            let (iw, ih) = size(1);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([1. / iw, 0., 0., 0.]);
            }
            {
            let (tw, th) = size(1);
            let (iw, ih) = size(2);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([0., 1. / ih, 0., 0.]);
            }
            {
            let (tw, th) = size(3);
            let (iw, ih) = size(1);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            }
            {
            let (tw, th) = size(4);
            let (iw, ih) = size(3);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([1. / iw, 0., 0., 0.]);
            }
            {
            let (tw, th) = size(3);
            let (iw, ih) = size(4);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([0., 1. / ih, 0., 0.]);
            }
            {
            let (tw, th) = size(5);
            let (iw, ih) = size(3);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            }
            {
            let (tw, th) = size(6);
            let (iw, ih) = size(5);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([1. / iw, 0., 0., 0.]);
            }
            {
            let (tw, th) = size(5);
            let (iw, ih) = size(6);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([0., 1. / ih, 0., 0.]);
            }
            {
            let (tw, th) = size(7);
            let (iw, ih) = size(5);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            }
            {
            let (tw, th) = size(8);
            let (iw, ih) = size(7);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([1. / iw, 0., 0., 0.]);
            }
            {
            let (tw, th) = size(7);
            let (iw, ih) = size(8);
            out.push([beat, 0., 0., 0.]);
            out.push([tw, th, 0., 0.]);
            out.push([0., 1. / ih, 0., 0.]);
            }
            {
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            }
        }
        15 => {
            {
            let (tw, th) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([(3.543033333333318 + t * 1.0), 0., 0., 0.]);
            out.push([w / tw, h / th, 0., 0.]);
            }
            {
            let (tw, th) = size(1);
            let (iw, ih) = size(0);
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([(3.543033333333318 + t * 1.0), 0., 0., 0.]);
            out.push([w / tw, h / th, 0., 0.]);
            out.push([iw, ih, 0., 0.]);
            out.push([w, h, 0., 0.]);
            }
            {
            let (tw, th) = size(2);
            let (iw, ih) = size(1);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(3);
            let (iw, ih) = size(2);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(4);
            let (iw, ih) = size(3);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(5);
            let (iw, ih) = size(4);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(6);
            let (iw, ih) = size(5);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(7);
            let (iw, ih) = size(6);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(8);
            let (iw, ih) = size(7);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            let (tw, th) = size(9);
            let (iw, ih) = size(8);
            out.push([beat, 0., 0., 0.]);
            out.push([1. / iw, 1. / ih, 0., 0.]);
            out.push([tw, th, 0., 0.]);
            }
            {
            out.push([beat, 0., 0., 0.]);
            out.push([w, h, 0., 0.]);
            out.push([(3.543033333333318 + t * 1.0), 0., 0., 0.]);
            out.push([0., h, 0., 0.]);
            }
        }
        _ => {}
    }
    out
}
