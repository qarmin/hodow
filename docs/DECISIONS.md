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

## Rendering benchmark (`hodow render`, crate `hodow_render`)

- **What it is for:** finding drivers that draw wrongly (black rectangles or points where vertices or texels should be, odd texture colours, a corrupted frame now and then) and timing the graphics pipeline on every reachable API. `hodow bench` stays compute only: a graphics pipeline needs a frame loop, a swapchain and a rasterizer reference, a different model.
- **Scenes are identifiable, not pretty:** every texel and vertex produces a unique predictable output, so a missing or wrongly coloured one is a pixel difference with a known origin. Procedural data only (sphere, torus, cube), no model files.
- **A CPU reference rasterizer of our own** (triangles, depth, textures, blending, MSAA, no C dependency); `zelazo`'s `vello_cpu` is 2D vector only.
- **Three verdict levels, assigned to a scene when it is designed:** exact (+-1 per channel: pixel-centre aligned geometry, nearest filtering, flat colours), approximate (the thresholds of zelazo decision 43: no pixel off by more than 64, under 0.1% by more than 24, under 1% by more than 4) and blob (the 3D scene: the largest connected area of differing pixels, not their count, because a broken frame is large black areas or stretched polygons while a healthy driver only differs at edges). The blob threshold is a constant overridable by a flag until measured on real devices. A failure saves the image, the reference and the difference map with counts, the blob size and the frame number.
- **Where a frame is read:** level A offscreen every frame; level B the swapchain image right before present (window or `VK_EXT_headless_surface`); level C (what the compositor shows: MediaProjection on Android, screen capture elsewhere) is not done, though it is the only one that catches a corruption `adb screencap` does not see (godot#125683).
- **Modes:** `verify` (each scene once), `bench` (CPU frame time to the fence, GPU time from timer queries when the driver has them, else "n/a"; median, p95, p99, max, stutter count; upload, draw, resolve and readback broken out; steps of triangles, resolution, objects and MSAA; verification sampled outside the timed region; offscreen by default, `--present` for a window) and `soak` (long run, deterministic animation by frame number so every frame has a known reference, every deviation logged with its frame number, optionally under background load, because the known corruption appears under heat and load).
- **Edge cases are scenes of their own** (godot#84783): an empty pass, clear only, MSAA resolve with nothing drawn, geometry outside the viewport, first use of a resource.
- **Each case runs in a worker process** like `burn` and `bench`: a driver crash or hang is the result (`Crashed`, `TimedOut`), not the end of the run. Results go through the same event protocol and the dashboard.
- **Shaders are WGSL translated by `naga`** (GLSL ES, SPIR-V, later HLSL), one source for every API so a difference comes from the driver; a native hand-written variant is added only for a scene that reproduces a known driver bug, to compare with the translated one.
- **APIs in order:** OpenGL and OpenGL ES (the headless EGL of `hodow_gpu`), Vulkan graphics, then Direct3D 11 and 12 once someone can run them on Windows, Direct3D 9 last (it exists on current Windows only through D3D9on12). Nothing is written for D3D before it can be run, and until then it is "Verify".
- **Vulkan graphics is plain `ash` + naga, no CTS:** the render pass, a pipeline per draw state and SPIR-V from the shared WGSL are small, so it ships in the Android build too; the 1 GB Vulkan CTS stays out of it. Clip Y is made "up" with a negative-height viewport (core since 1.1) and depth is remapped in the `vs_vulkan` entry point rather than by naga flags, so what is tested is the driver and not a hidden coordinate adjustment.
- **Android renders offscreen only at first:** a worker is a separate process with no Activity, so it has no window. Level B there needs the worker inside the app process (a thread with the `ANativeWindow`, plus a watchdog because a driver crash then takes the app down).
- **zelazo is a subject, not a dependency:** its wgpu and glow renderers draw the same scenes, to show what driver bugs do to a real UI; the comparison rules and `data_storer` are shared in spirit. `hodow` does not depend on `zelazo` (wgpu, winit and parley are too heavy for a binary that must stay thin); a general part, such as the reference rasterizer, may move to `zelazo` later as a crate of its own.
