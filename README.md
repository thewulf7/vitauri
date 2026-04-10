# Vitauri

Vitauri is a minimal Tauri-inspired framework for shipping React-style UIs on hacked PS Vita hardware without a webview. The Rust shell owns lifecycle, assets, input, IPC, and rendering; the frontend is carried as embedded JS/TS assets and compiled into an immediate-mode draw list.

## Current shape

- `src/frontend.rs` defines a tiny React-like node tree and a demo bundle.
- `src/render.rs` converts the declarative tree into immediate-mode canvas commands.
- `src/runtime.rs` owns lifecycle, command registration, embedded assets, and frame pumping.
- `src/platform.rs` provides a host fallback that simulates the Vita's 960x544 display at 60 FPS.
- `static/frontend/` holds the authored TS/JS frontend payload that mirrors the Rust demo tree.

## Why this layout

- It follows the Rust-on-Vita guidance to target `armv7-sony-vita-newlibeabihf` and package via `cargo-vita`.
- It keeps the web-style authoring model separated from the native shell, like Tauri.
- It avoids a webview entirely by letting Rust own the final draw list, which is friendlier to Vita memory and CPU budgets.

## Build locally

Install dependencies first:

```bash
./scripts/install-deps.sh --host-only
```

The repo pins the Rust toolchain through `rust-toolchain.toml`, so `cargo` commands in this directory will use nightly automatically. Then run the app:

```bash
cargo run
```

This host build prints frame summaries and exercises the IPC bridge on frame 2.

## Build for PS Vita

1. Run `./scripts/install-deps.sh`.
2. If `VITASDK` is unset, the script installs VitaSDK into `~/.local/vitasdk` and prints the `VITASDK` and `PATH` exports you should add to your shell profile.
3. The repo pins `nightly` through `rust-toolchain.toml`, so you can build directly with `cargo vita build vpk -- --release` or `cargo vita-vpk`.

The generated `.vpk` will land under the target directory for the Vita build profile.

## Upload to Vita

`cargo-vita` can use `vitacompanion` on the device for FTP uploads and command execution.

1. Install `vitacompanion` on the Vita by copying `vitacompanion.suprx` to `ur0:/tai` and adding this to `ur0:/tai/config.txt`:

```ini
*main
ur0:tai/vitacompanion.suprx
```

1. Reboot the Vita and make sure it is reachable on your network.
1. Export `VITA_IP=your-vita-ip` on the host.
1. Upload a release VPK with `cargo vita-upload`. This repo sends the file to `ux0:/data/`, which is a safer default than `ux0:/download/` because it exists on more devices.
1. For a faster inner loop after the app is installed once, push a fresh `eboot.bin` and launch it with `cargo vita-update-run`.

`vitacompanion` provides the FTP server on port `1337` and the command server on port `1338` that `cargo-vita` uses for these flows.

## Next steps

- Replace the host renderer with a real Vita backend built on `vita2d` or a small GLES path.
- Add a compile step that lowers TSX into the native node tree or a compact binary UI IR.
- Introduce retained input focus, flexbox-like layout, image/font assets, and diff-based state updates.
