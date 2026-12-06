package com.shiftpay.app

import android.webkit.JavascriptInterface

object ShiftPayNative {
    init {
        System.loadLibrary("shiftpay_jni")
    }

    external fun nativeInit(filesDir: String): Boolean
    external fun nativeDispatch(requestJson: String): String
}

class ShiftPayJsBridge {
    @JavascriptInterface
    fun dispatch(requestJson: String): String {
        return ShiftPayNative.nativeDispatch(requestJson)
    }
}
