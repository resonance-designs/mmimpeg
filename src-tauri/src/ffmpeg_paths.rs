use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::AppHandle;

/// Paths to the ffmpeg/ffprobe binaries the app should use.
pub struct FfmpegPaths {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
}

/// Ensure ffmpeg/ffprobe are available and pick the best location for the current platform.
/// On Linux we prefer system binaries; on other platforms we fall back to bundled ones.
/// If nothing is available on Linux, the user is prompted to install ffmpeg via apt.
pub fn ensure_ffmpeg_paths(app: &AppHandle) -> Result<FfmpegPaths, String> {
    #[cfg(target_os = "linux")]
    {
        return resolve_linux_ffmpeg(app);
    }

    #[cfg(not(target_os = "linux"))]
    {
        packaged_paths()
    }
}

fn resolve_linux_ffmpeg(app: &AppHandle) -> Result<FfmpegPaths, String> {
    if let (Some(ffmpeg), Some(ffprobe)) = (find_in_path("ffmpeg"), find_in_path("ffprobe")) {
        return Ok(FfmpegPaths { ffmpeg, ffprobe });
    }

    // packaged binaries (if shipped) are the next fallback
    if let Ok(paths) = packaged_paths() {
        if paths.ffmpeg.exists() && paths.ffprobe.exists() {
            return Ok(paths);
        }
    }

    // nothing available, ask the user if we should install
    prompt_linux_install(app)?;

    // try again after installation
    if let (Some(ffmpeg), Some(ffprobe)) = (find_in_path("ffmpeg"), find_in_path("ffprobe")) {
        return Ok(FfmpegPaths { ffmpeg, ffprobe });
    }

    Err("FFmpeg is still unavailable after attempted installation.".into())
}

fn prompt_linux_install(_app: &AppHandle) -> Result<(), String> {
    println!(
        "FFmpeg was not detected on this system. Install it now using 'sudo apt update && sudo apt install -y ffmpeg'? [y/N]"
    );

    use std::io::{self, Write};
    print!("> ");
    io::stdout().flush().ok();

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|err| format!("Failed to read input: {err}"))?;
    let consent = matches!(input.trim().to_lowercase().as_str(), "y" | "yes");

    if !consent {
        return Err("User declined to install FFmpeg.".into());
    }

    let status = Command::new("sh")
        .arg("-c")
        .arg("sudo apt update && sudo apt install -y ffmpeg")
        .status()
        .map_err(|err| format!("Failed to start FFmpeg install: {err}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("FFmpeg install exited with status: {status}"))
    }
}

fn find_in_path(binary: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&paths) {
        let candidate = dir.join(binary);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn is_executable(path: &Path) -> bool {
    path.exists() && path.is_file()
}

fn packaged_paths() -> Result<FfmpegPaths, String> {
    let mut base = std::env::current_exe()
        .map_err(|err| format!("Unable to determine executable path: {err}"))?;
    base.pop();

    let mut ffmpeg = base.clone();
    let mut ffprobe = base;

    #[cfg(target_os = "windows")]
    {
        ffmpeg.push("bin/windows/ffmpeg.exe");
        ffprobe.push("bin/windows/ffprobe.exe");
    }

    #[cfg(target_os = "linux")]
    {
        ffmpeg.push("bin/linux/ffmpeg");
        ffprobe.push("bin/linux/ffprobe");
    }

    #[cfg(target_os = "macos")]
    {
        ffmpeg.push("bin/macos/ffmpeg");
        ffprobe.push("bin/macos/ffprobe");
    }

    Ok(FfmpegPaths { ffmpeg, ffprobe })
}
