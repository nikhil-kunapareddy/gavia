# Changelog

All notable changes to Gavia are recorded here. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.8.0] - 2026-12-29

### Changed
- **Gavia is now Gavia AI.** The new name is on the window, the menu bar, the installers and throughout the app. Saved history, settings and the storage folder (still named `Gavia`) carry over untouched.
- Updating from inside the app replaces the old version, as before; on a Mac an updated copy keeps its `Gavia` file name in Applications. Installing a new download instead: the Windows installer removes the old Gavia first, and the Linux `.deb` and `.rpm` (now `gavia-ai`) replace the `gavia` package. On a Mac, drag the old Gavia to the Trash.

### Security
- Updated `zbus` (5.19.2) and `zvariant` (5.15.2), both Linux only, for RUSTSEC-2026-0740 and RUSTSEC-2026-0741.

## [0.7.1] - 2026-12-29

### Fixed
- **Drag and drop works.** Dropping photos, a zip or a recording onto Check an image or Check an audio did nothing in the app; the window's own drop handling took every file before the page could.
- **Use default** puts the history in the default folder itself, not in a `Gavia` folder inside it, when that folder holds only files the system leaves behind (`.DS_Store`, `Thumbs.db`). Moving the history away removes those and the emptied folder too.
- The **Model** menu answers the arrow keys and Enter after a click, and closes when you click elsewhere.
- Each page opens at its top, not at the last page's scroll position.
- A photo the app can't preview says "No preview for this file" instead of showing a broken image.

### Security
- Updated `serde_json` (1.0.157) for RUSTSEC-2026-0649, -0650 and -0659, and `zbus` (5.19.1, Linux only) for RUSTSEC-2026-0724.

## [0.7.0] - 2026-12-01

### Added
- **Test files.** The storage location now has a `tests` folder of photos and recordings to try every feature on: four loon photos (one from a drone with two loons, one with none), one photo of each invasive plant Vegnet finds, and a loon call and a bullfrog for Check an audio. Its `README.txt` says what each one should show and where it came from; all are public domain or CC0 except the drone photo, which has its location removed.
- Gavia puts the folder there once, the first time this version starts. Delete it and it stays deleted. Moving the storage location takes it along.
- The download is about 6 MB larger, for the test files.

## [0.6.0] - 2026-11-24

### Changed
- **A new look**, in the Humanitarians AI style: Inter for all text, white and warm off-white with near-black text and a deep red, in light and dark. The main button is the same red on every screen. The smallest text is now 12px (11px for uppercase labels), and every text colour meets WCAG AA contrast.
- A new app icon to match: the same loon, on warm off-white, inside the red corners of a detection box.
- Headings had been showing in Times inside the app, because the old fonts came from Google Fonts, which the app's security policy blocks. The font now ships with the app (about 220 KB).
- Updated Tauri to 2.12 with its plugins, and the interface's build tools: Vite 8, Vitest 5, ESLint 10 and Tailwind 4. Tailwind only ever supplied the CSS reset, and that is all it supplies now. Building Gavia needs Rust 1.90 or later.

### Fixed
- The photo and recording file choosers have names for screen readers, and the Help and View details targets are at least 24px.

### Security
- Updated the bundled SQLite (`rusqlite` 0.41) for this month's RustSec advisory. Three more `zip` advisories in Tauri's updater are documented as unreachable, like the last three: Gavia's updates are signed installers, never zip archives.
- Updated `url` (2.5.9) and `cookie` (0.18.3) in the core's dependencies for two RustSec advisories published this week.

## [0.5.0] - 2026-11-01

### Added
- **Invasive plants.** Check an image now has a **Model** menu: Loonet looks for loons, as before, and the new Vegnet looks for four invasive lake plants (purple loosestrife, common reed, water chestnut and yellow flag iris), naming the species on every box. The result, the history and batch checks all say what was being looked for, and the same choice is in **Settings → Detection model**.
- Vegnet 1.0 comes from the loonet project. It was trained on 132 iNaturalist photos whose boxes were drafted by a model and reviewed by a person, so treat it as an early model. On its 28 validation photos it scores a mean AP@0.5 of 0.72 (water chestnut 0.96, common reed 0.80, yellow flag iris 0.59, purple loosestrife 0.54).
- The download is about 35 MB larger, for the second photo model.

