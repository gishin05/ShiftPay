# ShiftPay Architecture

ShiftPay follows **Clean Architecture** enforced at the Cargo crate boundary so business logic and monetary math are completely decoupled from UI widgets and SQLite storage.

## Crate Dependency Graph

```
shiftpay-ui (Dioxus WASM) ──▶ shiftpay-ipc ◀── shiftpay-jni (Android cdylib)
         │                                              │
         ▼ (browser preview fallback)                   ▼
shiftpay-application ◀─────────────────────────── shiftpay-data (SQLite)
         │                                              │
         └──────────────▶ shiftpay-domain ◀─────────────┘
```

## Key Architectural Invariants
1. **No Hardcoded Rates or Currencies**: `CurrencyConfig` and `WorkProfile` are user-configured during onboarding or profile creation.
2. **Authoritative Timekeeping**: Shift duration is computed exclusively from persisted `clock_in_utc`, `clock_out_utc`, and `shift_breaks` UTC timestamps (`ShiftRecord::compute_durations`). The UI's 1-second interval only re-queries `GetBootstrap` and never accumulates time locally.
3. **Immutable Historical Rate Snapshots**: At `clock_in`, `RateSnapshot` copies `hourly_rate`, `currency`, `regular_daily_hours`, and `overtime_multiplier` onto the `shifts` record so later edits to a `WorkProfile` never alter past earnings.
4. **Decimal Precision**: All monetary values use `rust_decimal::Decimal` with `MidpointAwayFromZero` half-up rounding to `currency.minor_units` and are stored as canonical strings in SQLite.
5. **Offline-First Host, Persistent Shift Notification & On-Demand Updater**: `MainActivity` serves bundled assets via `WebViewAssetLoader` (`https://appassets.androidplatform.net/assets/index.html`) with `allowFileAccess = false` and `usesCleartextTraffic = false`. All shifts, profiles, and monetary calculations stay 100% local in SQLite with zero background telemetry; `INTERNET` + `REQUEST_INSTALL_PACKAGES` + `FileProvider` are used strictly on demand when the user taps **Check for Updates** in Settings → About (`AppUpdateManager` queries GitHub Releases, verifies the downloaded APK's package name, and launches the system package installer). When clocked in, `ShiftTrackingService` (`foregroundServiceType="specialUse"`, `stopWithTask="false"`, `START_STICKY`) runs a live Notification Control Panel directly against `shiftpay-jni` (`ShiftPayEngineClient`) and survives task removal or device reboot (`ShiftBootReceiver`).
