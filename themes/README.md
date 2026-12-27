# Themes

Every `.css` file in this folder comes with the app and is on its **Themes** page. There are two kinds:

- A **theme** has a line with `@base`. It starts from one of the two versions of the interface, changes its
  corners, gaps, sizes and glass, and may bring its own colors along. The two versions themselves are
  themes as well: [`liquid-glass.css`](liquid-glass.css) and [`spotify.css`](spotify.css).
- A **color theme** has no such line and only changes colors. It goes with every theme.

Press **New theme** or **New color theme** on the page to make one: a copy of what you have now opens in
your editor, and the app changes with every save. [AGENTS.md](AGENTS.md) lists everything that can be
changed, and **Copy guide for an AI** copies it for an assistant.

A new file in this folder also has to go into `SHELF` in `crates/onda/src/themes.rs`. A test compares
the two.

A color or two that nobody else needs belong into **Custom CSS**, under **Only for you** on the same page.
[CUSTOM_CSS.md](CUSTOM_CSS.md) is the guide for it.

A theme only holds numbers and colors: the app reads the variables it knows and nothing else, so a theme
cannot run code, load pictures or reach the network.
