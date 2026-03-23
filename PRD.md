# PRD — Rust + Ratatui + ratatui-image FFmpeg TUI with Nano Banana Pro

## 1) Document summary

**Working title:** FFmpeg TUI Studio  
**Type:** Local-first desktop terminal application  
**Primary stack:** Rust, Ratatui, ratatui-image, FFmpeg/FFprobe  
**Optional cloud feature:** Nano Banana Pro image generation/editing via user API key

### Product thesis

Build the terminal media workstation that FFmpeg power users actually want: fast, transparent, keyboard-first, image-aware, and trustworthy.

The product should make the most common FFmpeg operations easy without hiding the underlying command. Users should be able to inspect media, preview assets in-terminal, queue jobs, copy the generated FFmpeg command, and optionally create or edit images with Nano Banana Pro and immediately send those outputs into FFmpeg workflows.

---

## 2) Problem statement

FFmpeg is powerful, but the day-to-day experience is still rough for a large class of users:

- Common actions like convert, resize, crop, trim, remux, extract frames, and build image sequences still require memorizing commands and quoting rules.
- Most wrappers either cover only a narrow subset of use cases, hide the final command, or do not feel production-ready.
- Terminal apps that work well for image-heavy workflows are still uncommon because image rendering support varies by terminal.
- AI image generation/editing and FFmpeg post-processing are usually split across different tools and contexts.

### User pain points

1. “I know FFmpeg can do this, but I don’t remember the exact flags.”
2. “I want to see what command will run before I trust the tool.”
3. “I want to process videos and images in batches without writing shell scripts.”
4. “I want inline previews so I can confirm I’m not resizing/cropping/exporting the wrong thing.”
5. “I want to generate a visual asset and immediately convert, resize, sequence, or package it.”

---

## 3) Vision

Create the best terminal-native FFmpeg workstation for common media operations, with first-class image preview and first-class command transparency.

The product should feel like:

- **local-first** for media processing
- **keyboard-first** for speed
- **transparent** because every job can be reviewed as a concrete FFmpeg command
- **image-aware** because previews matter
- **composable** because generated or processed outputs should chain into new jobs
- **safe by default** because destructive operations and cost-bearing AI actions require clear confirmation

---

## 4) Target users

### Primary persona: technical creator

A developer, designer, or content operator who already uses terminal tools and wants a faster interface for repetitive media tasks.

### Secondary persona: media engineer

A user who needs repeatable, queueable, inspectable workflows and values exact command output, logs, and metadata.

### Tertiary persona: AI-assisted creator

A user who wants to generate or edit images from prompts/reference images, then immediately run FFmpeg transforms such as resize, format conversion, sequence packaging, or slideshow generation.

---

## 5) Product goals

### Core goals

1. Make the top FFmpeg workflows usable without memorizing flags.
2. Preserve user trust by always showing the final FFmpeg command before execution.
3. Provide inline media preview in supported terminals, with graceful fallback elsewhere.
4. Support local batch jobs and reusable presets.
5. Add Nano Banana Pro generation/editing as a native workflow, not a bolted-on popup.
6. Keep the architecture extensible so new FFmpeg operations are easy to add.

### Non-goals

- Full parity with raw FFmpeg.
- Full NLE/timeline editing.
- Full video playback in-terminal.
- Browser/mobile deployment.
- Multi-user cloud service.
- Generative video in v1.
- Arbitrary natural-language-to-FFmpeg command generation in MVP.

---

## 6) Product principles

1. **Show the command.** Never hide the actual FFmpeg invocation.
2. **Preview before export.** If the terminal can show an image, use it.
3. **Prefer sane presets over infinite knobs.** Expose advanced flags, but default to opinionated flows.
4. **Make failure legible.** FFmpeg errors should be summarized and linked to raw logs.
5. **Keep the user in control of cost and privacy.** AI features are opt-in, visibly networked, and clearly billed by the user’s own key.
6. **Design around degraded terminals.** The app must remain useful even when inline graphics are unavailable.

