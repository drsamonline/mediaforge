use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, PartialEq)]
pub struct MediaProbe {
    pub duration_secs: f64,
    pub width: u32,
    pub height: u32,
    pub audio_codec: String,
    pub file_size_bytes: u64,
}

pub fn probe_file(path: &Path) -> Result<MediaProbe, String> {
    let mut cmd = Command::new("ffprobe");
    cmd.args([
        "-v",
        "error",
        "-show_entries",
        "format=duration,size:stream=codec_type,codec_name,width,height",
        "-of",
        "default=noprint_wrappers=1",
    ])
    .arg(path);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to run ffprobe (is FFmpeg on PATH?): {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("ffprobe failed: {}", err.trim()));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(parse_ffprobe_output(&text))
}

pub fn parse_ffprobe_output(text: &str) -> MediaProbe {
    let mut duration_secs = 0.0;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut audio_codec = String::from("none");
    let mut file_size_bytes = 0u64;

    let mut cur_codec_type = String::new();
    let mut cur_codec_name = String::new();

    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            let v = v.trim();
            match k.trim() {
                "duration" => {
                    if let Ok(d) = v.parse::<f64>() {
                        duration_secs = d;
                    }
                }
                "size" => {
                    if let Ok(s) = v.parse::<u64>() {
                        file_size_bytes = s;
                    }
                }
                "width" => {
                    if let Ok(w) = v.parse::<u32>() {
                        if w > 0 {
                            width = w;
                        }
                    }
                }
                "height" => {
                    if let Ok(h) = v.parse::<u32>() {
                        if h > 0 {
                            height = h;
                        }
                    }
                }
                "codec_type" => {
                    cur_codec_type = v.to_string();
                    if cur_codec_type == "audio" && !cur_codec_name.is_empty() {
                        audio_codec = cur_codec_name.clone();
                    }
                }
                "codec_name" => {
                    cur_codec_name = v.to_string();
                    if cur_codec_type == "audio" {
                        audio_codec = cur_codec_name.clone();
                    }
                }
                _ => {}
            }
        }
    }

    MediaProbe {
        duration_secs,
        width,
        height,
        audio_codec,
        file_size_bytes,
    }
}