## [0.4.0] - 2026-10-30

### Added
- **Check an audio** listens for loon calls. Open a recording (WAV, MP3, FLAC, OGG, M4A, or the sound of an MP4 or MOV video, up to 100 MB and 4 hours) and Gavia checks every three seconds of it. The result shows each call on a timeline you can click to hear, its confidence, and a CSV of every stretch. Like a photo check, it runs on your computer and nothing is sent anywhere. Recordings aren't saved to the history yet.
- The call model is looncall 1.0 from the loonet project: BirdNET 2.4 with a classifier trained on loon calls. BirdNET is licensed CC BY-NC-SA 4.0, so the call model is for non-commercial use.

### Security
- Updated `rustls` and its certificate crates for this month's RustSec advisories. The `zip` advisories in Tauri's updater are documented as unreachable in Gavia, since its updates are signed installers, never zip archives.

## [0.3.1] - 2026-09-29

### Added
- Check up to 25 images at once. Pick or drop several photos, a zip of them, or both. Gavia checks them one at a time with a progress bar and a Stop button. Open any image to see its boxes, and save all the ones with loons in one go.
- Files that can't be checked, such as a `notes.txt` inside a zip, are left out, and a note names them.

## [0.3.0] - 2026-09-29

### Added
- Updates. When Gavia starts, it checks GitHub for a newer release, downloads it in the background, and offers to restart into it. It never restarts on its own. **Settings → Updates** turns the check off; it is the only thing Gavia sends over the internet.

### Changed
- On Linux, only the AppImage updates itself. A `.deb` or `.rpm` install is updated through the package manager, or by installing the new file by hand.

Copies of 0.2.0 have no updater, so moving to 0.3.0 is a one-time manual install. From 0.3.0 on, updates arrive on their own.

## [0.2.0] - 2026-09-23

### Added
- Windows and Linux support. CI builds a `.dmg` (Apple Silicon), a Windows `-setup.exe`, and Linux `.deb`, `.rpm` and `.AppImage` files for every change.
- A "Loons detected" count in the result details.
- Contributing guide, code of conduct, security policy, roadmap, and issue and pull request templates.
- A Settings page: light, dark or system theme, a movable storage location, and a choice of detection model once more than one is installed.
- A Help page behind the **?** button in the header.
- A loon app icon, replacing Tauri's placeholder, and artwork for the macOS disk image window and the Windows installer.

### Changed
- The detection backend was rewritten in Rust and now runs inside the app. There's no Python sidecar, local server, port or auth token any more. The macOS download shrank from 84 MB to 43 MB.
- The interface talks to the core through Tauri `invoke`, and saved images are served over a `gavia://` URL scheme.
- Accuracy matches the Python pipeline. On `loonnet_v1` val, Python scored P 0.9062 / R 0.8788 / AP@0.5 0.8921 and Rust scores P 0.9062 / R 0.8788 / AP@0.5 0.8910. All 32 detections are reproduced, and confidences differ by at most 0.015.
- Settings are now `GAVIA_*` environment variables (`GAVIA_DATA_DIR`, `GAVIA_TILING`, …).
- On macOS, history is kept in `~/Library/Gavia`, a path without spaces, instead of `~/Library/Application Support/Gavia`.
- The detection model is called Loonet 1.0.
- The check, history and settings screens are simpler, with fewer labels and notes.

### Removed
- The Take a photo button.
- The FastAPI backend, the PyInstaller build and the Playwright end-to-end suite. Their coverage moved to Rust integration tests that run the real model, SQLite and files.

Saved history from earlier versions opens unchanged: the database schema and file layout are the same, and on macOS a history in the old folder is moved to `~/Library/Gavia` the first time the new version starts.

## [0.1.0] - 2026-09-15

### Added
- First macOS desktop build: a React interface in Tauri with a frozen Python backend running YOLO11s through ONNX Runtime.
