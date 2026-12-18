# Decisions

## Goals

- Find unstable or incorrect hardware and drivers by running computation and checking the result bit-exactly: CPU SIMD, OpenGL, Vulkan compute, whole processing flows, network, stress (`burn`) and benchmarks.
- A Rust rewrite of the Khronos conformance suites (`hodow cts`) with the same case names as upstream.

## Design

- **Android is a target only as an app that wraps the normal binary** (`hodow_android`): the dashboard already is the UI and every worker re-executes `current_exe()`, so the APK carries the `hodow` binary as `libhodow_exec.so` and a WebView instead of a second native UI. The cost is an executable inside the APK; the gain is that no hodow code needs to know it runs on Android.

- Every CPU result is compared with a value captured on real hardware, every flow against a scalar reference, every network byte is regenerated and compared on the receiving side: a test never trusts the device under test to judge itself.
- A crash or hang during `burn` is a result and not the end of the run, because the machine under test is suspected to be unstable.
- Vulkan is pure Rust (`ash` plus `naga`), no C SDK is required.
- Builds are split by capability (`no_vulkan`, `no_gpu`, CPU only) because the full build with the conformance suites is about 1.7 GB and some platforms cannot link Vulkan (armv7) or have no EGL (macOS). Only the published variants are listed in the README; the rest is built locally (`docs/BUILDING.md`).
- The conformance suites live in the separate workspace `hodow_cts/` (crates `base`, `vk_a` to `vk_d`, `vk_main`), split to keep compile time and memory within limits; workspace wide checks run out of memory, so check one package at a time (see `CLAUDE.md`).
- The dashboard is served by the binary itself (`hodow` or `hodow serve`).
