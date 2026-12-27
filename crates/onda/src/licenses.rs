//! The licences of Onda and of what it is made with. They come with every copy of the program.
use std::io;

const TEXTS: [(&str, &str); 7] = [
    ("Onda", include_str!("../../../LICENSE")),
    ("Made by others, with Rustify", include_str!("../../../THIRD-PARTY-NOTICES.md")),
    ("Playback resources", include_str!("../../onda-core/src/playplay/data/NOTICE.md")),
    ("Reverb and 8D", include_str!("../../onda-audio/NOTICE.md")),
    ("Readings of lyrics", include_str!("../../onda-core/src/readings/data/NOTICE.md")),
    ("Moving backgrounds, from React Bits", include_str!("moving/LICENSE-REACT-BITS.md")),
    ("Font Manrope", include_str!("../../../assets/fonts/OFL.txt")),
];

fn all() -> String {
    TEXTS.map(|(name, text)| format!("{}\n{name}\n{0}\n\n{}\n", "=".repeat(80), text.trim())).join("\n")
}
/// Shows them in the text editor of the system. `false` when the file could not be written.
pub fn open() -> bool {
    let path = onda_core::user_data::data_dir().join("Onda licenses.txt");
    let written = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| -> io::Result<()> { std::fs::write(&path, all()) });
    if written.is_ok() {
        crate::css::open_file(&path)
    }
    written.is_ok()
}

#[test]
fn every_notice_is_in_it() {
    let all = all();
    for part in ["kaiwen", "Rustify contributors", "Permission is hereby granted", "SpotiRip-Lossless", "CC BY-NC-SA 4.0", "KEMAR", "SIL OPEN FONT LICENSE", "David Haz"] {
        assert!(all.contains(part), "{part} is missing")
    }
}
