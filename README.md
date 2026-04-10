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

```bash
cargo run
```

This host build prints frame summaries and exercises the IPC bridge on frame 2.

## Build for PS Vita

1. Install VitaSDK and `cargo-vita`.
2. Add the Vita target: `rustup target add armv7-sony-vita-newlibeabihf`.
3. Export `VITASDK=/path/to/vitasdk`.
4. Run `cargo vita build vpk -- --release` or `cargo vita-vpk`.

The generated `.vpk` will land under the target directory for the Vita build profile.

## Next steps

- Replace the host renderer with a real Vita backend built on `vita2d` or a small GLES path.
- Add a compile step that lowers TSX into the native node tree or a compact binary UI IR.
- Introduce retained input focus, flexbox-like layout, image/font assets, and diff-based state updates.
