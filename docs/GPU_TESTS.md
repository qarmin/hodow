# GPU tests

OpenGL and Vulkan compute tests (`hodow_gpu`).

## GPU (OpenGL) testing

- Each test implements `GLTest` (`hodow_gpu/src/opengl/test_trait.rs`) in its own file under `opengl/tests/`, registered in `tests/mod.rs`. `es3_validation.rs` is the GLES-native half (`#version 300 es`/`310 es`, no `glGetTexImage`/`glGetBufferSubData`, bind a VAO, colours as `n/255.0`). Many other tests target a core profile: bind a non-zero VAO, look up uniform locations.
- `context.rs` creates a headless context; order with no `$DISPLAY`: Wayland compositor's `wl_display`, EGL device platform, default display. A Wayland-only driver (i.MX/Vivante) refuses the last two. `WAYLAND_DISPLAY`/`XDG_RUNTIME_DIR` are defaulted from `/run/user/<uid>` sockets that actually exist (`default_wayland_env`; copied into `hodow_cts` since it cannot depend on core). `just gpu` with a window needs a display; use `--no-window` headless.
- Call `drain_gl_errors()` before a test; the harness fails a test that leaves a pending GL error. `run_one_test` classifies passed / **not supported** / failed. A test whose `gl::Foo(` calls are not loaded is skipped before it runs (`generated_requirements.rs`, from `generate_gl_table.py`); the panic catch is a backstop. Never print "all passed" without the not-supported count. `[GL debug]` messages are capped per test (`MAX_DEBUG_MESSAGES_PER_TEST`).
- `opengl/FUNCTIONS_TABLE.md` is generated (`just gen-gl-table`) - rerun after touching `opengl/tests/`, don't hand-edit.
- Vulkan compute (`vulkan/mod.rs`): `ash` + `naga` (WGSL -> SPIR-V at run time). Missing loader/ICD is a clean skip (exit 0), distinct from an `init_error`.
