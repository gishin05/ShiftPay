use js_sys::{Date, Function, Reflect};
use serde::Deserialize;
use shiftpay_application::memory_repos::InMemoryRepositories;
use shiftpay_application::AppService;
use shiftpay_ipc::{IpcRequest, IpcResponse, ThemeDto};
use wasm_bindgen::prelude::*;

const LOCAL_STORAGE_KEY: &str = "shiftpay_preview_snapshot_v1";
const GITHUB_REPO_URL: &str = "https://github.com/gishin05/ShiftPay";
const GITHUB_RELEASES_URL: &str = "https://github.com/gishin05/ShiftPay/releases";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AppInfoDto {
    pub version_name: String,
    pub version_code: u64,
    pub developer: String,
    pub github_url: String,
    pub releases_url: String,
    pub is_android: bool,
}

impl Default for AppInfoDto {
    fn default() -> Self {
        Self {
            version_name: env!("CARGO_PKG_VERSION").to_string(),
            version_code: 6,
            developer: "Xezar".to_string(),
            github_url: GITHUB_REPO_URL.to_string(),
            releases_url: GITHUB_RELEASES_URL.to_string(),
            is_android: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AppUpdateStateDto {
    pub stage: String,
    pub current_version: String,
    pub latest_version: String,
    pub release_notes: String,
    pub release_url: String,
    pub apk_size_bytes: u64,
    pub download_progress: u32,
    pub message: String,
}

impl Default for AppUpdateStateDto {
    fn default() -> Self {
        let ver = env!("CARGO_PKG_VERSION").to_string();
        Self {
            stage: "idle".to_string(),
            current_version: ver.clone(),
            latest_version: ver,
            release_notes: String::new(),
            release_url: GITHUB_RELEASES_URL.to_string(),
            apk_size_bytes: 0,
            download_progress: 0,
            message: "Tap to check GitHub Releases for updates.".to_string(),
        }
    }
}

pub fn local_tz_offset_mins() -> i32 {
    // JS getTimezoneOffset() returns UTC - local in minutes (e.g. -480 for UTC+8).
    // Negate to get local - UTC (+480 for UTC+8).
    let d = Date::new_0();
    -(d.get_timezone_offset() as i32)
}

pub fn format_hms(total_secs: i64) -> String {
    let s = total_secs.max(0);
    let hrs = s / 3600;
    let mins = (s % 3600) / 60;
    let secs = s % 60;
    format!("{hrs:02}:{mins:02}:{secs:02}")
}

pub fn format_hours_mins(total_secs: i64) -> String {
    let s = total_secs.max(0);
    let hrs = s / 3600;
    let mins = (s % 3600) / 60;
    format!("{hrs}h {mins:02}m")
}

pub fn apply_theme_to_dom(theme: ThemeDto) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(doc) = window.document() else {
        return;
    };
    let Some(root) = doc.document_element() else {
        return;
    };

    let resolved = match theme {
        ThemeDto::Light => "light",
        ThemeDto::Dark => "dark",
        ThemeDto::System => {
            let prefers_dark = window
                .match_media("(prefers-color-scheme: dark)")
                .ok()
                .flatten()
                .map(|m| m.matches())
                .unwrap_or(false);
            if prefers_dark {
                "dark"
            } else {
                "light"
            }
        }
    };

    let _ = root.set_attribute("data-theme", resolved);
}

/// Dispatches an IPC request to the Android JNI bridge if present,
/// otherwise executes the exact same Rust `AppService` in WASM with `localStorage`.
pub fn dispatch_ipc(req: &IpcRequest) -> IpcResponse {
    let req_json = match serde_json::to_string(req) {
        Ok(j) => j,
        Err(e) => {
            return IpcResponse::Error {
                message: format!("Failed to serialize request: {e}"),
            }
        }
    };

    if let Some(resp_json) = try_android_bridge(&req_json) {
        return serde_json::from_str::<IpcResponse>(&resp_json).unwrap_or_else(|e| {
            IpcResponse::Error {
                message: format!("Invalid bridge response: {e}"),
            }
        });
    }

    dispatch_wasm_preview(req)
}

pub fn get_app_info() -> AppInfoDto {
    call_android_bridge_0("getAppInfo")
        .and_then(|json| serde_json::from_str::<AppInfoDto>(&json).ok())
        .unwrap_or_default()
}

pub fn get_update_state() -> AppUpdateStateDto {
    call_android_bridge_0("getUpdateState")
        .and_then(|json| serde_json::from_str::<AppUpdateStateDto>(&json).ok())
        .unwrap_or_default()
}

pub fn check_for_updates() -> AppUpdateStateDto {
    if let Some(json) = call_android_bridge_0("checkForUpdates") {
        if let Ok(parsed) = serde_json::from_str::<AppUpdateStateDto>(&json) {
            return parsed;
        }
    }
    let ver = env!("CARGO_PKG_VERSION").to_string();
    AppUpdateStateDto {
        stage: "up_to_date".to_string(),
        current_version: ver.clone(),
        latest_version: ver.clone(),
        release_notes: String::new(),
        release_url: GITHUB_RELEASES_URL.to_string(),
        apk_size_bytes: 0,
        download_progress: 0,
        message: format!("You're on the latest version (v{ver})."),
    }
}

pub fn download_and_install_update() -> AppUpdateStateDto {
    call_android_bridge_0("downloadAndInstallUpdate")
        .and_then(|json| serde_json::from_str::<AppUpdateStateDto>(&json).ok())
        .unwrap_or_default()
}

pub fn install_downloaded_update() -> AppUpdateStateDto {
    call_android_bridge_0("installUpdate")
        .and_then(|json| serde_json::from_str::<AppUpdateStateDto>(&json).ok())
        .unwrap_or_default()
}

pub fn open_external_url(url: &str) {
    if call_android_bridge_1("openExternalUrl", url).is_some() {
        return;
    }
    if let Some(window) = web_sys::window() {
        let _ = window.open_with_url_and_target(url, "_blank");
    }
}

fn call_android_bridge_0(method: &str) -> Option<String> {
    let window = web_sys::window()?;
    let bridge = Reflect::get(&window, &JsValue::from_str("ShiftPayBridge")).ok()?;
    if bridge.is_undefined() || bridge.is_null() {
        return None;
    }
    let fn_val = Reflect::get(&bridge, &JsValue::from_str(method)).ok()?;
    let func = fn_val.dyn_into::<Function>().ok()?;
    let res = func.call0(&bridge).ok()?;
    res.as_string()
}

pub fn save_excel_file(filename: &str, base64_content: &str) {
    if call_android_bridge_2("saveExcelFile", filename, base64_content).is_some() {
        return;
    }
    trigger_browser_download(filename, base64_content);
}

pub fn share_excel_file(filename: &str, base64_content: &str) {
    if call_android_bridge_2("shareExcelFile", filename, base64_content).is_some() {
        return;
    }
    trigger_browser_download(filename, base64_content);
}

fn call_android_bridge_2(method: &str, arg1: &str, arg2: &str) -> Option<()> {
    let window = web_sys::window()?;
    let bridge = Reflect::get(&window, &JsValue::from_str("ShiftPayBridge")).ok()?;
    if bridge.is_undefined() || bridge.is_null() {
        return None;
    }
    let fn_val = Reflect::get(&bridge, &JsValue::from_str(method)).ok()?;
    let func = fn_val.dyn_into::<Function>().ok()?;
    let _ = func
        .call2(&bridge, &JsValue::from_str(arg1), &JsValue::from_str(arg2))
        .ok()?;
    Some(())
}

fn trigger_browser_download(filename: &str, base64_content: &str) {
    let func = Function::new_with_args(
        "filename,b64",
        "var bin=atob(b64);var arr=new Uint8Array(bin.length);for(var i=0;i<bin.length;i++){arr[i]=bin.charCodeAt(i);}var blob=new Blob([arr],{type:'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'});var url=URL.createObjectURL(blob);var a=document.createElement('a');a.href=url;a.download=filename;document.body.appendChild(a);a.click();document.body.removeChild(a);setTimeout(function(){URL.revokeObjectURL(url);},1000);",
    );
    let _ = func.call2(
        &JsValue::NULL,
        &JsValue::from_str(filename),
        &JsValue::from_str(base64_content),
    );
}

fn call_android_bridge_1(method: &str, arg: &str) -> Option<()> {
    let window = web_sys::window()?;
    let bridge = Reflect::get(&window, &JsValue::from_str("ShiftPayBridge")).ok()?;
    if bridge.is_undefined() || bridge.is_null() {
        return None;
    }
    let fn_val = Reflect::get(&bridge, &JsValue::from_str(method)).ok()?;
    let func = fn_val.dyn_into::<Function>().ok()?;
    let _ = func.call1(&bridge, &JsValue::from_str(arg)).ok()?;
    Some(())
}

fn try_android_bridge(req_json: &str) -> Option<String> {
    let window = web_sys::window()?;
    let bridge = Reflect::get(&window, &JsValue::from_str("ShiftPayBridge")).ok()?;
    if bridge.is_undefined() || bridge.is_null() {
        return None;
    }
    let dispatch_fn = Reflect::get(&bridge, &JsValue::from_str("dispatch")).ok()?;
    let func = dispatch_fn.dyn_into::<Function>().ok()?;
    let res = func
        .call1(&bridge, &JsValue::from_str(req_json))
        .ok()?;
    res.as_string()
}

fn dispatch_wasm_preview(req: &IpcRequest) -> IpcResponse {
    let storage = web_sys::window().and_then(|w| w.local_storage().ok().flatten());
    let repos = match storage
        .as_ref()
        .and_then(|s| s.get_item(LOCAL_STORAGE_KEY).ok().flatten())
    {
        Some(json) => InMemoryRepositories::from_json(&json),
        None => InMemoryRepositories::new(),
    };

    let service = AppService::new(&repos, &repos, &repos, &repos, &repos);
    let resp = service.dispatch(req.clone());

    if let Some(storage) = storage {
        let _ = storage.set_item(LOCAL_STORAGE_KEY, &repos.to_json());
    }

    resp
}
