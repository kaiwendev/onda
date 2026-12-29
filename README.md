<p align="center"><img src="docs/page/hero.webp" width="100%" align="top" alt="Onda. Bend the sound to your mood. A Spotify app for your computer. Slow songs down, spin them around you, and watch the lyrics perform."><a href="https://github.com/kaiwendev/onda/releases/download/v0.2.0-alpha.1/Onda-0.2.0-alpha.1-windows-x86_64-Setup.exe"><img src="docs/page/btn-download.webp" width="50%" align="top" alt="Download for Windows"></a><a href="https://ondamusic.xyz"><img src="docs/page/btn-website.webp" width="50%" align="top" alt="Open the website"></a><img src="docs/page/win.webp" width="100%" align="top" alt="The big player of Onda with a large cover, on a moving violet background."></p>

<p align="center">
  <b><a href="#download">Download</a></b> &nbsp;·&nbsp; <a href="#features">Everything inside</a> &nbsp;·&nbsp; <a href="#data-and-privacy">Privacy</a> &nbsp;·&nbsp; <a href="themes/README.md">Make a theme</a> &nbsp;·&nbsp; <a href="RELEASE_NOTES.md">What’s new</a>
</p>

https://github.com/user-attachments/assets/de7224fe-c2d1-4b92-b998-7874da8d3664

<p align="center"><img src="docs/page/sound.webp" width="100%" align="top" alt="One song. Bend it. A wave of light changes with each sound look. Slowed + reverb: 0.85× speed, big room. Nightcore: 1.25× speed, lifted. 8D: it circles your head. Deep &amp; dreamy: 0.78× speed, far away. Late night: warm and quiet."><img src="docs/page/moods.webp" width="100%" align="top" alt="Your liked songs, sorted by feeling. Chill: slow and easy. Hype: fast, 122 BPM and up. Focus: a steady beat. Sad: slow, in a minor key."><img src="docs/page/lyrics.webp" width="100%" align="top" alt="Lyrics that perform. Four of the fifteen styles, filmed in the app: Tunnel, Slam, Stardust and Vine."><a href="themes/README.md"><img src="docs/page/themes.webp" width="100%" align="top" alt="Sixteen worlds. The moving themes: Blood Moon, Frostbite, Gold Rush, Lagoon, Matcha, Meteor, Midnight Drive, Moonlight, Onda Black, Peach Soda, Pearl, Plasma, Portal, Thunder, Toxic and Ultraviolet."></a><img src="docs/page/player.webp" width="100%" align="top" alt="Covers come alive, as a turning record or inside a ring of light. Below: karaoke, the lyric quiz and lyric cards."><img src="docs/page/get.webp" width="100%" align="top" alt="Take it home."><a href="https://github.com/kaiwendev/onda/releases/download/v0.2.0-alpha.1/Onda-0.2.0-alpha.1-windows-x86_64-Setup.exe"><img src="docs/page/get-windows.webp" width="34.6667%" align="top" alt="Windows: setup, ready"></a><a href="#installing-on-linux"><img src="docs/page/get-linux.webp" width="30.6666%" align="top" alt="Linux: early test"></a><a href="#installing-on-macos"><img src="docs/page/get-macos.webp" width="34.6667%" align="top" alt="macOS: early test"></a><img src="docs/page/end.webp" width="100%" align="top" alt="Onda"></p>

## Download

### Installing on Windows

