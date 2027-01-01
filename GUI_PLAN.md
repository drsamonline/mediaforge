# GUI_PLAN: MEDIAFORGE (`eframe` / `egui` FFmpeg Media Studio)

**Skill Applied:** `rust-gui-architect` (`egui` / `eframe`)

## 1. Threading & Zero-Clone Architecture
- **Worker Thread (`std::thread` + `std::sync::mpsc`):** `ffprobe` inspection and `ffmpeg` 1-pass/2-pass jobs run on a background thread, streaming progress lines and completion status via `mpsc` + `ctx.request_repaint()`.
- **Zero Per-Frame Clones:** Holds `Arc<MediaProbe>` metadata; log output uses bounded `VecDeque<Arc<str>>`.
- **Error Surfacing:** Missing `ffmpeg`/`ffprobe` on PATH or overwrite conflicts display in a clear inline banner; zero `.unwrap()`.

## 2. Layout & Visual Polish
- **Top Menu Bar:** `File` (Open Media, Choose Output, Quit), `Mode` (`Audio`, `Trim`, `GIF`, `Crush`), `Theme Toggle`.
- **Left `SidePanel` (`220px`):** Drag-and-drop file card + `ffprobe` metadata summary (`Duration`, `Resolution`, `Audio Codec`, `Size`).
- **Central `CentralPanel`:** Mode-specific aligned parameter form + **Run** / **Cancel** buttons + collapsible `ffmpeg` output log.
- **Bottom Status Bar:** Indeterminate/percentage progress bar, elapsed time, worker state.
- **Visuals & Tokens:** `rounding = 4.0`, padding `vec2(10.0, 6.0)`, spacing `4/8/16/24px`.
