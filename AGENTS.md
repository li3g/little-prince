# The Little Prince

A short 3D exploration game for Gizlet handhelds, in Rust + raylib: walk three tiny planets and fly to the next. Setup, controls, environment variables and key files are in [README.md](README.md).

## Commands

Run these from the repository root. `./scripts/dev.sh test` must pass before each commit. Also run `./scripts/dev.sh package` after changing the build, packaging, assets, or `gizlet.toml`.

| Command | Does |
| --- | --- |
| `./scripts/dev.sh run` | Runs the desktop game with keyboard and gamepad input; add `--release` for full speed |
| `./scripts/dev.sh build` | Builds the desktop executable with the committed `Cargo.lock` |
| `./scripts/dev.sh test` | Checks the world, collisions, meshes, saves, menus, achievements, text, replays' parser and input |
| `./scripts/dev.sh package` | Writes the Gizlet OS `.gzl` to `dist/`; needs zig and `GIZLET_RAYLIB_LIB` |
| `./scripts/dev.sh package TARGET...` | Writes the Windows, macOS, or web `.gzl` packages declared in `gizlet.toml` to `dist/`, on a host that can build them |
| `./scripts/dev.sh web` | Builds the WebAssembly browser version into `dist/web/`; needs Emscripten 7.0.1 (`EMSDK`) |
| `./scripts/dev.sh test-web` | Plays through the built `dist/web/` game in Chromium standalone and inside a sandboxed gizlet.io player frame |
| `./scripts/play-tests.sh [FILE...]` | Plays the button replays in `tests/scripts` on the desktop build and reports which failed |

Also keep `cargo clippy --all-targets` and `cargo fmt --check` clean, and run the replays after changing controls, the story or saves.

## Gizlet rules

- `gizlet.toml` describes the app for the Store and devices, as the [format specification](https://github.com/gizlet/gizlet/blob/main/docs/gizlet-toml.md) defines. Keep `id`, the package targets, and the save layout compatible with released versions.
- Every push to `main` publishes `<version>-dev.<run number>` to the Store's dev channel. Pushing `v<version>` on a commit in `main` publishes to stable; after it, open a pull request that raises `version`. Keep `version` plain in `gizlet.toml`, without a `-` or `+` suffix, and change it only after a stable release or for an agreed release.
- Design for the R36S's D-pad, A, and B on every screen, with keyboard equivalents on desktop. Scale cleanly from the screen's actual size rather than assuming a single resolution: the game runs on the R36S (640×480), the R36MAX2 (1024×768), resizable high-DPI desktop windows, and the web player's frame, so check at least 640×480, 1024×768, and a resized desktop window. Confirm and back follow the Launcher's A/B setting in `GIZLET_SWAP_AB`.
- Read keys, controllers and handheld buttons through `gizlet-device-input` (in `src/input.rs`), which applies `GIZLET_INPUT_CONFIG` on desktops, `GIZLET_SWAP_AB` on handhelds, and `gizlet-input` in the browser, and never binds reserved keys (Escape, Tab, F1–F12, modifiers). Do not add key tables of its own, and do not read keys directly in the browser build.
- Keep the web build (`./scripts/dev.sh web` and `./scripts/dev.sh test-web`) working, so the app can be played at gizlet.io before installing.
- Keep saves and app state under `GIZLET_SAVE_DIR` (and through `gizlet-input`'s `guest().storage` in the browser). Choose localized text from `GIZLET_LANG`: every string in `src/text.rs` has Chinese and English.
- Keep handheld-only features (such as `gizlet-device-input/evdev` and `rayui/gizlet-os`) behind the `gizlet-os` feature and handheld-only code behind `cfg(all(target_os = "linux", feature = "gizlet-os"))`, and find assets beside the executable (or in `/assets` on Emscripten), so the Windows, macOS, and web packages keep building.
- Mind the Mali-G31: every triangle costs fragment time. Measure with `LITTLEPRINCE_PROFILE=1` on a handheld before and after changing rendering, as the README's performance notes do.
- Ship only code and assets the project may redistribute. Record each third-party asset in `ASSETS.md` and keep the license notices of copied code.
- Keep `README.md` and this file current when commands, controls, structure, or rules change.

Checked against [gizlet/skill](https://github.com/gizlet/skill) at `20e032243f7eb243800e5159298baeaddb2475e0`. Use its migration guide to adopt newer conventions.