1. Download the [setup version](https://github.com/kaiwendev/onda/releases/download/v0.2.0-alpha.1/Onda-0.2.0-alpha.1-windows-x86_64-Setup.exe), open it and choose **Install**. That adds Onda to your Start menu. Onda is [not signed](CODE_SIGNING.md), so Windows may warn about an unknown publisher the first time.
2. Sign in with your own Spotify account. Some things need Premium.
3. To remove Onda, use the Windows settings, like with any other app.

Rather not install anything? The [single file](https://github.com/kaiwendev/onda/releases/download/v0.2.0-alpha.1/Onda-0.2.0-alpha.1-windows-x86_64.exe) just opens. You can still install it later in **Settings → Install setup version**.

This is an early test version, so expect rough edges.

### Installing on macOS

1. Download the [ZIP](https://github.com/kaiwendev/onda/releases/download/v0.2.0-alpha.1/Onda-0.2.0-alpha.1-macos-universal.zip), open it and drag **Onda** into **Applications**. It is made for macOS 12 or newer.
2. Open Onda. It has no Apple developer ID, so macOS says that it cannot check the developer. Close the message, go to **System Settings → Privacy & Security** and click **Open Anyway**. On older versions of macOS, right-click Onda and choose **Open**.
3. Sign in with your own Spotify account.

This is an early test version that one person has tried so far, so please [say how it goes](https://github.com/kaiwendev/onda/issues). [macOS notes](MACOS.md) has more.

### Installing on Linux

Download the file for your system, open a terminal in that folder, and run its line:

| Your system | File | Command |
| :--- | :--- | :--- |
| Ubuntu 24.04+, Debian 13+ | [DEB](https://github.com/kaiwendev/onda/releases/download/v0.2.0-alpha.1/onda_0.2.0-alpha.1_amd64.deb) | `sudo apt install ./onda_0.2.0-alpha.1_amd64.deb` |
| Fedora | [RPM](https://github.com/kaiwendev/onda/releases/download/v0.2.0-alpha.1/onda-0.2.0-alpha.1-1.x86_64.rpm) | `sudo dnf install ./onda-0.2.0-alpha.1-1.x86_64.rpm` |
| Arch, Manjaro | [PKG](https://github.com/kaiwendev/onda/releases/download/v0.2.0-alpha.1/onda-0.2.0-alpha.1-1-x86_64.pkg.tar.zst) | `sudo pacman -U ./onda-0.2.0-alpha.1-1-x86_64.pkg.tar.zst` |
| Others | [AppImage](https://github.com/kaiwendev/onda/releases/download/v0.2.0-alpha.1/Onda-0.2.0-alpha.1-x86_64.AppImage) | `chmod +x Onda-0.2.0-alpha.1-x86_64.AppImage && ./Onda-0.2.0-alpha.1-x86_64.AppImage` |

Onda opens on Ubuntu, Debian, Fedora and Arch. Sound and signing in have not been tried on Linux yet, so please [say how it goes](https://github.com/kaiwendev/onda/issues). [All Linux files](https://github.com/kaiwendev/onda/releases/tag/v0.2.0-alpha.1), with a Flatpak, a Snap and checksums, are in the release.

## Features

| | |
| :--- | :--- |
| **Sound looks** | Slowed + reverb, Deep & dreamy, Nightcore, 8D, Karaoke and Late night, with sliders for your own. |
| **Moods** | Chill, Hype, Focus and Sad from your liked songs, and lists that fill themselves. |
| **Lyrics** | Fifteen styles, a lyric quiz, translations, and lyric cards to share. |
| **Equalizer** | Presets, a limiter, a spectrum, and effects such as Underwater, Lo-Fi and Echo. |
| **Mixes** | Songs of a playlist blend into each other on the beat. |
| **Your listening** | Top songs and artists, and a story of your week, month or year. |
| **Quick search** | <kbd>Ctrl</kbd> + <kbd>J</kbd> finds songs, playlists, pages and actions. |
| **Music alarm** | Wakes you with a list that slowly gets louder. |
| **Spotify Connect** | Control Onda from your phone, or your other devices from Onda. In beta. |
| **Discord** | Show your friends what you are playing. |
| **Only on Windows** | Live wallpapers, floating lyrics, lyric videos and game mode. |
| **Languages** | English, German, Spanish, French, Indonesian, Polish and Russian. |

The [release notes](RELEASE_NOTES.md) have the full list.

## Data and privacy

- **On your computer:** your sign-in, settings and listening numbers stay in Onda’s own folder: `%LOCALAPPDATA%\onda` on Windows, `~/Library/Application Support/onda` on macOS and `~/.local/share/onda` on Linux.
- **With Spotify:** Spotify Connect is on at first. It tells Spotify what you play, so your phone can control Onda. You can turn it off in the settings.
- **Translated lyrics:** off at first. When you turn them on, the words of a song go to the free service MyMemory. Nothing about you is sent.

## Limits

- Music videos and video podcasts do not play.
- Onda does not update itself yet. Look here for new versions.
- Spotify Connect is in beta.

## Build it yourself

You need Rust 1.90 or newer. On Windows you also need the Microsoft C++ Build Tools with the Windows SDK. [LINUX.md](LINUX.md#building-from-source) and [MACOS.md](MACOS.md) say what the others need.

```sh
cargo run --release -p onda
cargo test --locked --workspace
```

[CONTRIBUTING.md](CONTRIBUTING.md) shows where everything is in the code.

## Credits

Onda is designed and developed by **kaiwen** ([kaiwendev](https://github.com/kaiwendev)). The moving lyrics, moving themes and sound looks are Onda’s own, with theme backgrounds adapted from [React Bits](https://github.com/DavidHDev/react-bits).

It was inspired by [Rustify](https://github.com/Davidonchik/rustify) and includes code from it, under the MIT License. Everyone else whose work is in Onda is in the [third-party notices](THIRD-PARTY-NOTICES.md).

<sub>See the [license](LICENSE) for what you may do with Onda. Onda is not affiliated with, endorsed by, or sponsored by Spotify AB.</sub>
