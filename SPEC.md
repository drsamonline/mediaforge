# SPEC: MEDIAFORGE (Native Desktop GUI FFmpeg Media Studio)

**Author:** Dr. Sohil Momin  
**Language:** Rust 2021  
**Mode:** **Native Desktop GUI** (`eframe`/`egui`)  
**Targets:** Windows 10/11 & Linux  
**Provenance:** Consolidates [`AUDIOSTRIP.md`](file:///G:/Users/Admin/Desktop/APPS/IDEAS/AUDIOSTRIP.md), [`VIDCLIP.md`](file:///G:/Users/Admin/Desktop/APPS/IDEAS/VIDCLIP.md), [`VID2GIF.md`](file:///G:/Users/Admin/Desktop/APPS/IDEAS/VID2GIF.md), and [`VIDCRUSH.md`](file:///G:/Users/Admin/Desktop/APPS/IDEAS/VIDCRUSH.md).  
**Budgets:** Binary `< 5 MB` | Peak RAM `< 25 MB` (excluding child `ffmpeg`)

---

## 1. GUI Design & Workflows
Drag-and-drop or `rfd` file-picker media workbench (also accepts `<file>` positional arg for OS "Open With") with live `ffprobe` metadata banner (Duration, Resolution, Audio Codec, Size) and 4 action tabs:
1. **Extract Audio (`AudioStrip`):** Lossless codec-matched demux (`.m4a`/`.opus`/`.mp3`/`.flac`) or optional 192k MP3 transcode checkbox.
2. **Lossless Trim (`VidClip`):** Start / End timestamp inputs (`HH:MM:SS` or seconds) -> instant `-c copy` cut.
3. **GIF Studio (`Vid2Gif`):** FPS & Width sliders -> Lanczos + `palettegen`/`paletteuse` GIF export.
4. **Target-Size Crush (`VidCrush`):** Target MB input -> calculates audio-aware 2-pass H.264 bitrate with `0.95` safety margin and runs non-blocking background encode with progress bar.

## 2. Cargo Configuration (`Cargo.toml`)
- **Dependencies:** `eframe = "0.29"`, `rfd = "0.15"`.
- **Release Profile:** `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.

## 3. Acceptance Criteria
- Background thread runs `ffmpeg`/`ffprobe` without freezing the GUI; cleans up 2-pass log files on completion or cancel.
- Unit tests verify timestamp parsing, size parsing, codec mapping, and bitrate math.
