use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct PassLogGuard {
    pub prefix: PathBuf,
}

impl Drop for PassLogGuard {
    fn drop(&mut self) {
        let base = self.prefix.display().to_string();
        let _ = fs::remove_file(format!("{base}-0.log"));
        let _ = fs::remove_file(format!("{base}-0.log.mbtree"));
    }
}

pub fn run_ffmpeg(args: &[String]) -> Result<(), String> {
    let mut cmd = Command::new("ffmpeg");
    cmd.args(args);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to launch ffmpeg: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tail: String = stderr.lines().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" | ");
        return Err(format!("ffmpeg failed: {tail}"));
    }
    Ok(())
}
