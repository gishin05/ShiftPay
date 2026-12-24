-keep class com.shiftpay.app.ShiftPayNative { *; }
-keep class com.shiftpay.app.ShiftPayJsBridge { *; }
-keep class com.shiftpay.app.ShiftTrackingService { *; }
-keep class com.shiftpay.app.ShiftBootReceiver { *; }
-keep class com.shiftpay.app.AppUpdateManager { *; }
-keep class com.shiftpay.app.ExcelExportManager { *; }
-keepclassmembers class * {
    @android.webkit.JavascriptInterface <methods>;
}
