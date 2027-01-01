# ROADMAP: MEDIAFORGE

## Phase 1: Core Parsers & FFmpeg Engine
- Implement `core/probe.rs`, `core/parse.rs`, `core/runner.rs`, and `core/ops.rs`.

## Phase 2: Native Media Studio GUI
- Implement `ui.rs` (`eframe` + `rfd`) with drag-and-drop, 4 tabs, and async progress bar.

## Phase 3: Verification & Release
- Unit test parsers and bitrate math; build `--release` (`< 5 MB`).
