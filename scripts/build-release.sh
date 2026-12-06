#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="${GITHUB_REF_NAME:-v0.3.2}"
export JAVA_HOME="${JAVA_HOME:-/home/xezar/android-studio/jbr}"
export PATH="$JAVA_HOME/bin:$HOME/.cargo/bin:$PATH"
export ANDROID_HOME="${ANDROID_HOME:-/home/xezar/Android/Sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/28.2.13676358}"

echo "==> [1/6] Running Rust tests and Clippy..."
cargo test --workspace --exclude shiftpay-ui
cargo clippy --workspace --exclude shiftpay-ui -- -D warnings

echo "==> [2/6] Building Dioxus WebAssembly UI (release)..."
cargo build --release --target wasm32-unknown-unknown -p shiftpay-ui

mkdir -p "$ROOT_DIR/web/dist/pkg"
rm -rf "$ROOT_DIR/web/dist/pkg/"*
wasm-bindgen \
  --target web \
  --no-typescript \
  --out-dir "$ROOT_DIR/web/dist/pkg" \
  "$ROOT_DIR/target/wasm32-unknown-unknown/release/shiftpay_ui.wasm"

echo "==> [3/6] Staging offline WebView assets..."
ASSETS_DIR="$ROOT_DIR/android/app/src/main/assets"
rm -rf "$ASSETS_DIR"
mkdir -p "$ASSETS_DIR/styles" "$ASSETS_DIR/mascots" "$ASSETS_DIR/pkg"
cp "$ROOT_DIR/web/index.html" "$ASSETS_DIR/index.html"
cp -R "$ROOT_DIR/web/styles/." "$ASSETS_DIR/styles/"
cp -R "$ROOT_DIR/assets/mascots/." "$ASSETS_DIR/mascots/"
cp -R "$ROOT_DIR/web/dist/pkg/." "$ASSETS_DIR/pkg/"

echo "==> [4/6] Cross-compiling shiftpay-jni for Android (arm64-v8a, x86_64)..."
cargo ndk \
  -t arm64-v8a \
  -t x86_64 \
  -o "$ROOT_DIR/android/app/src/main/jniLibs" \
  build --release -p shiftpay-jni

echo "==> [5/6] Building signed Android release APK..."
cd "$ROOT_DIR/android"
./gradlew assembleRelease

mkdir -p "$ROOT_DIR/dist"
OUT_APK="$ROOT_DIR/dist/ShiftPay-${VERSION}-release.apk"
cp "$ROOT_DIR/android/app/build/outputs/apk/release/app-release.apk" "$OUT_APK"

echo "==> [6/6] Verifying APK signature..."
APKSIGNER="$(find "$ANDROID_HOME/build-tools" -name apksigner | sort -V | tail -n 1)"
"$APKSIGNER" verify --verbose "$OUT_APK"
ls -lh "$OUT_APK"
