<p align="center">
  <img src="docs/art/hero.svg" width="100%" alt="Onda. Your music, your mood. The home page of the app, with waves flowing behind it.">
</p>

<p align="center">
  <a href="https://github.com/kaiwendev/onda/raw/main/app/Onda.exe"><img src="docs/art/button-download.svg" height="56" alt="Download for Windows"></a>
  &nbsp;
  <a href="RELEASE_NOTES.md"><img src="docs/art/button-news.svg" height="56" alt="What’s new"></a>
</p>

<p align="center">
  A Spotify client that bends the sound to your mood.<br>
  <sub>Native, written in Rust · Early test version 0.2.0-alpha.1 · Windows 64-bit · Some things need Spotify Premium</sub>
</p>

<br>

<p align="center">
  <img src="docs/art/sound.svg" width="100%" alt="Bend the sound. One tap changes how any song feels: Slowed + reverb at 0.85× speed, Deep &amp; dreamy at 0.78×, Nightcore at 1.25×, 8D all around you, and Late night, warm and quiet.">
</p>

<p align="center">
  <b>Make it yours.</b> Set the speed, reverb, room size, bass, warmth and 8D circle yourself,<br>and let each playlist or album keep its own sound.
</p>

<p align="center">
  <img src="docs/art/moods.svg" width="100%" alt="What’s the mood? Onda builds the list from your own liked songs. Chill: slow and easy. Hype: fast, 122 BPM and up. Focus: a steady beat. Sad: slow, in a minor key.">
</p>

<p align="center">
  <b>And lists that fill themselves:</b> forgotten favorites, most played this month,<br>newly liked, and liked but never played.
</p>

<br>

<p align="center">
  <img src="docs/art/lyrics.svg" width="100%" alt="Lyrics that move. Fifteen styles, and this one is Vine: every word grows out of the last.">
</p>

<p align="center">
  <img src="docs/art/card-wallpaper.svg" width="49%" alt="Your wallpaper, inside. Live, from Wallpaper Engine.">
  <img src="docs/art/card-player.svg" width="49%" alt="Just the song. A big player with nothing in the way.">
</p>

<p align="center">
  <img src="docs/art/card-listening.svg" width="49%" alt="Your listening, counted only on your computer.">
  <img src="docs/art/card-artist.svg" width="49%" alt="Every artist, with songs and albums on one page.">
</p>

<p align="center">
  <img src="docs/art/themes.svg" width="100%" alt="The sixteen moving themes: Blood Moon, Frostbite, Gold Rush, Lagoon, Matcha, Meteor, Midnight Drive, Moonlight, Onda Black, Peach Soda, Pearl, Plasma, Portal, Thunder, Toxic and Ultraviolet.">
</p>

<p align="center">
  <b>Sixteen themes that move with you.</b> Or <a href="themes/README.md">make your own</a> with a small CSS file.
</p>

<br>

## And there’s more

| | |
| :--- | :--- |
| **Sing along** | Karaoke with a quieter singer, a lyric quiz and translated lyrics. |
| **Lyric cards** | Share your favorite lines as a picture, or as a video on Windows. |
| **Quick search** | <kbd>Ctrl</kbd> + <kbd>J</kbd> finds songs, playlists, pages and actions. |
| **Music alarm** | Wakes you with a list that slowly gets louder. |
| **Floating lyrics** | A small box on top of your other apps, on Windows. |
| **Game mode** | Onda steps back while you play, on Windows. |

The [release notes](RELEASE_NOTES.md) have the full list.

## Download

**[Get Onda for Windows](https://github.com/kaiwendev/onda/raw/main/app/Onda.exe)** and sign in with your own Spotify account. Onda is [not signed](CODE_SIGNING.md), so Windows may warn about an unknown publisher the first time you open it.

There are no downloads for [Linux](LINUX.md) or [macOS](MACOS.md) yet. Their guides explain how to build it, but nobody has tried them so far.

<a name="build"></a>
<details>
<summary><b>Build it yourself</b></summary>
<br>

You need Rust 1.90 or newer. On Windows you also need the Microsoft C++ Build Tools with the Windows SDK.

```sh
cargo run --release -p onda
cargo test --locked --workspace
```

[CONTRIBUTING.md](CONTRIBUTING.md) shows where everything is in the code.

</details>

## Credits

Onda is designed and developed by **kaiwen** ([kaiwendev](https://github.com/kaiwendev)). The moving lyrics, moving themes and sound looks are Onda’s own, with theme backgrounds adapted from [React Bits](https://github.com/DavidHDev/react-bits).

It was inspired by [Rustify](https://github.com/Davidonchik/rustify) and includes code from it, under the MIT License. Everyone else whose work is in Onda is in the [third-party notices](THIRD-PARTY-NOTICES.md).

<sub>See the [license](LICENSE) for what you may do with Onda. Onda is not affiliated with, endorsed by, or sponsored by Spotify AB.</sub>
