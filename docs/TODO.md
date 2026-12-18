# TODO

## Lints to fix gradually

These clippy lints are set to `allow` in `Cargo.toml` because they fire in code that predates the lint set. Fix the sites, then delete the line from the list (counts are from the time of adoption).

- `needless_raw_strings`: 37595 sites
- `undocumented_unsafe_blocks`: 13814 sites
- `indexing_slicing`: 11942 sites
- `borrow_as_ptr`: 2327 sites
- `wildcard_imports`: 2214 sites
- `semicolon_if_nothing_returned`: 1249 sites
- `use_self`: 1126 sites
- `allow_attributes`: 817 sites
- `format_push_string`: 705 sites
- `unnecessary_wraps`: 485 sites
- `doc_markdown`: 335 sites
- `float_cmp`: 323 sites
- `cast_ptr_alignment`: 306 sites
- `match_same_arms`: 224 sites
- `ptr_as_ptr`: 214 sites
- `trivially_copy_pass_by_ref`: 200 sites
- `if_not_else`: 186 sites
- `useless_let_if_seq`: 165 sites
- `print_stdout`: 134 sites
- `unused_self`: 126 sites
- `redundant_closure_for_method_calls`: 108 sites
- `many_single_char_names`: 105 sites
- `unwrap_used`: 102 sites
- `manual_midpoint`: 96 sites
- `explicit_iter_loop`: 87 sites
- `elidable_lifetime_names`: 84 sites
- `bool_to_int_with_if`: 81 sites
- `unnecessary_literal_bound`: 79 sites
- `enum_glob_use`: 76 sites
- `collection_is_never_read`: 73 sites
- `manual_assert_eq`: 70 sites
- `string_slice`: 57 sites
- `branches_sharing_code`: 56 sites
- `single_match_else`: 51 sites
- `print_stderr`: 50 sites
- `ref_as_ptr`: 42 sites
- `needless_pass_by_value`: 38 sites
- `needless_pass_by_ref_mut`: 37 sites
- `map_unwrap_or`: 37 sites
- `range_plus_one`: 36 sites
- `tuple_array_conversions`: 27 sites
- `unimplemented`: 24 sites
- `redundant_clone`: 22 sites
- `format_collect`: 21 sites
- `nonminimal_bool`: 21 sites
- `decimal_bitwise_operands`: 18 sites
- `incompatible_msrv`: 18 sites
- `used_underscore_binding`: 17 sites
- `while_float`: 16 sites
- `verbose_bit_mask`: 14 sites
- `comparison_chain`: 12 sites
- `manual_ilog2`: 11 sites
- `overly_complex_bool_expr`: 10 sites
- `unnested_or_patterns`: 9 sites
- `manual_let_else`: 9 sites
- `needless_continue`: 9 sites
- `manual_is_multiple_of`: 9 sites
- `needless_raw_string_hashes`: 8 sites
- `unused_result_ok`: 7 sites
- `ptr_cast_constness`: 7 sites
- `lossy_float_literal`: 6 sites
- `match_wildcard_for_single_variants`: 6 sites
- `derive_partial_eq_without_eq`: 6 sites
- `equatable_if_let`: 5 sites
- `imprecise_flops`: 5 sites
- `ref_option`: 5 sites
- `ignored_unit_patterns`: 5 sites
- `literal_string_with_formatting_args`: 5 sites
- `as_ptr_cast_mut`: 4 sites
- `suspicious_operation_groupings`: 4 sites
- `unnecessary_box_returns`: 4 sites
- `needless_collect`: 3 sites
- `set_contains_or_insert`: 3 sites
- `redundant_else`: 3 sites
- `large_types_passed_by_value`: 3 sites
- `checked_conversions`: 3 sites
- `needless_for_each`: 3 sites

## Code comments

Open `TODO` / `FIXME` comments in the sources (resolve them, then remove the comment).

- `hodow_cts/src/gles31/functional/negative_ssbo_block_tests.rs:92` returning an empty string, so only those two are here.
- `hodow_cts/src/vkt/tests/api/feature_info_tests.rs:3599` Is this really correct? It looks like it should be checking the different compressed features
- `hodow_cts/src/vkt/tests/api/feature_info_tests.rs:3681` Do we allow non-buffer flags in the bufferFeatures?

## Python lints to fix gradually

These ruff rules are in the `ignore` list of `pyproject.toml` because they fire in code that predates the rule set. Fix the sites, then delete the line from the list (counts are from the time of adoption).