---

## 7) Scope

## 7.1 MVP scope

### Media inspection

- Open local files or folders.
- Probe media with FFprobe.
- Display metadata summary:
  - container
  - codec(s)
  - resolution
  - duration
  - frame rate
  - audio streams
  - bitrate
  - pixel format
  - color info when available
- Save raw probe JSON for debugging.

### Core FFmpeg operations

- Convert media format.
- Remux without re-encoding when valid.
- Resize video or still image.
- Crop video or still image.
- Rotate/flip.
- Change frame rate.
- Trim by time range.
- Extract audio from video.
- Remove audio from video.
- Extract frames:
  - every N seconds
  - every N frames
  - fixed FPS
- Create thumbnail / poster frame.
- Build video from image sequence.
- Build slideshow video from images.
- Export GIF/WebP from video segment.
- Batch queue with sequential execution.

### Preview

- Inline image preview for:
  - still images
  - generated thumbnails
  - extracted sample frames
  - Nano Banana outputs
- Before/after metadata comparison.
- Planned output dimension preview without running the full job.
- Optional “sample render” mode for expensive transforms.

### Command transparency

- Review screen before run.
- Copy command to clipboard.
- Edit advanced flags in an “expert overrides” field.
- Save preset from current form state.

### Job execution

- Real-time progress view.
- Cancel running job.
- Keep stdout/stderr logs.
- Retry failed job.
- Re-open prior jobs from history.

### Nano Banana Pro

- Configure API key from environment variable or secure local storage.
- Generate image from text prompt.
- Edit image from prompt + reference image(s).
- Choose aspect ratio and output size.
- Preview returned image inline.
- Save generated image to chosen output path.
- Chain generated output directly into an FFmpeg workflow.

## 7.2 Post-MVP scope

- Multi-step conversational image editing session.
- Search-grounded image generation toggle.
- Contact sheet builder.
- Audio normalization presets.
- Stabilization workflow.
- Side-by-side before/after preview.
- Job templates bound to hotkeys.
- Watch-folder automation.
- Plugin/provider abstraction for additional image models.
- JSON/YAML import/export for workflows.
- CLI mode that mirrors the TUI operation registry.

---

## 8) User stories

### Inspection

- As a user, I can inspect a file and immediately understand what it is before I process it.
- As a user, I can see whether an operation will re-encode or remux.

### Conversion

- As a user, I can convert a file to a target format with sane defaults.
- As a user, I can resize/crop media without remembering filter syntax.

### Extraction

- As a user, I can break a video into frames on a time or FPS basis.
- As a user, I can generate a thumbnail/poster frame to validate content quickly.

### Trust

- As a user, I can review and copy the exact command before it runs.
- As a user, I can read a clean summary when something fails.

### Batch

- As a user, I can queue several jobs and let them run in order.
- As a user, I can reuse presets for repeated tasks.

### AI

- As a user, I can generate an image inside the TUI with my own API key.
- As a user, I can edit an existing image with a prompt and save the result locally.
- As a user, I can immediately resize, convert, or package that generated image with FFmpeg.

---

## 9) Success metrics

### Product metrics

- 80%+ of launched jobs come from preset/wizard flows rather than expert override mode.
- 90%+ of successful jobs complete without the user needing to leave the app.
- 70%+ of returning users reuse a saved preset or job history item.

### UX metrics

- Median time from file selection to runnable command under 45 seconds for common tasks.
- Median time from prompt entry to saved AI image under 90 seconds, excluding provider latency variance.
- Fewer than 5% of sessions hit a “dead end” state where the user must restart the app.

### Reliability metrics

- <1% app crash rate per 100 job launches.
- 95%+ correct progress rendering for supported FFmpeg operations.
- 100% graceful fallback on unsupported image-capable terminals.

---

## 10) Functional requirements

## 10.1 App shell and navigation

The app must provide the following top-level screens:

