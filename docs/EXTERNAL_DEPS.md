# External dependencies

Problems in external projects whose fix would help hodow, and pitfalls whose workaround lives here. Nothing is reported upstream without asking first.

## winit 0.30 / android-activity 0.6.1

- What is wrong: depending on `winit` for an Android target without enabling one of its `android-native-activity` / `android-game-activity` features pulls in `android-activity` with neither backend, which fails with `compile_error!("Either game-activity or native-activity must be enabled")` followed by unresolved `PointerImpl`-style types. A plain executable (`hodow`) has no activity, so it cannot pick a backend.
- Minimal example: `cargo check -p hodow --target aarch64-linux-android --no-default-features --features cpu_suite,serve,gpu`.
- Workaround: the windowed OpenGL path (`hodow_gpu::opengl::gui`, `winit`, `glutin-winit`) is compiled out on Android; only the headless EGL context is used there.
- Status: pitfall, not a bug.

## Rust stable vs `hodow_cpu` on Android

- What is wrong: `hodow_cpu` uses `#![feature]` (E0554 on stable), so every Android build, like every ARM build, must use the pinned nightly (`NIGHTLY` in the justfile), with `rustup target add aarch64-linux-android x86_64-linux-android --toolchain <NIGHTLY>`.
- Status: pitfall, not a bug.
