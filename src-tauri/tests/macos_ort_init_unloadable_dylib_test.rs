#![cfg(target_os = "macos")]

use voxcode::ort_init;

#[test]
fn init_returns_error_instead_of_hanging_when_the_onnx_runtime_dylib_cannot_be_loaded() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir(tmp.path().join("resources")).unwrap();
    let dylib = tmp.path().join("resources/libonnxruntime.dylib");
    std::fs::write(&dylib, "not a mach-o file").unwrap();
    unsafe {
        std::env::remove_var("ORT_DYLIB_PATH");
        std::env::remove_var("SKIP_REAL_ORT_INIT");
    }
    let dlopen_error = unsafe { libloading::Library::new(&dylib) }.unwrap_err();
    let dlopen_reason = std::error::Error::source(&dlopen_error).unwrap().to_string();

    let err = ort_init::init(Some(tmp.path())).unwrap_err();

    assert_eq!(
        err.to_string(),
        format!(
            "ORT error: Failed to load ONNX Runtime from {}: {dlopen_reason}",
            dylib.display()
        )
    );
}
