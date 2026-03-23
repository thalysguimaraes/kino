<p align="center">
  <img src="assets/logo.png" width="128" height="128" alt="kino logo">
</p>

<h1 align="center">kino</h1>

<p align="center">
  A keyboard-first media studio for the terminal.
</p>

<p align="center">
  <a href="#install">Install</a> &middot;
  <a href="#features">Features</a> &middot;
  <a href="#usage">Usage</a> &middot;
  <a href="#keybindings">Keybindings</a> &middot;
  <a href="#ai-generation">AI Generation</a>
</p>

---

**kino** wraps FFmpeg in a fast, keyboard-driven TUI. Browse files, inspect metadata, configure operations, preview commands, and run jobs — all from one screen. No memorizing flags.

## Install

### From GitHub Releases

Download the latest binary for your platform from [Releases](https://github.com/thalysguimaraes/kino/releases).

```sh
# macOS (Apple Silicon)
curl -L https://github.com/thalysguimaraes/kino/releases/latest/download/kino-macos-arm64.tar.gz | tar xz
sudo mv kino /usr/local/bin/

# macOS (Intel)
curl -L https://github.com/thalysguimaraes/kino/releases/latest/download/kino-macos-amd64.tar.gz | tar xz
sudo mv kino /usr/local/bin/

# Linux (x86_64)
curl -L https://github.com/thalysguimaraes/kino/releases/latest/download/kino-linux-amd64.tar.gz | tar xz
sudo mv kino /usr/local/bin/
```

### From Source

Requires [Rust](https://rustup.rs/) and [FFmpeg](https://ffmpeg.org/).

```sh
git clone https://github.com/thalysguimaraes/kino.git
cd kino
cargo build --release
cp target/release/kino ~/.local/bin/
```

### Prerequisites

- **FFmpeg** and **ffprobe** must be in your `$PATH`
- A terminal with Unicode support (most modern terminals)
- Optional: a terminal with image protocol support (Kitty, iTerm2, WezTerm) for inline previews

## Features

### Unified Workspace

Four panels in one screen — file browser, metadata inspector, operation configurator, and command preview. Navigate between panels with `Tab`.

```
+-- Files --------+-- Metadata ------+-- Operation ---------+
| > photo.jpg     | Kind: Image      | > Convert            |
|   video.mp4     | Resolution: ...  |   Resize             |
|   clip.mov      | Codec: ...       |   Crop               |
|                 |                  |                       |
|  / filter...    |                  | Target ext: < webp >  |
+-----------------+-----------------+-----------------------+
| Preview         |                  | Command               |
| [image]         |                  | ffmpeg -i photo.jpg   |
|                 |                  | [r] run [c] copy      |
+-----------------+------------------+-----------------------+
```

### 12 FFmpeg Operations

| Operation | Input | What it does |
|-----------|-------|-------------|
| **Convert** | Any file | Change container, codec, or image format |
| **Remux** | Video | Copy streams to a new container (no re-encode) |
| **Resize** | Video/Image | Scale with optional aspect ratio preservation |
| **Crop** | Video/Image | Define a crop rectangle |
| **Trim** | Video/Audio | Extract a time range |
| **Extract Frames** | Video | Export frames at interval or fixed FPS |
| **Thumbnail** | Video | Grab a single poster frame |
| **Image Sequence** | Directory | Import numbered frames as video |
| **Slideshow** | Directory | Stitch images into a video |
| **Audio Extract** | Video | Pull audio track to separate file |
| **Remove Audio** | Video | Strip audio, keep video |
| **GIF/WebP** | Video | Export animated GIF or WebP clip |

### Structured Field Editing

Choice fields cycle with `Left`/`Right` — no typing needed for formats, codecs, or toggles:

```
> Target extension: < webp >     (Left/Right to cycle)
  Video codec: libx264
  Keep aspect ratio: [x]          (Space to toggle)
```

### Smart File Browser

- Only shows media files by default (video, image, audio)
- Hides dotfiles (`.git`, `.DS_Store`)
- Press `.` to toggle showing all files
- Press `/` for fuzzy search
- Scrolls with cursor

### AI Image Generation

Generate images with Google Gemini directly from the TUI. Results load into the workspace for further processing with FFmpeg.

Requires `GEMINI_API_KEY` environment variable.

### AI Image Upscaling

Upscale any image to 4x resolution using [fal.ai](https://fal.ai)'s AuraSR v2 model. Select an image, focus the Inspector panel, and press `u`.

- **AuraSR v2** — GAN-based super-resolution with overlapping tiles for seamless results
- 64x64 → 256x256, 512x512 → 2048x2048, 1024x1024 → 4096x4096
- Upscaled file saved as `{name}_upscaled.{ext}` next to the original
- Result auto-loads in the workspace for further processing

Requires `FAL_KEY` environment variable. Get a key at [fal.ai/dashboard/keys](https://fal.ai/dashboard/keys).

### Jobs & Queue

Run jobs, queue multiple operations, and browse history — all on one screen. Cancel in-flight jobs with `c`.

### Command Transparency

Every operation shows the exact FFmpeg command before execution. Copy it to clipboard with `c` for use outside kino.

## Usage

```sh
# Launch in current directory
kino

# Open a specific file
kino ~/Videos/clip.mp4

# Open a directory
kino ~/Pictures/
```

## Keybindings

### Global

| Key | Action |
|-----|--------|
| `F1`-`F4` | Switch screen (Workspace, Jobs, Generate, Settings) |
| `Ctrl+C` | Quit |
| `q` | Quit |
| `?` | Show help overlay |

### Workspace — Files Panel

| Key | Action |
|-----|--------|
| `j`/`k` | Navigate up/down |
| `Enter` | Open file or directory |
| `Backspace` | Go to parent directory |
| `/` | Fuzzy filter |
| `.` | Toggle hidden/non-media files |
| `r` | Refresh directory |
| `Tab` | Next panel |

### Workspace — Inspector Panel

| Key | Action |
|-----|--------|
| `r` | Re-probe file metadata |
| `u` | AI upscale image (fal.ai) |
| `Enter` | Move to Operation panel |
| `Tab` | Next panel |

### Workspace — Operation Panel

| Key | Action |
|-----|--------|
| `h`/`l` | Switch operation |
| `j`/`k` | Navigate fields |
| `Left`/`Right` | Cycle choice values |
| `Space` | Toggle boolean / cycle choice |
| `e` | Edit text field |
| `p` | Load preset |
| `Enter` | Build command |

### Workspace — Command Panel

| Key | Action |
|-----|--------|
| `r` | Run job |
| `a` | Add to queue |
| `c` | Copy command to clipboard |
| `e` | Edit expert FFmpeg flags |

## AI Features

### Image Generation (Gemini)

1. Set your API key: `export GEMINI_API_KEY='your-key'`
2. Go to the Generate screen (`F3`)
3. Fill in your prompt and parameters
4. Press `r` to generate
5. Press `u` to load the result into the Workspace

### Image Upscaling (fal.ai)

1. Set your API key: `export FAL_KEY='your-key'`
2. Select an image in the Workspace
3. `Tab` to the Inspector panel
4. Press `u` to upscale (4x via AuraSR v2)
5. Upscaled image auto-loads in the workspace

## Configuration

Config is stored in your OS standard directories:
- **Linux**: `~/.config/kino/config.json`
- **macOS**: `~/Library/Application Support/dev.thalys.kino/config.json`

## License

MIT
