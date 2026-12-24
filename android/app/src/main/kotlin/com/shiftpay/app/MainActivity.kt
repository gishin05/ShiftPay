package com.shiftpay.app

import android.Manifest
import android.annotation.SuppressLint
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import androidx.webkit.WebViewAssetLoader
import androidx.webkit.WebViewClientCompat

class MainActivity : ComponentActivity() {
    private lateinit var webView: WebView

    private val requestNotificationPermission = registerForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) {
        ShiftTrackingService.sync(applicationContext)
    }

    private val saveExcelDocument = registerForActivityResult(
        ActivityResultContracts.CreateDocument(
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        )
    ) { uri ->
        ExcelExportManager.onDocumentPicked(applicationContext, uri)
    }

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        installSplashScreen()
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)

        val initialized = ShiftPayEngineClient.ensureInitialized(applicationContext)
        if (!initialized) {
            throw IllegalStateException("Failed to initialize ShiftPay SQLite native runtime")
        }

        val assetLoader = WebViewAssetLoader.Builder()
            .addPathHandler("/assets/", WebViewAssetLoader.AssetsPathHandler(this))
            .build()

        webView = WebView(this).apply {
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.allowFileAccess = false
            settings.allowContentAccess = false
            settings.cacheMode = WebSettings.LOAD_NO_CACHE
            settings.setSupportZoom(false)

            addJavascriptInterface(ShiftPayJsBridge(applicationContext), "ShiftPayBridge")

            webViewClient = object : WebViewClientCompat() {
                override fun shouldInterceptRequest(
                    view: WebView,
                    request: WebResourceRequest
                ): WebResourceResponse? {
                    return assetLoader.shouldInterceptRequest(request.url)
                }
            }
        }

        setContentView(webView)
        webView.loadUrl("https://appassets.androidplatform.net/assets/index.html")

        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                if (webView.canGoBack()) {
                    webView.goBack()
                } else {
                    isEnabled = false
                    onBackPressedDispatcher.onBackPressed()
                }
            }
        })

        ensureNotificationPermissionAndSync()
        ExcelExportManager.attach(this, saveExcelDocument)
    }

    override fun onResume() {
        super.onResume()
        ShiftSyncNotifier.setListener {
            webView.evaluateJavascript(
                "window.dispatchEvent(new Event('shiftpay-native-sync'));",
                null
            )
        }
        ShiftSyncNotifier.setUpdateListener {
            webView.evaluateJavascript(
                "window.dispatchEvent(new Event('shiftpay-update-sync'));",
                null
            )
        }
        ShiftTrackingService.sync(applicationContext)
        AppUpdateManager.onAppResumed(applicationContext)
    }

    override fun onPause() {
        ShiftSyncNotifier.setListener(null)
        ShiftSyncNotifier.setUpdateListener(null)
        super.onPause()
    }

    override fun onDestroy() {
        ShiftSyncNotifier.setListener(null)
        ShiftSyncNotifier.setUpdateListener(null)
        webView.destroy()
        super.onDestroy()
    }

    private fun ensureNotificationPermissionAndSync() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val granted = ContextCompat.checkSelfPermission(
                this,
                Manifest.permission.POST_NOTIFICATIONS
            ) == PackageManager.PERMISSION_GRANTED
            if (!granted) {
                requestNotificationPermission.launch(Manifest.permission.POST_NOTIFICATIONS)
                return
            }
        }
        ShiftTrackingService.sync(applicationContext)
    }
}
