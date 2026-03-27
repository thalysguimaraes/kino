<p align="center">
  <img src="assets/logo.png" width="128" height="128" alt="kino logo">
</p>

<h1 align="center">kino</h1>

<p align="center">
  A keyboard-first media studio for the terminal.
</p>

---

Wraps FFmpeg in a fast, keyboard-driven TUI. Browse files, inspect metadata, configure operations, preview the exact command, and run jobs — all from one screen.

## Features

- **Unified workspace** — file browser, metadata inspector, operation config, and command preview in four panels
- **12 FFmpeg operations** — convert, remux, resize, crop, trim, extract frames, thumbnail, image sequence, slideshow, audio extract, remove audio, GIF/WebP
- **Structured field editing** — cycle formats and codecs with arrow keys, no typing
- **Smart file browser** — media-only by default, fuzzy search with `/`
- **Command transparency** — shows the exact FFmpeg command before execution
- **Jobs queue** — run, queue, and browse job history
- **AI image generation** — generate images via Google Gemini
- **AI image upscaling** — 4x upscale via fal.ai AuraSR v2

## Install

### From releases

Download the latest binary from [Releases](https://github.com/thalysguimaraes/kino/releases).

### From source

Requires [Rust](https://rustup.rs/) and [FFmpeg](https://ffmpeg.org/):

```sh
git clone https://github.com/thalysguimaraes/kino.git
cd kino
cargo build --release
cp target/release/kino ~/.local/bin/
```

## Usage

```sh
kino                    # launch in current directory
kino ~/Videos/clip.mp4  # open a specific file
kino ~/Pictures/        # open a directory
```

### Keybindings

| Key | Action |
|-----|--------|
| `F1`-`F4` | Switch screen (Workspace, Jobs, Generate, Settings) |
| `Tab` | Next panel |
| `j`/`k` | Navigate |
| `h`/`l` | Switch operation |
| `/` | Fuzzy filter files |
| `.` | Toggle hidden/non-media files |
| `r` | Run job |
| `c` | Copy command to clipboard |
| `u` | AI upscale image |
| `q` | Quit |

### AI features

- **Image generation**: Set `GEMINI_API_KEY`, go to Generate screen (`F3`)
- **Image upscaling**: Set `FAL_KEY`, select an image, focus Inspector, press `u`

## Built with

Rust, [Ratatui](https://ratatui.rs/)

## License

MIT
