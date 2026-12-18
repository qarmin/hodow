import android.app.Activity;
import android.app.Dialog;
import android.view.KeyEvent;
import android.content.DialogInterface;
import android.util.Log;
import android.view.ViewGroup;
import android.webkit.ConsoleMessage;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

public class HodowWebView {
    private static final String TAG = "hodow";
    private static WebView sWebView;
    private static Dialog sDialog;

    public static void show(final Activity activity, final String url) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                if (sWebView == null) {
                    sWebView = new WebView(activity);
                    WebSettings settings = sWebView.getSettings();
                    settings.setJavaScriptEnabled(true);
                    settings.setDomStorageEnabled(true);
                    sWebView.setWebViewClient(new WebViewClient() {
                        @Override
                        public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
                            Log.e(TAG, "web error " + error.getErrorCode() + " " + error.getDescription() + " for " + request.getUrl());
                        }
                    });
                    sWebView.setWebChromeClient(new WebChromeClient() {
                        @Override
                        public boolean onConsoleMessage(ConsoleMessage message) {
                            Log.i(TAG, "web console: " + message.message() + " (" + message.sourceId() + ":" + message.lineNumber() + ")");
                            return true;
                        }
                    });
                    // NativeActivity hands the window surface to native code, so views in its own content view are never drawn: a dialog has a window of its own.
                    sDialog = new Dialog(activity, android.R.style.Theme_Black_NoTitleBar_Fullscreen);
                    sDialog.setContentView(sWebView, new ViewGroup.LayoutParams(
                            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
                    sDialog.setOnKeyListener(new DialogInterface.OnKeyListener() {
                        @Override
                        public boolean onKey(DialogInterface dialog, int keyCode, KeyEvent event) {
                            if (keyCode == KeyEvent.KEYCODE_BACK && event.getAction() == KeyEvent.ACTION_UP) {
                                if (sWebView.canGoBack()) {
                                    sWebView.goBack();
                                } else {
                                    activity.moveTaskToBack(true);
                                }
                            }
                            return keyCode == KeyEvent.KEYCODE_BACK;
                        }
                    });
                    sDialog.show();
                }
                sWebView.loadUrl(url);
            }
        });
    }
}
