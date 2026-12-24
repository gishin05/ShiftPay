use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use shiftpay_application::AppService;
use shiftpay_data::database::SqliteDatabase;
use shiftpay_data::sqlite_repos::SqliteRepositorySuite;
use shiftpay_ipc::{IpcRequest, IpcResponse};

struct SqliteAppRuntime {
    repos: SqliteRepositorySuite,
}

static RUNTIME: OnceLock<Mutex<SqliteAppRuntime>> = OnceLock::new();

#[cfg(target_os = "android")]
fn init_logger() {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("ShiftPayRust"),
    );
}

#[cfg(not(target_os = "android"))]
fn init_logger() {}

fn error_json(message: impl Into<String>) -> String {
    serde_json::to_string(&IpcResponse::Error {
        message: message.into(),
    })
    .unwrap_or_else(|_| r#"{"status":"Error","data":{"message":"Serialization error"}}"#.to_string())
}

#[no_mangle]
pub extern "system" fn Java_com_shiftpay_app_ShiftPayNative_nativeInit(
    mut env: JNIEnv,
    _class: JClass,
    files_dir: JString,
) -> jboolean {
    init_logger();

    let dir_str: String = match env.get_string(&files_dir) {
        Ok(s) => s.into(),
        Err(e) => {
            log::error!("Failed to read files_dir JString: {e}");
            return JNI_FALSE;
        }
    };

    if RUNTIME.get().is_some() {
        return JNI_TRUE;
    }

    let db_path = PathBuf::from(dir_str).join("shiftpay.db");
    match SqliteDatabase::open_path(&db_path) {
        Ok(db) => {
            let repos = SqliteRepositorySuite::new(db);
            let _ = RUNTIME.set(Mutex::new(SqliteAppRuntime { repos }));
            log::info!("ShiftPay SQLite initialized at {}", db_path.display());
            JNI_TRUE
        }
        Err(e) => {
            log::error!("Failed to open ShiftPay SQLite DB: {e}");
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_shiftpay_app_ShiftPayNative_nativeDispatch(
    mut env: JNIEnv,
    _class: JClass,
    request_json: JString,
) -> jstring {
    let req_str: String = match env.get_string(&request_json) {
        Ok(s) => s.into(),
        Err(e) => {
            let err = error_json(format!("Invalid JNI request string: {e}"));
            return env
                .new_string(err)
                .map(|s| s.into_raw())
                .unwrap_or(std::ptr::null_mut());
        }
    };

    let response_json = match RUNTIME.get() {
        None => error_json("ShiftPay database runtime is not initialized"),
        Some(lock) => match lock.lock() {
            Err(_) => error_json("ShiftPay runtime lock poisoned"),
            Ok(guard) => match serde_json::from_str::<IpcRequest>(&req_str) {
                Ok(req) => {
                    let service = AppService::new(
                        &guard.repos,
                        &guard.repos,
                        &guard.repos,
                        &guard.repos,
                        &guard.repos,
                    );
                    let resp = service.dispatch(req);
                    serde_json::to_string(&resp)
                        .unwrap_or_else(|e| error_json(format!("Response serialization failed: {e}")))
                }
                Err(e) => error_json(format!("Malformed IPC request: {e}")),
            },
        },
    };

    match env.new_string(response_json) {
        Ok(jstr) => jstr.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}