- `ANN001` (unannotated-parameter): 2650 sites
- `E501` (line-too-long): 2212 sites
- `ANN201` (missing-return-annotation-for-public-function): 1301 sites
- `PLR2004` (magic-value-comparison): 403 sites
- `FBT003` (boolean-positional-value-in-call): 398 sites
- `UP031` (printf-string-formatting): 371 sites
- `EXE001` (non-executable-file-with-shebang): 255 sites
- `CPY001` (missing-copyright-notice): 252 sites
- `C901` (complex-structure): 188 sites
- `PERF401` (manual-list-comprehension): 170 sites
- `FBT001` (boolean-annotated-positional-parameter): 162 sites
- `ANN202` (missing-return-annotation-for-private-function): 135 sites
- `PLR0912` (too-many-branches): 127 sites
- `PLR0913` (too-many-parameters): 125 sites
- `PLR0917` (too-many-positional-parameters): 125 sites
- `TRY003` (raise-exception-with-message): 117 sites
- `RUF005` (collection-literal-concatenation): 114 sites
- `S101` (assert): 94 sites
- `S105` (hardcoded-password-string): 90 sites
- `ISC004` (implicit-string-concatenation-in-collection-literal): 83 sites
- `PLR0915` (too-many-statements): 80 sites
- `ANN204` (missing-return-annotation-for-special-method): 75 sites
- `EM102` (f-string-in-exception): 68 sites
- `E731` (lambda-assignment): 55 sites
- `EM101` (string-literal-in-exception): 51 sites
- `FBT002` (boolean-positional-parameter-default): 43 sites
- `B023` (function-uses-loop-variable): 42 sites
- `PLW2901` (redefined-for-or-with-target): 40 sites
- `ARG001` (unused-function-parameter): 36 sites
- `B007` (unused-loop-control-variable): 35 sites
- `PTH123` (builtin-open): 33 sites
- `N806` (non-lowercase-variable-in-function): 33 sites
- `C408` (unnecessary-collection-call): 33 sites
- `S603` (subprocess-without-shell-equals-true): 31 sites
- `PLR1714` (repeated-equality-comparison): 22 sites
- `PLR0911` (too-many-return-statements): 20 sites
- `S324` (hashlib-insecure-hash-function): 19 sites
- `S607` (start-process-with-partial-path): 18 sites
- `E741` (ambiguous-variable-name): 17 sites
- `SIM115` (open-file-without-context-manager): 17 sites
- `RUF059` (unused-unpacked-variable): 17 sites
- `PLC0415` (import-outside-top-level): 16 sites
- `N816` (mixed-case-variable-in-global-scope): 16 sites
- `PLW1510` (subprocess-run-without-check): 16 sites
- `SIM102` (collapsible-if): 15 sites
- `F841` (unused-variable): 14 sites
- `B905` (zip-without-explicit-strict): 14 sites
- `RET504` (unnecessary-assign): 13 sites
- `BLE001` (catch-exception-or-base-exception): 11 sites
- `PLW0603` (global-statement): 11 sites
- `ANN002` (unannotated-args): 11 sites
- `SIM108` (if-else-assignment-to-same-variable): 9 sites
- `INP001` (implicit-namespace-package): 9 sites
- `PLW3301` (nested-min-max): 9 sites
- `PTH118` (os-path-join): 7 sites
- `PT018` (pytest-composite-assertion): 6 sites
- `C416` (unnecessary-comprehension): 6 sites
- `FLY002` (unnecessary-str-join): 6 sites
- `ERA001` (commented-out-code): 5 sites
- `PTH120` (os-path-dirname): 5 sites
- `S314` (suspicious-xml-element-tree-usage): 5 sites
- `RUF015` (unnecessary-iterable-allocation-for-first-element): 5 sites
- `S307` (eval): 4 sites
- `N818` (exception-class-without-error-suffix): 4 sites
- `PTH207` (glob): 4 sites
- `N802` (non-lowercase-function-name): 4 sites
- `PTH103` (os-makedirs): 4 sites
- `PTH110` (os-path-exists): 4 sites
- `TRY300` (try-consider-else): 4 sites
- `ARG005` (unused-lambda-parameter): 4 sites
- `RUF034` (if-expr-with-identical-branches): 3 sites
- `TRY301` (raise-within-try): 3 sites
- `A001` (builtin-variable-shadowing): 2 sites
- `PLC0206` (dict-index-missing-items): 2 sites
- `SIM223` (expr-and-false): 2 sites
- `ANN205` (missing-return-annotation-for-static-method): 2 sites
- `E402` (module-import-not-at-top-of-file): 2 sites
- `PIE810` (multiple-starts-ends-with): 2 sites
- `PTH107` (os-remove): 2 sites
- `PTH105` (os-replace): 2 sites
- `B904` (raise-without-from-inside-except): 2 sites
- `SIM105` (suppressible-exception): 2 sites
- `S110` (try-except-pass): 2 sites
- `ANN003` (unannotated-kwargs): 2 sites
- `C401` (unnecessary-generator-set): 2 sites
- `RUF100` (unused-suppression-comment): 2 sites
- `SIM109` (compare-with-tuple): 1 sites
- `FURB122` (for-loop-writes): 1 sites
- `SIM401` (if-else-block-instead-of-dict-get): 1 sites
- `PERF102` (incorrect-dict-iterator): 1 sites
- `SIM113` (manual-loop-counter): 1 sites
- `RUF012` (mutable-class-default): 1 sites
- `SIM103` (needless-bool): 1 sites
- `SLOT000` (no-slots-in-str-subclass): 1 sites
- `PTH109` (os-getcwd): 1 sites
- `PTH100` (os-path-abspath): 1 sites
- `PT028` (pytest-parameter-with-default-value): 1 sites
- `FURB171` (single-item-membership-test): 1 sites
- `FURB192` (sorted-min-max): 1 sites
- `S301` (suspicious-pickle-usage): 1 sites
- `S310` (suspicious-url-open-usage): 1 sites
- `PLR1722` (sys-exit-alias): 1 sites
- `S112` (try-except-continue): 1 sites
- `PLC3002` (unnecessary-direct-lambda-call): 1 sites
- `ARG002` (unused-method-parameter): 1 sites
- `B018` (useless-expression): 1 sites

