#!/usr/bin/env bash
# Builds the hodow Android app (the hodow binary for the ABI of the device, packed into the APK as libhodow_exec.so, plus the NativeActivity of hodow_android), installs it, starts it and follows its log.
#   scripts/android_run.sh            the connected device (adb); when none is connected, boots the AVD `zelazo` headless (needs /dev/kvm)
#   scripts/android_run.sh --emulator always the emulator (leave it with `adb emu kill`)
#   scripts/android_run.sh --detach   start, save a screenshot to tmp/screens/android.png and return
#   scripts/android_run.sh --build    only build the APK, no device needed (ABI from $HODOW_ANDROID_ABI, default arm64-v8a)
# Only the ABI of the device is built. ANDROID_SERIAL picks one of several devices. Logs: tmp/logs/android/ (logcat.txt points at the newest).
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT=$PWD
NIGHTLY=$(sed -n 's/^NIGHTLY := "\(.*\)"/\1/p' justfile)
PACKAGE=io.github.qarmin.hodow
API=26
EXEC_FEATURES=cpu_suite,serve,gpu,render,cts_opengles
LOGS=$ROOT/tmp/logs/android
mkdir -p "${LOGS}" "$ROOT/tmp/screens"

NDK="$(ls -d "${ANDROID_HOME:?ANDROID_HOME is not set}"/ndk/*/ 2>/dev/null | sort -V | tail -1)"
NDK="${NDK%/}"
[[ -f "${NDK}/source.properties" ]] || { echo "no NDK under ${ANDROID_HOME}/ndk" >&2; exit 1; }
export ANDROID_NDK_HOME="${NDK}" ANDROID_SDK_ROOT="${ANDROID_HOME}"
CLANG_DIR=${NDK}/toolchains/llvm/prebuilt/linux-x86_64/bin

BUILD_ONLY=0 DETACH=0 EMULATOR=0
for arg in "$@"; do
    case "${arg}" in
        --build) BUILD_ONLY=1 ;;
        --detach) DETACH=1 ;;
        --emulator) EMULATOR=1 ;;
        *) echo "unknown argument ${arg}" >&2; exit 2 ;;
    esac
done

if (( ! BUILD_ONLY )); then
    connected() { [[ -n "$(adb devices | awk 'NR > 1 && $2 == "device"')" ]]; }
    if (( EMULATOR )) || ! connected; then
        if ! adb devices | grep -q '^emulator-.*device$'; then
            echo "booting the emulator" >&2
            setsid nohup "${ANDROID_HOME}/emulator/emulator" -avd zelazo -no-window -no-audio -no-snapshot -gpu swiftshader_indirect \
                > "${LOGS}/emulator.log" 2>&1 &
            adb wait-for-device
        fi
    fi
    until [[ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" == 1 ]]; do sleep 3; done
    ABI=$(adb shell getprop ro.product.cpu.abi | tr -d '\r')
else
    ABI=${HODOW_ANDROID_ABI:-arm64-v8a}
fi

case "${ABI}" in
    arm64-v8a) TARGET=aarch64-linux-android ;;
    armeabi-v7a) TARGET=armv7-linux-androideabi; CLANG_TRIPLE=armv7a-linux-androideabi ;;
    x86_64) TARGET=x86_64-linux-android ;;
    x86) TARGET=i686-linux-android ;;
    *) echo "unknown ABI ${ABI}" >&2; exit 1 ;;
esac
CLANG_TRIPLE=${CLANG_TRIPLE:-${TARGET}}
LINKER_VAR=CARGO_TARGET_$(echo "${TARGET}" | tr 'a-z-' 'A-Z_')_LINKER

echo "building hodow for ${TARGET}" >&2
env "${LINKER_VAR}=${CLANG_DIR}/${CLANG_TRIPLE}${API}-clang" \
    cargo "+${NIGHTLY}" build -p hodow --target "${TARGET}" --profile fast_release --no-default-features --features "${EXEC_FEATURES}"
mkdir -p "hodow_android/runtime_libs/${ABI}"
cp "target/${TARGET}/fast_release/hodow" "hodow_android/runtime_libs/${ABI}/libhodow_exec.so"

KEYSTORE=$ROOT/hodow_android/tmp/hodow.keystore
if [[ ! -f "${KEYSTORE}" ]]; then
    mkdir -p "$(dirname "${KEYSTORE}")"
    keytool -genkeypair -keystore "${KEYSTORE}" -storepass android -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 \
        -validity 10000 -dname "CN=hodow test build" >&2
fi
echo "building the APK" >&2
cargo "+${NIGHTLY}" apk build -p hodow_android --lib --target "${TARGET}"
APK=$ROOT/target/debug/apk/hodow_android.apk
ls -lh "${APK}" >&2
(( BUILD_ONLY )) && exit 0

adb install -r "${APK}" || { adb uninstall "${PACKAGE}" >/dev/null; adb install "${APK}"; }
adb logcat -c
adb shell am start -n "${PACKAGE}/android.app.NativeActivity" >&2
if (( DETACH )); then
    sleep 10
    adb exec-out screencap -p > "$ROOT/tmp/screens/android.png"
    adb logcat -d > "${LOGS}/detached.log" || true
    grep -E "hodow|RustStdoutStderr|panic|FATAL" "${LOGS}/detached.log" | tail -30 || true
    echo "screenshot: tmp/screens/android.png, full log: tmp/logs/android/detached.log"
    exit 0
fi
APP_PID=""
for _ in $(seq 20); do
    APP_PID="$(adb shell pidof "${PACKAGE}" | tr -d '\r')" && [[ -n "${APP_PID}" ]] && break
    sleep 0.5
done
if [[ -z "${APP_PID}" ]]; then
    CRASH="${LOGS}/crash_$(date +%Y%m%d_%H%M%S).log"
    adb logcat -d -v threadtime > "${CRASH}"
    ln -sf "$(basename "${CRASH}")" "${LOGS}/logcat.txt"
    echo "the app did not start; the full log is in ${CRASH#"$ROOT"/}, the crash:" >&2
    grep -E -A40 "FATAL EXCEPTION|Fatal signal|panicked at" "${CRASH}" | head -80 >&2 || echo "(no crash found, see the log)" >&2
    exit 1
fi
LOGFILE="${LOGS}/run_$(date +%Y%m%d_%H%M%S).log"
ln -sf "$(basename "${LOGFILE}")" "${LOGS}/logcat.txt"
echo "following the log of pid ${APP_PID} (saved to ${LOGFILE#"$ROOT"/}, also as tmp/logs/android/logcat.txt), Ctrl+C to stop" >&2
trap 'adb shell am force-stop "${PACKAGE}"; echo "stopped ${PACKAGE}" >&2; exit 0' INT TERM
adb logcat -v time --pid="${APP_PID}" | tee "${LOGFILE}" | grep --line-buffered -E 'hodow|RustStdoutStderr| [WEF]/' | grep --line-buffered -v -E 'BLASTBufferQueue|graphicBufferId|mTimestamp='
