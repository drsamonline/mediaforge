use std::path::Path;

pub fn audio_ext_for_codec(codec: &str) -> &'static str {
    match codec.trim().to_ascii_lowercase().as_str() {
        "aac" => "m4a",
        "opus" => "opus",
        "mp3" => "mp3",
        "flac" => "flac",
        "vorbis" => "ogg",
        "pcm_s16le" | "pcm_s24le" => "wav",
        _ => "mka",
    }
}

/// Computes `(video_kbps, audio_kbps)` for 2-pass target-MB encoding with 0.95 safety margin.
pub fn calc_crush_bitrates(
    duration_secs: f64,
    target_mb: f64,
    audio_kbps: f64,
) -> Result<(u32, u32), String> {
    if !duration_secs.is_finite() || duration_secs <= 0.0 {
        return Err("Duration must be > 0 seconds.".to_string());
    }
    if !target_mb.is_finite() || target_mb <= 0.0 {
        return Err("Target MB must be > 0.".to_string());
    }
    // target_mb * 8192 kilobits * 0.95 container/mux overhead safety margin
    let total_kbps = (target_mb * 8192.0 * 0.95) / duration_secs;
    let a_kbps = audio_kbps.max(32.0);
    let v_kbps = (total_kbps - a_kbps).max(50.0);
    Ok((v_kbps.round() as u32, a_kbps.round() as u32))
}

pub fn build_audio_demux_args(input: &Path, output: &Path, transcode_mp3: bool) -> Vec<String> {
    let mut args = vec![
        "-y".to_string(),
        "-i".to_string(),
        input.display().to_string(),
        "-vn".to_string(),
    ];
    if transcode_mp3 {
        args.extend([
            "-c:a".to_string(),
            "libmp3lame".to_string(),
            "-b:a".to_string(),
            "192k".to_string(),
        ]);
    } else {
        args.extend(["-c:a".to_string(), "copy".to_string()]);
    }
    args.push(output.display().to_string());
    args
}

pub fn build_trim_args(input: &Path, output: &Path, start_secs: f64, end_secs: f64) -> Vec<String> {
    vec![
        "-y".to_string(),
        "-ss".to_string(),
        format!("{start_secs:.3}"),
        "-to".to_string(),
        format!("{end_secs:.3}"),
        "-i".to_string(),
        input.display().to_string(),
        "-c".to_string(),
        "copy".to_string(),
        output.display().to_string(),
    ]
}

pub fn build_gif_args(input: &Path, output: &Path, fps: u32, width: u32) -> Vec<String> {
    let filter = format!(
        "fps={fps},scale={width}:-1:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse"
    );
    vec![
        "-y".to_string(),
        "-i".to_string(),
        input.display().to_string(),
        "-vf".to_string(),
        filter,
        output.display().to_string(),
    ]
}

pub fn build_crush_pass1_args(input: &Path, passlog: &Path, v_kbps: u32) -> Vec<String> {
    let null_sink = if cfg!(windows) { "NUL" } else { "/dev/null" };
    vec![
        "-y".to_string(),
        "-i".to_string(),
        input.display().to_string(),
        "-c:v".to_string(),
        "libx264".to_string(),
        "-b:v".to_string(),
        format!("{v_kbps}k"),
        "-pass".to_string(),
        "1".to_string(),
        "-passlogfile".to_string(),
        passlog.display().to_string(),
        "-an".to_string(),
        "-f".to_string(),
        "mp4".to_string(),
        null_sink.to_string(),
    ]
}

pub fn build_crush_pass2_args(
    input: &Path,
    output: &Path,
    passlog: &Path,
    v_kbps: u32,
    a_kbps: u32,
) -> Vec<String> {
    vec![
        "-y".to_string(),
        "-i".to_string(),
        input.display().to_string(),
        "-c:v".to_string(),
        "libx264".to_string(),
        "-b:v".to_string(),
        format!("{v_kbps}k"),
        "-pass".to_string(),
        "2".to_string(),
        "-passlogfile".to_string(),
        passlog.display().to_string(),
        "-c:a".to_string(),
        "aac".to_string(),
        "-b:a".to_string(),
        format!("{a_kbps}k"),
        "-movflags".to_string(),
        "+faststart".to_string(),
        output.display().to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_audio_codecs_correctly() {
        assert_eq!(audio_ext_for_codec("aac"), "m4a");
        assert_eq!(audio_ext_for_codec("opus"), "opus");
        assert_eq!(audio_ext_for_codec("mp3"), "mp3");
        assert_eq!(audio_ext_for_codec("flac"), "flac");
    }

    #[test]
    fn calculates_2pass_bitrate_with_safety_margin() {
        // 60s, 10MB -> 10 * 8192 * 0.95 / 60 = 1297.06 kbps total; minus 128k audio = 1169k video
        let (v, a) = calc_crush_bitrates(60.0, 10.0, 128.0).expect("valid");
        assert_eq!(a, 128);
        assert_eq!(v, 1169);
    }
}