1. **Home**
   - recent files
   - recent jobs
   - saved presets
   - system status
2. **Browse**
   - file/folder navigation
   - multi-select
3. **Inspect**
   - metadata
   - streams
   - preview
4. **Operate**
   - task forms and presets
5. **Review**
   - final command, output path, overwrite policy
6. **Run**
   - progress, logs, cancel, ETA
7. **Results**
   - outputs, metadata diff, next actions
8. **Generate**
   - Nano Banana Pro prompt workflow
9. **History**
   - completed/failed jobs
10. **Settings**
   - binaries, terminal graphics, output defaults, API key, logging

The app must be fully keyboard accessible.

## 10.2 File handling

- Accept file paths from:
  - internal browser
  - pasted path
  - CLI argument on startup
- Support single-file and multi-file workflows.
- Validate readable input and writable output before run.
- Show overwrite policy clearly:
  - ask
  - auto-rename
  - overwrite
  - fail

## 10.3 Probe and metadata

- Use FFprobe JSON as the source of truth.
- Store parsed metadata in domain structs.
- Expose raw JSON in an expandable panel.
- Surface warnings such as:
  - unknown duration
  - variable frame rate
  - missing audio
  - unusual pixel format
  - likely re-encode required

## 10.4 Operation catalog

Each operation must be registered through a common operation interface with:

- id
- label
- category
- supported input types
- parameter schema
- default values
- validator
- command builder
- sample preview strategy
- result parser

### Initial categories

#### Inspect
- Probe metadata
- Preview frame
- Stream map view

#### Video
- Convert
- Remux
- Resize
- Crop
- Rotate/flip
- Trim
- Change FPS
- Extract audio
- Remove audio
- GIF/WebP export

#### Image
- Convert
- Resize
- Crop
- Rotate/flip
- Sequence import/export
- Slideshow packaging

#### Extract
- Frame extraction by interval
- Frame extraction by FPS
- Poster frame
- Thumbnail

#### Audio
- Extract audio
- Basic audio transcode
- Volume normalize preset (post-MVP if needed for MVP reduction)

#### Generate
- Nano Banana Pro text-to-image
- Nano Banana Pro image edit

## 10.5 Presets

The app must ship with presets for common tasks such as:

- MP4 H.264 web export
- HEVC smaller-size export
- social vertical 9:16 resize
- GIF preview export
- thumbnail extraction
- PNG/JPEG/WebP conversion
- slideshow from images
- silent video export

Users must be able to save custom presets locally.

## 10.6 Review screen

Before execution, every job must display:

- final command
- input(s)
- output(s)
- whether re-encode occurs
- overwrite behavior
- destination folder
- estimated output dimensions
- warnings

The user must be able to:
- confirm run
- go back
- copy command
- append expert flags

## 10.7 Execution and progress

- Run jobs as child processes.
- Capture structured progress.
- Show:
  - percent
  - elapsed time
  - ETA when calculable
  - current frame
  - fps
  - bitrate
  - output size
  - current file in batch
- Allow cancel/terminate.
- Preserve logs after completion.
- Surface a concise failure explanation plus raw stderr.

## 10.8 Inline preview

### Requirements
- Detect terminal graphics capability at startup and on demand.
- Support best available rendering mode:
  1. native terminal graphics protocol
  2. half-block fallback
  3. metadata-only fallback
- Preview assets must never corrupt the rest of the TUI layout.
- Resizing the terminal must not leave stale artifacts in the preview region.

### Preview rules
- Still image: display source image.
- Video input: generate and display representative frame.
- Transform preview: show source + planned output metadata, and sample render on demand.
- AI output: display most recent returned image and save path.

## 10.9 Nano Banana Pro requirements

### Basic generation
- User can enter prompt text.
- User can optionally attach one or more reference images.
- User can set:
  - aspect ratio
  - output size
  - destination path
  - filename policy
- User can submit generation request.
- App saves generated image locally and renders preview.

