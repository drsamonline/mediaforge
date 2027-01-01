# TASKS: MEDIAFORGE

- [x] Initialize `Cargo.toml` (`eframe`, `rfd`, `opt-level = "z"`, `lto = true`, `strip = true`).
- [x] Implement `core/` (ffprobe, timestamp/size parsers, codec map, 2-pass bitrate math, `Drop` cleanup).
- [x] Implement `ui.rs` (`eframe` drag-and-drop, 4 operation tabs, background worker + progress).
- [x] Write unit tests for parsers, codec mapping, and bitrate calculation.
- [x] Run `cargo test` and `cargo build --release`.
