<div align="center">

# TUXIXI Terminal

Small terminal emulator for Linux, written in Rust.

[![Rust](https://img.shields.io/badge/Rust-1.75%2B-orange)](https://www.rust-lang.org/) ![GTK4 + VTE](https://img.shields.io/badge/GUI-GTK4%20%2B%20VTE%20(Python%20parity)-blue) ![Platform](https://img.shields.io/badge/Platform-Linux-green) ![License](https://img.shields.io/badge/License-GPL--3.0-yellow)

</div>

A Rust core terminal that mirrors the TUXIXI Python terminal: a built-in
VT parser over a PTY, your own shell (Bash, Zsh, Fish), TrueColor, 32
built-in themes, scrollback, and a GTK4 + VTE window (same GUI stack the
Python version uses). The winit + OpenGL stack from the old build still
works and is available behind the `winit-gui` feature.

## Install

Install the latest release with a single command — the installer downloads
the binary and sets it up in `~/.local` for you:

```bash
curl -fsSL https://raw.githubusercontent.com/ranonimolan/TUXIXI-Terminal/main/install.sh | bash
```

No root required and no GUI system libraries needed at runtime: the binary
is statically linked against everything it needs at build time (fontconfig
at runtime is optional — there is a built-in font-path fallback).

Prefer to review the script before running it?

```bash
curl -fsSL -o install.sh https://raw.githubusercontent.com/ranonimolan/TUXIXI-Terminal/main/install.sh
less install.sh
chmod +x install.sh && ./install.sh
```

To uninstall, delete `~/.local/bin/tuxixi`, the
`~/.local/share/applications/org.tuxixi.Terminal.desktop` file and
`~/.local/share/icons/hicolor/512x512/apps/tuxixi.svg`.

Build from source (needs GTK4 dev packages):

```bash
cargo build --release --features gui
./target/release/tuxixi
```

## CLI

```bash
tuxixi --help        # commands and shortcuts
tuxixi --version     # version information
tuxixi --sys         # kernel, uptime, load, RAM, disk
tuxixi --ip          # interface, internal and external IP
tuxixi --about       # ASCII about card
tuxixi theme list    # show all themes (current one marked)
tuxixi theme set Dracula  # switch and persist
tuxixi theme next         # cycle
tuxixi update            # update the binary and the themes
tuxixi update --self     # update the tuxixi binary itself
tuxixi update --theme    # sync the theme collection
tuxixi update --check    # only show what would change
```

## Themes

TUXIXI ships with **32 built-in themes — the real upstream theme files**,
fetched straight from their creators (via the MIT-licensed
[iTerm2-Color-Schemes](https://github.com/mbadolato/iTerm2-Color-Schemes)
collection): TokyoNight (the default), Dracula, Nord, Gruvbox Dark/Light,
Catppuccin (all four flavors), Solarized, Rosé Pine, Kanagawa, Everforest,
and more. Because the original files are used as-is, each theme carries
its complete 16-color ANSI palette, not just a background/foreground pair.

Change the theme with `Ctrl+Shift+T`, or from the command line (see the CLI
block above).

### Your own themes — any format

Drop theme files into `~/.config/tuxixi/themes/` — the directory is
scanned recursively, so you can `git clone` a whole theme repository
into it and TUXIXI picks the files up on the next start. Supported
formats, parsed directly without any conversion:

| Format | Files | Source example |
| --- | --- | --- |
| iTerm2 | `.itermcolors` | `git clone https://github.com/mbadolato/iTerm2-Color-Schemes ~/.config/tuxixi/themes/` |
| Alacritty | `.toml`, `.yml` | `git clone https://github.com/alacritty/alacritty-theme ~/.config/tuxixi/themes/` |
| kitty | `.conf` | any kitty theme collection |
| TUXIXI native | `.json` | see below |

```json
{
  "name": "My Theme",
  "background": "#1A1B26",
  "foreground": "#A9B1D6",
  "cursor": "#A9B1D6",
  "palette": ["#000000", "... up to 16 colors ..."]
}
```

Only `cursor` is optional (defaults to the foreground); `palette` is
optional too. A user file whose display name matches a built-in
overrides it. Old hand-made theme copies that were once installed are
detected by hash and cleaned up automatically by `tuxixi update --theme`
— files you created or edited yourself are never touched.

## Features

- **GTK4 + VTE window** (`--features gui`, the default GUI): shell spawn,
  font + theme application, Ctrl+Shift shortcuts
  (`T` cycle theme, `G` glass toggle, `+`/`-` font size, `S` winter snow,
  `D` Theme Studio), update notification bar with a 24h cached self-check.
- **Winter snow**: Cairo snowbank overlay plus optional ultra-light
  snowfall (Ctrl+Shift+S).
- **Split panes**: GTK4 Paned helper (split helper in `src/gui/split.rs`).
- **Theme Studio** dialog (`Ctrl+Shift+D`) for picking a theme.
- **Glass mode**: `Ctrl+Shift+G` makes the background translucent and asks
  the compositor (KWin / picom) to blur what is behind the window; stored
  in `~/.config/tuxixi/config.json` as `glass` / `glass_opacity`.
- **Updates**: `tuxixi update` keeps your installation fresh — every
  file compared by SHA-256, new copies downloaded only when the local
  hash differs. `--self` replaces the binary atomically after a hash
  check; `--theme` syncs the theme collection (local edits backed up as
  `.bak`).
- **Terminal core**: VT emulation, TrueColor, capped scrollback,
  copy/paste via the clipboard helpers, PTY management with resize
  propagation.

## Config

Settings live in `~/.config/tuxixi/config.json` (created with defaults on
first run). The file is read by the CLI and the GUI; changes made in the
GUI are persisted there.

## License

GPL-3.0. See [LICENSE](LICENSE).