## Python type checking

- `uv run pyrefly check` reports 847 errors (count at adoption of pyrefly); fix them and keep it at zero.

## Android (hodow_android)

Verify (only run in the x86_64 emulator, never on a phone):
- 15 of the 66 OpenGL ES 3.0 tests that run (`ES30_Draw`, `ES30_Blend`, `ES30_Texture`, `GL30_FBO`, ...) read black pixels in the emulator, while every `hodow render` scene draws correctly there into a framebuffer object and into the context's own 512 px pbuffer (`--api gl` and `--api gl-default`): the EGL config is fine, so find what those tests do differently (their shaders, framebuffer setup or state) and whether a phone shows it too.
- Executing `libhodow_exec.so` from `nativeLibraryDir` (extractNativeLibs) on a phone with a newer SELinux policy; `/proc` and `/sys` readers (`info`, burn sensors) are restricted for apps.
- `armeabi-v7a` and `arm64-v8a` builds (only compiled/checked, never installed).

Missing:
- A foreground service and wake lock so a long burn or bench survives the screen going off.
- `hodow test vulkan` and the Vulkan CTS in the Android build (heavy; deferred). The OpenGL ES CTS is in (`just android-cts`). `hodow render --api vulkan` is in.
- An app icon (`res/mipmap-*`) and a `Dialog` WebView that handles inset/keyboard.

## Rendering benchmark (`hodow render`)

Order: Windows: Direct3D 11 and 12, then 9 (the core, the OpenGL ES and Vulkan backends and the `verify`, `bench` and `soak` modes exist). Details in `DECISIONS.md`.

- Run `hodow render` (`gl` and `vulkan`) on a phone; it runs in the emulator.
- Vulkan backend: swapchain readback (level B) needs a surface; textures and vertex data sit in host-visible memory (no staging to device-local), so upload cost is not what a game pays; the GPU time comes from timestamp queries that were only read from lavapipe.
- More scenes: texture formats and filtering, mipmaps, depth functions, stencil, every blend factor, MSAA, scissor, the empty-pass and resolve cases of godot#84783.

- Texture formats: RGBA8, BGRA, RGB565, R, RG, f16, f32, sRGB, and the compressed ones (ETC2, BC, ASTC) where the driver has them; times filtering, wrapping, mip levels, 2D, array, 3D and cube.
- Pipeline state: depth functions and writes, stencil, every blend factor and equation, MSAA 1/4/8, scissor, draw order, transparency.
- Verify: Direct3D 11, 12 and 9; the swapchain readback (level B) on every API; level C (compositor capture).
- Verify: GPU frame times from `EXT_disjoint_timer_query` (`hodow_render/src/gl/timer.rs`) were never read from a driver that is known to support it correctly (llvmpipe reports it); the dashboard card and the pictures were not looked at in a browser; `bench` and `soak` on a phone (they run in the x86_64 emulator, which has no GPU timer queries).
- Missing: the soak draws one still frame, so a corruption that depends on the picture changing is not covered (an animated soak needs a reference per frame); a worker inside the Android app process for level B; the `zelazo` renderers as a backend.
