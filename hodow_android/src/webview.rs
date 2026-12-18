use jni_high::android_bridge;

android_bridge! {
    dex = include_bytes!(concat!(env!("OUT_DIR"), "/classes.dex")),

    class WebView {
        java_name = "HodowWebView",

        static fn show(url: &str);
    }
}

pub fn show(url: &str) -> bool {
    match WebView::show(url) {
        Ok(()) => true,
        Err(e) => {
            log::error!("show the dashboard: {e:?}");
            false
        }
    }
}
