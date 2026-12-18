# === run-android ==========================================================================
# The Android app (hodow_android): the dashboard in a WebView over the bundled `hodow serve`. Needs ANDROID_HOME (SDK + NDK), cargo-apk and the Android targets on the pinned nightly.

# Build, install and start the app on the connected phone (or in the headless emulator when none is connected), then follow its log; Ctrl+C stops it. `--emulator` forces the emulator.
[group('run-android')]
android *args:
    scripts/run_logged.sh android scripts/android_run.sh {{args}}

# The same, but starts the app and returns with a screenshot in tmp/screens/android.png
[group('run-android')]
androidd *args:
    scripts/run_logged.sh android scripts/android_run.sh --detach {{args}}

# Only build the APK (no device needed); ABI from $HODOW_ANDROID_ABI, default arm64-v8a
[group('run-android')]
android-build:
    scripts/run_logged.sh android-build scripts/android_run.sh --build

# OpenGL ES conformance cases (hodow cts) inside the running app; `just android-cts 'dEQP-GLES3.functional.*'`. Start the app first (`just androidd`). Vulkan CTS is not in the Android build.
[group('run-android')]
android-cts *args:
    scripts/run_logged.sh android-cts scripts/android_cts.sh {{args}}
