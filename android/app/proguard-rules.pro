-keep class com.shiftpay.app.ShiftPayNative { *; }
-keep class com.shiftpay.app.ShiftPayJsBridge { *; }
-keep class com.shiftpay.app.ShiftTrackingService { *; }
-keep class com.shiftpay.app.ShiftBootReceiver { *; }
-keepclassmembers class * {
    @android.webkit.JavascriptInterface <methods>;
}
