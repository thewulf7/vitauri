# Vitauri architecture

## Runtime pipeline

1. `FrontendBundle` embeds authored TS/JS assets and points at the app entrypoint.
2. A React-like node tree acts as the native intermediate representation for the UI.
3. `compose_draw_list` lowers that tree into immediate-mode canvas commands.
4. `Platform` owns frame pacing, controller input, and presentation.
5. `App` registers IPC handlers so frontend interactions can invoke Rust commands.

## Tauri-inspired mapping

- Tauri window/webview -> Vitauri shell + canvas renderer
- Tauri frontend assets -> embedded TS/JS bundle in `static/frontend/`
- Tauri `invoke` -> Rust command registry in `App`
- Tauri lifecycle -> `Platform::next_frame()` loop at 60 FPS

## Vita-specific constraints

- Screen: 960x544, fixed landscape
- CPU/GPU budget: target simple immediate-mode passes and small retained state
- Memory: avoid a heavy JS engine and web stack on a 512 MB device
- Packaging: lean on `cargo-vita` so `cargo vita build vpk -- --release` remains the outer build command

## Recommended next implementation milestones

1. Add a true Vita renderer using `vita2d` or GLES for quads, text, and textures.
2. Compile TSX into the native node tree or a compact binary scene format.
3. Implement a state/update model similar to React hooks with partial redraw support.
4. Map Vita controls and touch input to focus, pointer, and command dispatch.
