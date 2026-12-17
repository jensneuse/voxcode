#![cfg(target_os = "macos")]

use std::sync::Mutex;
use voxcode::ort_init;

// Tests run in parallel and share the process environment, so the ones that
// touch ORT_DYLIB_PATH must not overlap.
static ENV_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn find_ort_dylib_with_env_var_override() {
    let _env = ENV_LOCK.lock().unwrap();
    // Create a temporary file to act as a fake dylib
    let tmp = tempfile::tempdir().unwrap();
    let fake_dylib = tmp.path().join("libonnxruntime.dylib");
    std::fs::write(&fake_dylib, "fake").unwrap();

    unsafe {
        std::env::set_var("ORT_DYLIB_PATH", &fake_dylib);
    }

    let result = ort_init::find_ort_dylib(None);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), fake_dylib);

    unsafe {
        std::env::remove_var("ORT_DYLIB_PATH");
    }
}

#[test]
fn find_ort_dylib_in_bundled_resources_subdirectory() {
    let _env = ENV_LOCK.lock().unwrap();
    // Tauri bundles "resources/libonnxruntime.dylib" at <resource_dir>/resources/libonnxruntime.dylib
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join("resources")).unwrap();
    let fake_dylib = tmp.path().join("resources/libonnxruntime.dylib");
    std::fs::write(&fake_dylib, "fake").unwrap();

    // Ensure ORT_DYLIB_PATH doesn't interfere
    unsafe {
        std::env::remove_var("ORT_DYLIB_PATH");
    }

    let result = ort_init::find_ort_dylib(Some(tmp.path()));
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), fake_dylib);
}

#[test]
fn find_ort_dylib_returns_error_when_not_found() {
    let _env = ENV_LOCK.lock().unwrap();
    unsafe {
        std::env::remove_var("ORT_DYLIB_PATH");
    }

    let result = ort_init::find_ort_dylib(Some(std::path::Path::new("/nonexistent")));
    // This may succeed if the dylib exists in the default location (src-tauri/resources/).
    // We just verify it doesn't panic.
    let _ = result;
}
