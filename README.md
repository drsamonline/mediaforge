# mediaforge

<!-- visual:start -->
<p align="center">
  <img src="assets/readme/card.svg" alt="mediaforge: Native GUI FFmpeg Media Studio (Audio Demux, Lossless Trim, Palette GIF, 2-Pass Crush)" width="100%">
</p>
<!-- visual:end -->

Native GUI FFmpeg Media Studio (Audio Demux, Lossless Trim, Palette GIF, 2-Pass Crush).

[![licence](https://img.shields.io/badge/licence-MIT-blue)](LICENSE) [![rust](https://img.shields.io/badge/rust-2021-orange)](Cargo.toml) [![platform](https://img.shields.io/badge/platform-windows%2010%20%2F%2011%20%C2%B7%20linux-lightgrey)](#build) [![mode](https://img.shields.io/badge/mode-native%20GUI-informational)](#what-it-does)

**Page:** https://drsamonline.github.io/mediaforge/

## What it does

Drag-and-drop or `rfd` file-picker media workbench (also accepts `<file>` positional arg for OS "Open With") with live `ffprobe` metadata banner (Duration, Resolution, Audio Codec, Size) and 4 action tabs:
1. **Extract Audio (`AudioStrip`):** Lossless codec-matched demux (`.m4a`/`.opus`/`.mp3`/`.flac`) or optional 192k MP3 transcode checkbox.
2. **Lossless Trim (`VidClip`):** Start / End timestamp inputs (`HH:MM:SS` or seconds) -> instant `-c copy` cut.
3. **GIF Studio (`Vid2Gif`):** FPS & Width sliders -> Lanczos + `palettegen`/`paletteuse` GIF export.
4. **Target-Size Crush (`VidCrush`):** Target MB input -> calculates audio-aware 2-pass H.264 bitrate with `0.95` safety margin and runs non-blocking background encode with progress bar.

## Build

```
cargo build --release
cargo test
```

Release profile: `opt-level = "z"`, LTO, one codegen unit, `panic = "abort"`, stripped. Budgets: Binary `< 5 MB` | Peak RAM `< 25 MB` (excluding child `ffmpeg`).

**Linux:** the same source builds on Ubuntu — CI runs check, test and a release build on `ubuntu-latest`, and the release carries a `mediaforge-linux-x64.tar.gz`.

**Tests:** 3 passed — `cargo test`, run in CI on Windows and Linux.

## Docs

| File | Contents |
|---|---|
| [`SPEC.md`](SPEC.md) | Specification and acceptance criteria |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | Module layout |
| [`GUI_PLAN.md`](GUI_PLAN.md) | Window and screen plan |
| [`ROADMAP.md`](ROADMAP.md) | Phases |
| [`TASKS.md`](TASKS.md) | Task checklist |

## Licence

MIT. © 2026 Dr Sohil Momin.

---

## Support

**Sponsor:** [GitHub Sponsors](https://github.com/sponsors/drsamonline) · [Ko-fi](https://ko-fi.com/matneo) · [PayPal](https://paypal.me/drsohilmomin?locale.x=en_GB&country.x=IN) · [books](https://www.amazon.com/stores/author/B08ZT331LY/allbooks) · UPI `drsohilboi@ybl` — free, offline, no account

Nothing is gated behind it: no accounts, no tracking.