### Editing
- User can select an input image and provide an edit instruction.
- App sends image + prompt to model.
- App saves returned image locally and offers:
  - open in preview
  - replace current working asset
  - start FFmpeg workflow from result

### Session handling
- The app must preserve enough raw model response context to support follow-up edits in the same session.
- If follow-up editing is not supported in MVP, the UX must clearly state “single-shot edit only.”
- If follow-up editing is supported, signatures and returned parts must be persisted exactly.

### Cost visibility
- The app must display that AI actions use the user’s own API key and may incur charges.
- The app must show selected model and requested resolution before run.

## 10.10 Settings and secrets

- Detect FFmpeg and FFprobe in PATH.
- Allow manual binary path override.
- Read API key from:
  - `GEMINI_API_KEY`
  - secure local storage/keyring
- Never write plaintext API keys to project config files.
- Provide “test connection” for image provider.
- Allow model override in advanced settings.

---

## 11) UX design

## 11.1 UX goals

- Feel fast for repeat users.
- Minimize context switching.
- Keep preview, metadata, and command visible near the same workflow.
- Make destructive or cost-bearing actions explicit.

## 11.2 Core interaction model

### Home
- recent items on left
- status and quick actions on right
- footer with shortcuts

### Inspect workspace
Three-pane layout:
- file list
- metadata/streams
- preview

### Operation workspace
Two-column layout:
- left: operation form
- right: preview + command summary

### Run workspace
- task header
- progress bar
- metrics panel
- live log tail
- cancel button / keybinding

### Generate workspace
- prompt editor
- reference image list
- model/output controls
- preview and response text
- actions: save / edit again / send to FFmpeg

## 11.3 Keyboard shortcuts

MVP should include:
- global search / command palette
- switch tabs
- run current job
- copy command
- save preset
- cancel current job
- toggle raw logs
- refresh preview
- open settings

## 11.4 Empty and failure states

- No FFmpeg found → guided setup panel.
- No image protocol available → fallback explanation, continue without inline preview.
- No API key → AI panel disabled with setup instructions.
- Provider error → clear action-specific message with retry.
- Unsupported operation for selected input → explain why and suggest alternatives.

---

## 12) Technical design

## 12.1 Recommended stack

- Rust stable
- Ratatui for UI
- Crossterm backend by default
- ratatui-image for image rendering and terminal graphics fallback
- tokio for async orchestration
- tokio::process for FFmpeg/FFprobe subprocesses
- serde / serde_json for probe and config parsing
- clap for startup args
- tracing + tracing-subscriber for logs
- anyhow + thiserror for error handling
- keyring crate (or equivalent) for secure API key storage
- reqwest for Gemini REST integration
- image crate for local image loading/resizing helpers
- directories crate for config/history paths
- arboard or equivalent for clipboard copy

## 12.2 High-level architecture

### Layers

#### UI layer
- Ratatui views
- keyboard events
- focus and routing
- preview widgets

#### Application layer
- app state
- screen navigation
- action dispatch
- background task coordination

#### Domain layer
- media asset model
- operation registry
- preset model
- job model
- AI request/session model

#### Infrastructure layer
- FFprobe adapter
- FFmpeg adapter
- terminal graphics adapter
- filesystem adapter
- Gemini adapter
- secure storage adapter

## 12.3 Suggested Rust module layout

```text
src/
  main.rs
  app/
    mod.rs
    state.rs
    actions.rs
    router.rs
  ui/
    mod.rs
    home.rs
    browse.rs
    inspect.rs
    operate.rs
    review.rs
    run.rs
    results.rs
    generate.rs
    history.rs
    settings.rs
    widgets/
  domain/
    asset.rs
    probe.rs
    job.rs
    preset.rs
    operation.rs
    ai.rs
  operations/
    mod.rs
    convert.rs
    remux.rs
    resize.rs
    crop.rs
    trim.rs
    extract_frames.rs
    thumbnail.rs
    image_sequence.rs
    slideshow.rs
    audio_extract.rs
    gif.rs
  infra/
    ffprobe.rs
    ffmpeg.rs
    preview.rs
    gemini.rs
    secrets.rs
    config.rs
    history.rs
```

