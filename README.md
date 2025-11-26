# MMIMpeg

Cross-platform desktop video toolkit built with Vue 3 + Tauri 2, powered by FFmpeg. Ships with bundled FFmpeg binaries and can also use system or user-provided binaries.

## Features
- Convert local files or URLs (including HLS `.m3u8`) via FFmpeg.
- Automatic FFmpeg resolution: uses system FFmpeg on Linux when available, otherwise bundled binaries; optional custom paths.
- Native file pickers for input/output selection.
- Live FFmpeg output log and cancel support while a job is running.
- Settings modal to toggle and set custom FFmpeg/FFprobe paths.

## Requirements
- Node.js 18+ and npm.
- Rust toolchain (Rust 1.77+ recommended) for Tauri builds.
- On Linux, FFmpeg is optional (the app can install it via apt when missing) but recommended for system-path usage.

## Setup
```bash
cd /mnt/c/Dev/Projects/Desktop/mmimpeg   # adjust if your path differs
npm install
```

## Development
```bash
npm run tauri dev
```
- Starts Vite with hot reload and launches the Tauri shell.
- Rust backend rebuilds on change (restart if watchers miss changes on `/mnt/c`).
- If file watching is flaky under WSL, set `TAURI_DEV_WATCHER=poll` before running.

## Using custom FFmpeg binaries
- Open the Settings modal and toggle “Use my own FFmpeg binaries”.
- Provide paths to both FFmpeg and FFprobe. These override bundled/system binaries for the session.

## Packaging
```bash
npm run tauri build
```
Creates platform-specific bundles using the bundled binaries unless custom paths are supplied at runtime.

## Notes
- The app streams FFmpeg stderr/stdout to the UI log and allows canceling an in-flight conversion.
- Bundled binaries live under `src-tauri/bin/<platform>/`; system FFmpeg is preferred on Linux when present.
