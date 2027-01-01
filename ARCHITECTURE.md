# ARCHITECTURE: MEDIAFORGE

## 1. Module Layout
```
src/
├── main.rs        # eframe::run_native + optional initial file arg
├── ui.rs          # Drag-and-drop zone, ffprobe banner, 4 tabs, background job progress
└── core/
    ├── probe.rs   # ffprobe wrapper (duration, audio codec, resolution)
    ├── parse.rs   # Timestamp & target-size parsers
    ├── runner.rs  # PATH check, non-blocking Command runner, passlog Drop guard
    └── ops.rs     # audio, trim, gif, crush command builders & bitrate math
```