## 12.4 FFprobe integration

- Run FFprobe with JSON output.
- Parse streams and format into typed structs.
- Cache probe results by path + mtime to reduce repeat calls.

## 12.5 FFmpeg integration

### Execution rules
- Use explicit argument arrays, not shell strings, for process spawning.
- Generate human-readable command string separately for display/copy.
- Use temp directories for preview/sample outputs.
- Track cancellation tokens per job.

### Progress handling
- Prefer structured progress output.
- Avoid depending on ad hoc stderr parsing where possible.
- Keep raw stderr for diagnostics.

## 12.6 Preview subsystem

### Strategy
1. Detect terminal image capability.
2. Render local images through ratatui-image.
3. For video preview, generate sample still via FFmpeg into temp cache.
4. Fall back to half-block or metadata-only mode if necessary.

### Cache policy
- Temp preview files keyed by:
  - source path hash
  - operation hash
  - representative frame strategy
- Auto-clean on exit; retain last session optionally.

## 12.7 Gemini/Nano Banana integration

### Transport
Use the Gemini REST API directly from Rust.

### Provider abstraction
Design for:
- `GoogleGeminiProvider`
- future `Provider` trait for alternate image services

### Request model
For each request store:
- model id
- prompt text
- reference image parts
- generation config
- raw response
- saved output path
- returned text
- signatures/parts needed for conversational edits

### Response handling
- Parse text parts separately from image parts.
- Save returned image bytes to disk immediately.
- Render saved image via preview subsystem.
- Persist raw response envelope in session history for re-edit support.

### Recommended MVP model behavior
- Default model: `gemini-3-pro-image-preview`
- Advanced setting: allow alternate supported model ids
- Search grounding: off by default, explicit opt-in if added after MVP

## 12.8 Config and persistence

Store local app data in standard OS directories:

- settings
- recent files
- recent jobs
- saved presets
- probe cache
- preview cache
- AI session metadata

Never store:
- plaintext API keys
- full raw media file contents beyond temp preview artifacts
- remote tokens outside secure storage

---

## 13) Security, privacy, and cost

### Local processing
All FFmpeg/FFprobe operations should run locally on the user’s machine.

### Network boundary
The only networked feature in MVP is Nano Banana Pro generation/editing.

### Security requirements
- API key must be user-owned.
- API key must never be committed, logged, or stored in plaintext config.
- AI requests should clearly indicate outbound network usage.
- Any search-grounded mode must be explicit, not hidden.

### Privacy UX
- “This action sends your prompt and selected reference images to Google Gemini using your API key.”
- “No other FFmpeg workflows leave your machine.”

### Cost UX
Before each AI run show:
- model name
- requested resolution
- note that cost is billed to the user’s project/quota

---

## 14) Platform and compatibility

## 14.1 Target platforms

### MVP
- Linux
- macOS

### Beta support
- Windows, with a conservative fallback strategy for preview if terminal image rendering is inconsistent

## 14.2 Terminal support strategy

### First-class preview support
Any terminal confirmed to work through:
- Kitty graphics protocol
- Sixel
- iTerm2 protocol

### Fallback support
- Unicode half-block rendering
- metadata-only mode

## 14.3 FFmpeg compatibility target

Target the current mainstream stable FFmpeg lines used by active users, and validate against at least:
- 6.1.x
- 7.1.x
- 8.1.x

Use feature guards or graceful warnings if a selected operation depends on options not present in the installed FFmpeg version.

---

## 15) Reliability and performance requirements

- App startup under 1 second on a typical developer machine without probing a huge directory.
- Probe result visible under 500 ms for common local files, excluding very large remote/network mounts.
- UI must remain responsive while jobs run.
- Background preview generation must not block key input.
- Large logs must be streamed and truncated in-memory to avoid UI stalls.
- Failed child processes must always resolve to a terminal job state.

