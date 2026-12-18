# External dependencies

Problems in external projects whose fix would help hodow, and pitfalls whose workaround lives here. Nothing is reported upstream without asking first.

## winit 0.30 / android-activity 0.6.1

- What is wrong: depending on `winit` for an Android target without enabling one of its `android-native-activity` / `android-game-activity` features pulls in `android-activity` with neither backend, which fails with `compile_error!("Either game-activity or native-activity must be enabled")` followed by unresolved `PointerImpl`-style types. A plain executable (`hodow`) has no activity, so it cannot pick a backend.
- Minimal example: `cargo check -p hodow --target aarch64-linux-android --no-default-features --features cpu_suite,serve,gpu`.
- Workaround: the windowed OpenGL path (`hodow_gpu::opengl::gui`, `winit`, `glutin-winit`) is compiled out on Android; only the headless EGL context is used there.
- Status: pitfall, not a bug.

## Android NativeActivity: views are never drawn

- What is wrong: `NativeActivity` calls `getWindow().takeSurface(...)`, so the window surface belongs to native code; a `WebView` set with `setContentView` is laid out (1080x1647 in `dumpsys`) but the screen stays black.
- Workaround: `HodowWebView` shows the WebView in a `Dialog`, which has a window (surface) of its own.
- Status: pitfall, not a bug.

## Android `eglGetProcAddress` answers every name

- What is wrong: it returns a non-null stub even for entry points the context cannot call (ES 1 functions such as `glGetPointerv` while an ES 3 context is current); the stub jumps through a null table and the process dies with SIGSEGV at pc 0. The `gl` crate's `is_loaded()` and our "driver does not export" skip therefore do not work there.
- Workaround: `fixed_function_on_es` in `hodow_gpu/src/opengl/tests/mod.rs` skips GL 1.x tests on an OpenGL ES context. Other desktop-only functions called from a test that is not GL 1.x would still crash.
- Status: pitfall, not a bug.

## Rust stable vs `hodow_cpu` on Android

- What is wrong: `hodow_cpu` uses `#![feature]` (E0554 on stable), so every Android build, like every ARM build, must use the pinned nightly (`NIGHTLY` in the justfile), with `rustup target add aarch64-linux-android x86_64-linux-android --toolchain <NIGHTLY>`.
- Status: pitfall, not a bug.
