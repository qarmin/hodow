//! Android app of hodow: starts the bundled `hodow` binary as `hodow serve` on loopback and shows its dashboard in a WebView.
#![cfg(target_os = "android")]

mod server;
mod webview;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use android_activity::{AndroidApp, MainEvent, PollEvent};
use jni_high::AndroidContext;

const LOG_TAG: &str = "hodow";
const POLL_INTERVAL: Duration = Duration::from_millis(200);

#[expect(
    clippy::no_mangle_with_rust_abi,
    reason = "android-activity looks the entry point up by name and calls it with the Rust ABI"
)]
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag(LOG_TAG),
    );
    log::info!("android_main: started");
    if let Err(e) = AndroidContext::init(app.clone()) {
        log::error!("android_main: no JNI context: {e:?}");
        return;
    }
    let data_dir = match jni_high::android::activity::app_dirs(&app) {
        Ok(dirs) => dirs.files_dir,
        Err(e) => {
            log::error!("android_main: no app directories: {e:?}");
            return;
        }
    };

    let mut server = match server::Server::start(&data_dir) {
        Ok(server) => server,
        Err(e) => {
            log::error!("android_main: cannot start hodow serve: {e}");
            return;
        }
    };
    let ready = Arc::new(AtomicBool::new(false));
    server::wait_until_ready(Arc::clone(&ready));

    let mut shown = false;
    let mut quit = false;
    while !quit {
        app.poll_events(Some(POLL_INTERVAL), |event| {
            if let PollEvent::Main(MainEvent::Destroy) = event {
                quit = true;
            }
        });
        if !shown && ready.load(Ordering::Acquire) {
            shown = webview::show(&server::dashboard_url());
        }
        if let Some(status) = server.exited() {
            log::error!("android_main: hodow serve exited: {status}");
            quit = true;
        }
    }
    server.stop();
    log::info!("android_main: finished");
}