---

## 16) Acceptance criteria

## 16.1 FFmpeg workflows

1. User can open a video, inspect metadata, choose “Extract frames every 10 seconds,” review the FFmpeg command, run it, and see progress.
2. User can open an image, resize it, preview the result dimensions, review the command, run it, and save output.
3. User can open a folder of images and create a slideshow video with a saved preset.
4. User can trim a video clip and export GIF/WebP.
5. User can cancel a long-running job and return to a stable UI state.
6. User can copy the exact FFmpeg command used by any completed job.

## 16.2 Preview behavior

1. On a capable terminal, inline image preview renders source and output artifacts.
2. On a non-capable terminal, the app degrades to fallback mode without crashing.
3. Terminal resize does not corrupt surrounding widgets.

## 16.3 Nano Banana behavior

1. User can configure a valid API key and test connectivity.
2. User can submit a text-to-image request and receive a saved image.
3. User can submit an edit request with a reference image and receive a saved image.
4. Generated images can be sent directly into a follow-on FFmpeg operation.
5. If conversational editing is supported, follow-up edits succeed using preserved response context; otherwise the app explicitly labels the workflow as single-turn.

---

## 17) Release plan

## Phase 1 — Foundation
- app shell
- browse/inspect
- FFprobe integration
- operation registry
- command review screen

## Phase 2 — Core FFmpeg workflows
- convert/remux/resize/crop/trim
- extraction and thumbnail workflows
- progress/logging/history
- preset system

## Phase 3 — Preview quality
- ratatui-image integration
- temp preview pipeline
- fallback modes
- before/after panels

## Phase 4 — Nano Banana Pro
- API key configuration
- REST integration
- generation/editing panel
- save + chain into FFmpeg

## Phase 5 — Polish
- tests
- recovery states
- better error summaries
- docs
- packaging/distribution

---

## 18) Risks and mitigations

### Risk: terminal graphics support is inconsistent
**Mitigation:** capability detection, half-block fallback, metadata-only fallback, preview feature flag.

### Risk: FFmpeg options differ by installed version
**Mitigation:** detect version at startup, gate operations, show version-specific warnings.

### Risk: parsing progress is brittle
**Mitigation:** use structured progress output and keep stderr separate for diagnostics.

### Risk: AI preview model changes or deprecates
**Mitigation:** provider abstraction, configurable model id, graceful disable path, clear preview-model labeling.

### Risk: follow-up image editing fails due to missing response context
**Mitigation:** persist raw response parts and required signatures exactly; if not implemented fully, ship only single-turn editing in MVP.

### Risk: cost surprises from AI usage
**Mitigation:** explicit user-owned API key, pre-run cost notice, resolution visibility, opt-in network boundary.

### Risk: app becomes a shallow wrapper with too many forms
**Mitigation:** start from the highest-frequency workflows, use operation schemas, and keep expert override mode for edge cases.

---

## 19) Open questions

1. Should MVP support only single-turn image editing, or full conversational editing from day one?
2. Should Windows be beta at launch, or held for post-MVP validation?
3. Should “sample render preview” run automatically for small assets or only on demand?
4. Should advanced users be able to start from a raw FFmpeg template and backfill the form?
5. Should saved presets be portable (JSON/YAML export) in MVP or later?
6. Should search-grounded image generation be exposed in the first release, given privacy/cost implications?

---

## 20) Recommended product decisions

If you want the shortest path to a strong v1, make these calls now:

- **Linux + macOS first**
- **Preview-capable terminals first, graceful fallback everywhere else**
- **single operation registry pattern**
- **always show the exact command**
- **single-turn Nano Banana Pro generation/editing in MVP**
- **full conversational image edit only after raw response/signature handling is proven**
- **preset-led UX rather than trying to expose every FFmpeg flag**

That combination gives you a product that is genuinely useful fast, while leaving room for a cleaner v2 instead of a bloated v1.
