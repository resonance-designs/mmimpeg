use crate::ffmpeg_paths;
use once_cell::sync::Lazy;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter};

#[tauri::command]
pub fn convert_video(
    app: AppHandle,
    input: String,
    output: String,
    custom_ffmpeg: Option<String>,
    custom_ffprobe: Option<String>,
) -> Result<String, String> {
    if input.is_empty() || output.is_empty() {
        return Err("Input or output path is empty".into());
    }

    let is_url = input.starts_with("http://") || input.starts_with("https://");

    if !is_url {
        let input_path = Path::new(&input);
        if !input_path.is_file() {
            return Err(format!("Input file not found: {}", input));
        }
    }

    let output_path = Path::new(&output);
    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            return Err(format!(
                "Output directory does not exist: {}",
                parent.display()
            ));
        }
    }

    let paths = resolve_paths(&app, custom_ffmpeg, custom_ffprobe)?;
    println!("Using ffmpeg at {}", paths.ffmpeg.display());

    let mut child = Command::new(&paths.ffmpeg)
        .args(["-i", &input, "-c", "copy", "-y", &output])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("Failed to start ffmpeg: {err}"))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    {
        let mut slot = CURRENT_PROCESS.lock().unwrap();
        *slot = Some(child);
    }

    if let Some(out) = stdout {
        let handle = app.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(out);
            for line in reader.lines().flatten() {
                let _ = handle.emit("ffmpeg-output", line);
            }
        });
    }

    if let Some(err) = stderr {
        let handle = app.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(err);
            for line in reader.lines().flatten() {
                let _ = handle.emit("ffmpeg-output", line);
            }
        });
    }

    let status = {
        let mut slot = CURRENT_PROCESS.lock().unwrap();
        if let Some(child) = slot.as_mut() {
            child.wait().map_err(|err| format!("ffmpeg wait failed: {err}"))?
        } else {
            return Err("ffmpeg process handle missing".into());
        }
    };

    {
        let mut slot = CURRENT_PROCESS.lock().unwrap();
        slot.take();
    }

    if !status.success() {
        return Err(format!(
            "ffmpeg failed ({:?}). Command: {} -i {} -c copy -y {}",
            status.code(),
            paths.ffmpeg.display(),
            input,
            output
        ));
    }

    let msg = format!("Video converted from '{}' to '{}'", input, output);
    let _ = app.emit("ffmpeg-complete", msg.clone());
    Ok(msg)
}

fn resolve_paths(
    app: &AppHandle,
    custom_ffmpeg: Option<String>,
    custom_ffprobe: Option<String>,
) -> Result<ffmpeg_paths::FfmpegPaths, String> {
    let custom_ffmpeg = custom_ffmpeg
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let custom_ffprobe = custom_ffprobe
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    match (custom_ffmpeg, custom_ffprobe) {
        (Some(ffmpeg), Some(ffprobe)) => {
            let ffmpeg_path = PathBuf::from(ffmpeg);
            if !ffmpeg_path.is_file() {
                return Err(format!("Custom ffmpeg not found: {}", ffmpeg));
            }
            let ffprobe_path = PathBuf::from(ffprobe);
            if !ffprobe_path.is_file() {
                return Err(format!("Custom ffprobe not found: {}", ffprobe));
            }
            Ok(ffmpeg_paths::FfmpegPaths {
                ffmpeg: ffmpeg_path,
                ffprobe: ffprobe_path,
            })
        }
        (None, None) => ffmpeg_paths::ensure_ffmpeg_paths(app),
        _ => Err(
            "Provide both custom ffmpeg and ffprobe paths when using custom binaries.".into(),
        ),
    }
}

#[tauri::command]
pub fn cancel_conversion() -> Result<String, String> {
    let mut slot = CURRENT_PROCESS.lock().unwrap();
    if let Some(child) = slot.as_mut() {
        child
            .kill()
            .map_err(|err| format!("Failed to cancel conversion: {err}"))?;
        *slot = None;
        return Ok("Conversion cancelled.".into());
    }
    Err("No active conversion.".into())
}

static CURRENT_PROCESS: Lazy<Mutex<Option<std::process::Child>>> =
    Lazy::new(|| Mutex::new(None));
