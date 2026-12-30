# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

Gavia finds loons in field photographs: open an image, get bounding boxes with
confidence scores, keep the ones worth keeping. A **Model** menu on the Check
page swaps in vegnet, which boxes four invasive lake plants instead. It also
listens for loon calls in recordings (**Check an audio**): a probability for
every 3 s window. One Tauri 2 app for macOS (Apple Silicon), Windows and
Linux: a React 18 + TypeScript interface (Vite, Tailwind) over a Rust core that
runs YOLO11s (loons), YOLO26s (plants) and BirdNET (calls) through ONNX
Runtime (`ort`).
Offline except for an update check at startup, which Settings can turn off.
There was a Python/FastAPI backend until the Rust port; it is gone, and `src-tauri/tests/fixtures/python_reference.json` is what remains of it.

## Commands

Everything runs from `desktop/`.

```bash
npm run app            # the full app with live reload (Vite on :5173 + Rust core)
npm run dev            # interface only, in a browser, against src/dev/browserPreview.ts
npm run app:build      # release build + installers; on macOS also runs make-dmg.sh
npm test               # vitest run
npm run typecheck      # tsc -b --noEmit
npm run lint           # eslint . (type-checked rules)
npm run format:check   # prettier; CI runs this
npm test -- src/services/historyService.test.ts     # one file
npm test -- -t 'saving'                             # one case
npm run test:coverage                               # ~98% of statements
npm run release        # maintainers: tag + GitHub pre-release; CI attaches installers
```

Core (from `desktop/src-tauri/`):

```bash
cargo test                          # unit + integration; real model, ~60s in debug
cargo test --lib                    # unit only, ~3s
cargo test --test workflow          # Service end to end: detect, save, list, assets
cargo test --test parity            # vs Python reference; needs the loonnet dataset
cargo test --test calls             # call model on every audio container, vs Python
cargo test --test call_parity       # call model on the looncall val split; needs loonet's audio
cargo test --test plants            # vegnet vs Python on fixtures (+ its val split if present)
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run --release --example evaluate -- --split ~/Documents/loonet/data/annotated/loonnet_v1/val.txt
cargo run --release --example evaluate -- --split ~/Documents/loonet/data/annotated/vegnet_v1/val.txt \
    --model resources/models/veg_v1.onnx   # per class, plus the mean
```

The call model is rebuilt from loonet by two Python scripts in `desktop/scripts/`
(each docstring says which environment it needs): `export_looncall.py` writes
`resources/calls/looncall_v1.{onnx,json}` and checks it against TFLite;
`looncall_reference.py` rewrites `tests/fixtures/looncall_reference.json`.
vegnet likewise: `export_vegnet.py` writes `resources/models/veg_v1.{onnx,json}`
(checked against PyTorch), and `vegnet_reference.py` rewrites
`tests/fixtures/vegnet_reference.json` with Gavia's pipeline in Python.

`tauri::generate_context!` embeds `../dist`, so `cargo` commands need a built
frontend (`npx vite build`) on a fresh checkout. `npm run app` builds it for you.

## Architecture

**The UI talks to the core over `invoke`, not HTTP.** No server, port or token.
`src/services/api.ts` is the only module that calls `invoke`, through `call()`,
which turns every rejection into a typed `ApiError` whose `code` the UI branches
on (`ACTIONABLE_CODES` in `App.tsx`). Outside the app (`'__TAURI_INTERNALS__'`
absent) `call()` routes to `src/dev/browserPreview.ts`, a fake core.

**Uploads are one binary body, framed.** `detect` and `save_result` take a raw
`invoke` body: little-endian u32 length, that much JSON metadata, then the file.
`frame()`/`unframe()` in `api.ts` and `unframe` in `service.rs` must agree.
This keeps a 20 MB photo out of any JSON encoder.

**Saved images reach `<img>` through the `gavia://` scheme** (`protocol.rs`),
spelled `gavia://localhost/...` on macOS/Linux and `http://gavia.localhost/...`
on Windows (`platform::ASSET_ORIGIN`). Responses carry
`Access-Control-Allow-Origin: *` — without it the annotated-download canvas
in `DetectionResult.tsx` is tainted and `toDataURL` throws. The CSP in
`tauri.conf.json` must list both spellings in `img-src`.

**`service.rs` is the contract, `commands.rs` is a thin adapter.** `Service`
holds no Tauri types, which is what lets `tests/workflow.rs` drive the real
model, SQLite and files without a webview. The model loads on a background
thread at startup; a `detect` that arrives first blocks on a condvar until it is
ready. A model that fails to load leaves the app `degraded`, not dead: history
still works and `detect` returns `MODEL_UNAVAILABLE`.

