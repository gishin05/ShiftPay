-keep class com.shiftpay.app.ShiftPayNative { *; }
-keep class com.shiftpay.app.ShiftPayJsBridge { *; }
-keepclassmembers class * {
    @android.webkit.JavascriptInterface <methods>;
}
