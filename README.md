# ShiftPay

A playful, doodle-inspired, **100% offline-first** personal work-hour and earnings tracker built in **Pure Rust** for Android (`rusqlite` + Dioxus WebAssembly + Android `WebViewAssetLoader` + JNI).

## Current Milestone: Phases 1–3 Complete
- **Phase 1 (Project Foundation)**: Clean Architecture Cargo workspace (`domain`, `ipc`, `application`, `data`, `jni`, `ui`), `rust_decimal` monetary math, authoritative UTC timekeeping, SQLite `V001`–`V002` migrations, and Android host project.
- **Phase 2 (UI/UX Development)**: Doodle Design System ("Warm Sketchbook" Light & "Midnight Chalkboard" Dark themes), 6 original **Ticky** pocket-watch mascot SVG illustrations, custom SVG doodle icon library, Splash screen, 3-step Onboarding + initial profile setup, Dashboard, Shift Ledger, Pay Check slip & estimator, and Settings/Profile switcher.
- **Phase 3 (Timekeeping Engine)**: Live Clock In/Out with Regular/Overtime progress bar, live Break Timer (paid & unpaid breaks), overnight shift detection (`(+1d)` local date crossing), manual past-shift entry, attendance corrections with immutable historical rate snapshots, overlap prevention, mistaken clock-in cancellation, and a persistent **Android Notification Control Panel** (`ShiftTrackingService`) that keeps running if the app is swiped from Recent Apps.

## Project Structure
- `crates/shiftpay-domain` — Pure domain entities, `Decimal` earnings calculator, UTC duration engine, and repository traits.
- `crates/shiftpay-ipc` — Shared `serde` JSON IPC protocol & DTOs between Android JNI and Dioxus WASM UI.
- `crates/shiftpay-application` — `AppService` command dispatcher, audit logging, and `InMemoryRepositories` (used by tests and browser WASM preview).
- `crates/shiftpay-data` — Bundled SQLite (`rusqlite`), WAL mode, versioned migrations, and repository implementations.
- `crates/shiftpay-jni` — Android `cdylib` (`libshiftpay_jni.so`) exposing `nativeInit` and `nativeDispatch`.
- `crates/shiftpay-ui` — Dioxus 0.6 UI compiled to `wasm32-unknown-unknown`.
- `assets/mascots/` — Original SVG illustrations of Ticky (`ticky_splash.svg`, `ticky_track.svg`, `ticky_calc.svg`, `ticky_vault.svg`, `ticky_working.svg`, `ticky_break.svg`).
- `android/` — Thin Kotlin host (`MainActivity`, `ShiftPayBridge`) serving offline assets via `WebViewAssetLoader`.
- `docs/` — [Architecture](docs/ARCHITECTURE.md) and [Database](docs/DATABASE.md) documentation.

## Building & Testing
```bash
# Run Rust unit & SQLite integration tests
cargo test --workspace --exclude shiftpay-ui

# Run Clippy
cargo clippy --workspace --exclude shiftpay-ui -- -D warnings

# Build full Android debug APK (tests + WASM + NDK + Gradle)
./scripts/build-android.sh
```