**`detection/` is pure** and owns what Ultralytics would otherwise do:
`loader` (sniff, EXIF, bomb guard, decode), `preprocess` (letterbox, tile plan),
`detector` (the ORT session), `postprocess` (decode, NMS, clamp, percentages).
Two output layouts, picked by `output.end_to_end` in the model's `.json`:
YOLO11's `(1, 4 + classes, 8400)` anchors (centre/size, then class-agnostic
NMS) through `postprocess::decode`, and YOLO26's `(1, 300, 6)` boxes
(`x1, y1, x2, y2, score, class`, already chosen by the model, so no NMS unless
tiled) through `decode_end_to_end`. Both are in letterboxed pixels. Warm-up
checks the real output shape against the `.json`, so a mislabelled model fails
to load rather than every check.

**Parity with the Python pipeline is deliberate and tested.** The model's
accuracy was measured on the pixels Pillow produced, so the port matches them:
Pillow-compatible bilinear resampling (`fast_image_resize` convolution),
round-half-to-even (`round_ties_even`, Python's `round`), `f32` arithmetic in
`decode` (NumPy's), and Pillow's `draft()` factor rule for reduced JPEG decodes.
`evaluate` is authoritative for accuracy; `tests/parity.rs` pins per-box
agreement (worst confidence delta 0.015, box 0.15 points at the port). Do not
loosen those tolerances to make a change pass — find out why it moved.

**Reduced-scale JPEG decoding is a full decode plus a box average**, not
jpeg-decoder's scaled IDCT. The scaled IDCT upsamples chroma differently and
was measured at mean error 1.2 levels (max 34) against Pillow's draft; the box
average is 0.33 (max 10). The price is briefly holding the full-size image.

**Each photo model says what it looks for.** `subject` in its `.json`
(`{"one": "invasive plant", "many": "invasive plants"}`; absent means loons)
reaches the UI as `ModelEntry.subject` and `DetectionResult.subject`, and all
wording ("2 loons detected", "No invasive plant detected", batch and history
summaries) comes from it, never a hard-coded "loon". Saved results don't store
it: `to_wire` looks the model up by `model_name`, so a result whose model has
gone reads as a loon check. Box labels are each class's `display_labels`.

**Boxes are percentages (0–100), never pixels**, from `postprocess` through the
commands to the CSS in `DetectionOverlay`. `imageWidth`/`imageHeight` are always
the user's original post-EXIF dimensions, not the reduced decode's.

**Detection and persistence are separate on purpose.** `detect` returns a result
with `imageUrl: ""` and writes nothing; `save_result` commits it with the image
re-sent from the UI. No staging area means nothing to expire after a crash, and
what is stored is exactly what the reviewer looked at.

**Loon calls are `calls/`, pure like `detection/`.** `detect_calls` takes a
framed recording and returns `CallResult`: every 3 s window with its
P(loon call), plus the threshold; the UI merges consecutive calls. The model is
looncall (loonet): BirdNET 2.4 up to its 1024-d embedding plus a logistic
regression, one ONNX graph from `(batch, 144000)` audio at 48 kHz to `p_loon`.
`decode` streams packets through Symphonia and downmixes as NumPy's `f32` mean
does, so a 4-hour file never sits in memory as samples; `windows` cuts
`round(3 s × rate)` source samples back to back and pads the last; `resample`
is `scipy.signal.resample` (per-window FFT), which is how `birdnet` reached
48 kHz. MP3 is gapless-trimmed as mpg123 does; MP4 priming is skipped from the
edit list by hand (`mp4_priming`), because Symphonia 0.5 ignores it and
ffmpeg didn't — without it M4A drifted 0.054 from Python. The call model loads
on first use, not at startup, and lives in `resources/calls/`, not `models/`,
so it is never offered as a photo model. Recordings are not stored.

**Tiling is off by default and should stay off unless measured.** 64% of
labelled loons are larger than a 640px tile, so tiles see fragments and
precision collapses (AP@0.5 0.892 single-pass vs 0.231 tiled). The code is kept
for genuine small-object drone imagery; `GAVIA_TILING=true` turns it on.

**Storage** is `rusqlite` (no ORM) plus files: originals byte-for-byte in
`images/`, lossy WebP thumbnails (q72, `webp` crate) in `thumbs/`, metadata in
`gavia.db`, one connection behind a mutex. Schema, directory names and the
`created_at` format (`%Y-%m-%dT%H:%M:%S+00:00`) are exactly the Python
backend's. `platform::default_data_dir()` returns `~/Library/Gavia` on macOS
(no spaces) and the Python paths elsewhere (`%LOCALAPPDATA%\Gavia`,
`~/.local/share/gavia` — lowercase on Linux), not Tauri's identifier-based
`app_data_dir`. The old macOS default, `~/Library/Application Support/Gavia`,
is `platform::legacy_data_dir()`; `storage::adopt_legacy_library` renames a
history found there into the new default at startup, and keeps using the old
folder if the rename fails. Changing a default without such a move orphans
existing users' history.
`user_version` versions the schema; migrations are forward-only.
The storage location also holds `tests/`: sample photos and recordings for
every feature, bundled from `resources/tests/` (its `README.txt` is what users
read) and copied in by `Service::open` once per `storage::TEST_FILES_VERSION`,
recorded as `testFiles` in `settings.json`, so a deleted folder stays deleted
(a `GAVIA_DATA_DIR` location gets them without the note).
Copies skip files already there, and moves carry the folder (`LIBRARY_ENTRIES`).
Raise the version when the set changes. `tests/test_files.rs` runs the real
models on every file and fails if one stops showing what the README promises or
the README misses a file. Nothing in it may carry GPS: strip drone EXIF first
(`exiftool -all= -tagsFromFile @ -Orientation`).

**Settings** (`settings.rs`, `models.rs`, the settings half of `service.rs`)
covers the storage location and the model. `settings.json` lives in Tauri's
`app_config_dir`; `GAVIA_DATA_DIR` overrides and locks the location. Moving
storage holds the repository's write lock, checkpoints the WAL, *copies* the
library (`storage::copy_library`), opens the copy, swaps it in, and only then
deletes the original. A destination with a `gavia.db` is reopened instead of
moved into, and a non-empty folder gets a `Gavia/` subfolder. Models are every
`.onnx` + `.json` pair in the bundled `resources/models` plus
`<storage>/models`; switching sets the slot to `starting` and reloads on a
thread. The same choice is the **Model** menu on the Check page
(`components/ModelPicker.tsx`, used by both pages), so `App` loads settings
whenever the Check page shows. The theme is not a core setting: `src/lib/theme.ts` keeps it in
`localStorage` and sets `data-theme` on `<html>` in `main.tsx` before the first
render; every colour in `index.css` is a variable on `:root` /
`:root[data-theme='dark']` except the detection boxes, which stay red on photos.
`window.confirm` is a silent `false` in WKWebView, so confirmations go through
`services/dialog.ts` (tauri-plugin-dialog).

**Updates** come from GitHub Releases through `tauri-plugin-updater`. The UI
starts the check (`services/updateService.ts`) once per launch unless
`gavia.autoUpdate` is `off` in `localStorage` (`lib/updates.ts`, like the
theme), downloads in the background, and restarts only when the reviewer
clicks. The core registers the plugin in `setup` only where
`platform::can_self_update()` (not a Linux `.deb`/`.rpm`); without it the check
fails and the UI treats that as no update. The endpoint is
`releases/latest/download/latest.json`, so only a release promoted to Latest
reaches installed copies. Tag builds sign update archives with the
`TAURI_SIGNING_PRIVATE_KEY` secret, passing
`--config src-tauri/tauri.updater.conf.json` (other builds can't see the
secret, so they make no archives), and the
`update manifest` job writes `latest.json` with `scripts/updater-manifest.mjs`.
The public key is `plugins.updater.pubkey` in `tauri.conf.json`; replacing it
strands every installed copy.

**OS-specific code lives only in `platform/{macos,windows,linux}/`**, each
exposing the same items, re-exported by `platform/mod.rs` under `cfg`. A new
item goes into all three.

**Frontend state all lives in `App.tsx`**; pages and components are
presentational. No router — `page` is a `Page` state value.

## Conventions

- **Styling is hand-written semantic CSS in `src/index.css`**. Tailwind 4
  supplies only its Preflight reset (`@import 'tailwindcss/preflight.css'`,
  compiled by `@tailwindcss/postcss`): no utilities, no config, no `@apply`.
  Add a class to `index.css` and reference it by name.
- **Fonts are bundled, never fetched.** Inter comes from `@fontsource-variable/inter`,
  imported in `main.tsx`. The CSP's `default-src 'self'` blocks remote fonts, so
  an `@import` from Google Fonts silently falls back to Times in the app (it
  still works in `npm run dev`, which is how that went unnoticed).
- Wire types are camelCase (`#[serde(rename_all = "camelCase")]`) to match
  `src/types/detection.ts` exactly.
- Every command rejects with `ApiError { code, message, status, requestId }`
  from `error.rs`. Add a constructor there rather than inventing a shape.
- Rust: `unsafe` is forbidden crate-wide; clippy runs with `-D warnings` in CI;
  no `unwrap()` on user or disk data. Edition 2024, so collapsible `if let`s are
  written as let-chains.
- Prettier: no semicolons, single quotes, 100 columns. ESLint runs
  `recommendedTypeChecked`, so new source files must fall under
  `tsconfig.app.json`'s `include: ["src"]`. Plain-object throws in tests go
  through a `rejectWith(value: unknown): never` helper (`only-throw-error`), and
  test helpers must not start with `use` (`rules-of-hooks`).
- `src/test/setup.ts` shims `localStorage` and `URL.createObjectURL`; don't
  re-mock those globally in individual tests.
- `@tauri-apps/api/mocks`' `clearMocks()` leaves an empty `__TAURI_INTERNALS__`
  behind, which makes `inApp()` true; tests that mock IPC delete it in `afterEach`.

## Testing

- **Rust unit** (`#[cfg(test)]` at the bottom of each file) — pure logic;
  several compare against `tests/fixtures/python_reference.json` and the tiny
  images in `tests/fixtures/images/` (EXIF orientations 1–8, MPO, PNG, WebP).
- **Rust integration** (`tests/`) — `model.rs` is the only thing that catches a
  bad model export (`calls.rs` for the call model, against Python numbers for
  one clip per container in `tests/fixtures/audio/`; `plants.rs` for vegnet and
  the only run of `decode_end_to_end`, against `vegnet_reference.json` on the
  photos in `tests/fixtures/plants/` and, when present, the vegnet_v1 val split
  or `GAVIA_VEGNET_SPLIT`); `call_parity.rs` skips
  like `parity.rs` unless loonet's `data/looncall_raw` is there; `workflow.rs`
  is the contract `src/services/` relies on; `test_files.rs` checks the
  shipped sample files against their README; `parity.rs` skips unless the loonnet val split is at the default path or
  `GAVIA_VAL_SPLIT`, so it never runs in CI.
- **Frontend unit** — components and services in jsdom.
- **`App.workflow.test.tsx`** — mocks only IPC (`mockIPC`), so the real service
  layer runs against core-shaped replies. Its fake core must match `service.rs`.

When adding a command or changing a result's shape, update `service.rs` (+
`tests/workflow.rs`), `commands.rs` and `generate_handler!` in `lib.rs`,
`src/types/detection.ts`, the fake core in `App.workflow.test.tsx`, and
`src/dev/browserPreview.ts` together.

## CI and releases

`.github/workflows/desktop.yml`: `frontend` (typecheck, lint, format, coverage,
build), `rust (macOS|Windows|Linux)` (fmt on Linux, clippy, test), `audit`
(`npm audit`, `cargo audit`), then `installers (…)` on all three, uploaded as
artifacts on every run. A `v*` tag skips the checks, attaches installers and
signed update archives to the release `npm run release` created, and then
`update manifest` attaches `latest.json` — releases are created with a person's
`gh` login because a workflow token can't create a release that triggers other
workflows. Linux system packages live in
`.github/actions/setup-desktop-build/action.yml`. `main` is protected by a
repository ruleset (PR + one approval + the check jobs; admin and write roles
may bypass the approval in pull-request mode).

## Gotchas

- **MPO is a supported format.** It is a JPEG with extra frames (7% of the
  training set); `sniff` reports it as JPEG and decoding yields frame 0.
- `loader::read_dimensions` reads EXIF orientation from the header rather than
  decoding, because the tile-vs-draft decision has to be made first.
- The detector serialises inference behind one mutex that also guards the
  reused input buffer. Hold it for a whole image, not per tile.
- `Repository::save` inserts the row *before* writing any file. Writing files
  first means a save under an existing id overwrites the stored photo and then
  the failed insert's rollback deletes the original's files.
- **ONNX Runtime has no Intel Mac build**, so macOS ships for
  `aarch64-apple-darwin` only. `ort` downloads and statically links ORT at build
  time (`download-binaries`); the app's only network connection is the update
  check.
- **The bundle must be ad-hoc signed or file dialogs abort the app.**
  `bundle.macOS.signingIdentity: "-"` (in `tauri.macos.conf.json`) is
  load-bearing: without it `+[NSOpenPanel openPanel]` returns nil, wry does not
  guard it, and the process aborts with SIGABRT when the user clicks upload.
  `scripts/make-dmg.sh` runs `codesign --verify --deep --strict` before
  packaging so this cannot reach a user.
- **A valid signature does not rule that abort out.** The panel service can also
  stall for reasons outside the bundle (a wedged File Provider daemon): AppKit
  waits 60s in `_initBridgeAndStuff`, then asserts *Advance to configuration
  phase semaphore timed out* at `NSSavePanel.m:448`. Check
  `log show --predicate 'process == "gavia"'` and the click-to-crash gap before
  suspecting the bundle.
- **`dragDropEnabled: false` on the window is load-bearing.** At Tauri's
  default the native handler claims every file drop (it returns `true`, which
  blocks the webview's own), so the drop zones in `ImageUploader` and
  `AudioUploader` never receive a file, on every platform. jsdom tests can't
  see this; only a drop onto a built app can.
- `hardenedRuntime` is off: pointless without notarisation.
- The `.dmg` is built by `scripts/make-dmg.sh` with `hdiutil create`, not
  Tauri's dmg target (which races Spotlight on unmount and fails with
  `Resource busy`). macOS `bundle.targets` is `["app"]`; Windows is NSIS
  (`currentUser`), Linux deb/rpm/AppImage, each in its `tauri.<os>.conf.json`.
- The `.dmg` window layout is a checked-in Finder `.DS_Store`
  (`src-tauri/installer/dmg-DS_Store`, made by `dmg-layout.py`), because
  `hdiutil create` never mounts the image for Finder to lay out. It finds
  `.background.tiff` by path on a volume named after `productName` (`Gavia AI`),
  and the icon positions refer to `Gavia AI.app` and `Applications` by name, so
  changing `productName` means regenerating it (`dmg-layout.py` says how).
- **The app is "Gavia AI"; everything that identifies it is still `gavia`.**
  `productName` names the bundles, window, installers, Start menu and package
  names, and was `Gavia` until the rename. The identifier
  (`ai.humanitarians.gavia`, which keys `settings.json`, webview storage and
  the macOS bundle), the binary (`gavia`), the data folders and the repo stay as
  they were: renaming them orphans settings or history. Windows and Linux
  key installs on the product name, so the rename is bridged there:
  `installer/nsis-hooks.nsh` silently runs the old `Gavia` uninstaller first
  (it deletes only files it installed by name, and moves `tests\` out of reach,
  because the install folder is the history folder), and the deb/rpm conflict
  with, replace or obsolete `gavia`. macOS updates swap the bundle in place, so
  an updated copy stays at `Gavia.app`. Release assets get dots for spaces
  (`Gavia.AI_…`); `updater-manifest.mjs` builds URLs from the uploaded names.
- Installers are unsigned (ad-hoc on macOS), so Gatekeeper and SmartScreen warn;
  the README documents the workaround.
- Dependencies build without debug info (`[profile.dev.package."*"]`); a debug
  build of Tauri plus ORT is several GB otherwise.
- The photo models are AGPL-3.0 (inherited from Ultralytics YOLO11 and YOLO26)
  and so is this repo.
- vegnet runs through the same Pillow-style letterbox as the loon model, not
  Ultralytics' cv2 one it was trained with. Measured with the same scoring on
  its val split: mean AP@0.5 0.720 here, 0.731 through Ultralytics' square
  ONNX pipeline (about one box on 32). Ultralytics' own report (0.80) uses a
  rectangular letterbox and a different AP, so don't compare against it.
- The call model contains BirdNET 2.4, which is **CC BY-NC-SA 4.0
  (non-commercial)**; its `.json` says so. BirdNET's spectrogram takes the real
  part of an RFFT, which tf2onnx can't convert; `export_looncall.py` swaps in
  a cosine-matrix MatMul folded into the mel filterbank. Re-export with that
  script, never by hand.

## Model

`resources/models/loon_v1.json` holds provenance, thresholds, class labels,
metrics and a checksum; `model_info` reports it, so claims cannot drift from the
loaded weights. Swapping in a retrained model is a two-file drop-in. Current:
P 0.906 / R 0.879 / AP@0.5 0.891 on the `loonnet_v1` val split (0.892 under the
Python pipeline). `veg_v1` (Vegnet 1.0, YOLO26s, 4 classes): mean AP@0.5 0.720
on the `vegnet_v1` val split, per class 0.96 water chestnut, 0.80 common reed,
0.59 yellow flag iris, 0.54 purple loosestrife; its boxes are Grounding DINO
drafts, reviewed. Training lives in the separate `loonet` repo.
