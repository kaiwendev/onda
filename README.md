<p align="center">
  <img src="docs/banner.png" alt="Onda: your Spotify, in liquid glass. Native, and written in Rust.">
</p>

<p align="center">
  <a href="#download"><b>Download</b></a> &nbsp;·&nbsp;
  <a href="#what-it-does"><b>Features</b></a> &nbsp;·&nbsp;
  <a href="#themes"><b>Themes</b></a> &nbsp;·&nbsp;
  <a href="#build"><b>Build</b></a> &nbsp;·&nbsp;
  <a href="RELEASE_NOTES.md"><b>What’s new</b></a>
</p>

Onda is a native desktop music client for Spotify with a liquid glass look. Lyrics move with the song, the sound bends the way you like it, and the whole app can change its colors.

You sign in with your own Spotify account, and some things need Premium. This is an early test version, so expect rough edges.

## Download

**[Download Onda for Windows](https://github.com/kaiwendev/onda/raw/main/app/Onda.exe)** (64-bit, version 0.2.0-alpha.1)

Onda is [not signed](CODE_SIGNING.md), so Windows may warn about an unknown publisher the first time you open it.

There are no downloads for [Linux](LINUX.md) or [macOS](MACOS.md) yet. Their guides explain how to build it, but nobody has tried them so far.

## What it does

| | |
| :---: | :---: |
| ![Lyrics in the Vine style, with the Customize panel](docs/screenshots/lyrics-customize.jpg) | ![Home with a live wallpaper](docs/screenshots/wallpaper-home.jpg) |
| **Lyrics that move**<br>Pick a style, then change the font, color and movement | **Live wallpapers**<br>From Wallpaper Engine, on Windows |
| ![The big player](docs/screenshots/player.jpg) | ![The page of an artist](docs/screenshots/artist.jpg) |
| **The big player**<br>The cover and the controls, and nothing else | **Artists**<br>Popular songs and albums in one place |
| ![Your listening](docs/screenshots/stats.jpg) | ![Liked Songs](docs/screenshots/liked-songs.jpg) |
| **Your listening**<br>Top songs, top artists and when you listen | **Liked Songs**<br>Sort them, download them or mix them |

- **Sound looks:** slowed + reverb, nightcore, 8D and more.
- **Lyric cards:** share your favorite lines as a picture.
- **Sing along:** karaoke with a quieter singer, a lyric quiz, and translated lyrics.
- **Your listening:** top songs, top artists and a story of your week, month or year, counted only on your computer.
- **Moods and smart lists:** Chill, Hype, Focus and Sad from your liked songs, and lists that fill themselves.
- **A sound for each list:** a playlist or album can keep its own speed and effects.
- **Quick search:** <kbd>Ctrl</kbd> + <kbd>J</kbd> finds songs, playlists, pages and actions.
- **Music alarm:** wakes you with a list that slowly gets louder.
- **Only on Windows:** floating lyrics on top of other apps, lyric videos, and a game mode that lets your game go first.

The [release notes](RELEASE_NOTES.md) have the full list.

## Themes

![The sixteen moving themes of Onda](docs/themes.png)

Sixteen moving themes come with the app, next to the two base looks, Onda Glass and Onda Flat. You can also [make your own](themes/README.md) with a small CSS file.

## Build

You need Rust 1.90 or newer. On Windows you also need the Microsoft C++ Build Tools with the Windows SDK.

```sh
cargo run --release -p onda
cargo test --locked --workspace
```

[CONTRIBUTING.md](CONTRIBUTING.md) shows where everything is in the code.

## Credits

Onda is designed and developed by **kaiwen** ([kaiwendev](https://github.com/kaiwendev)). The moving lyrics, moving themes and sound looks are Onda’s own, with theme backgrounds adapted from [React Bits](https://github.com/DavidHDev/react-bits).

It was inspired by [Rustify](https://github.com/Davidonchik/rustify) and includes code from it, under the MIT License. Everyone else whose work is in Onda is in the [third-party notices](THIRD-PARTY-NOTICES.md).

See the [license](LICENSE) for what you may do with Onda. Onda is not affiliated with, endorsed by, or sponsored by Spotify AB.
