<p align="center">
  <img src="assets/onda_logo.png" width="104" alt="Onda logo">
</p>

<h1 align="center">Onda</h1>

Onda is a native desktop music client for Spotify, written in Rust, with a liquid glass look.
You sign in with your own Spotify account, and some things need Premium. This is an early test version: expect rough edges.

![Onda, the home page with the sound looks](docs/screenshots/onda-home.png)

| | |
| --- | --- |
| ![Lyrics with their own look](docs/screenshots/onda-lyrics.png) | ![A moving lyric style](docs/screenshots/onda-lyric-style.png) |
| ![Your listening](docs/screenshots/onda-stats.png) | ![A lyric card](docs/screenshots/onda-lyric-card.png) |

The songs in these pictures are made up.

### Wallpapers, lyrics and themes

![Home with a live wallpaper](docs/screenshots/wallpaper-home.jpg)

| | |
| --- | --- |
| ![The player with a live wallpaper](docs/screenshots/wallpaper-player.jpg) | ![Lyrics in the Vine style](docs/screenshots/lyrics-vine.jpg) |
| ![The Blood Moon theme](docs/screenshots/theme-blood-moon.jpg) | ![The Thunder theme](docs/screenshots/theme-thunder.jpg) |

Onda is built and designed by **kaiwen** ([kaiwendev](https://github.com/kaiwendev)).
Onda is not affiliated with, endorsed by, or sponsored by Spotify AB.

## Build

You need Rust, and on Windows the Microsoft C++ Build Tools with the Windows SDK.

```sh
cargo run --release -p onda
cargo test --locked --workspace