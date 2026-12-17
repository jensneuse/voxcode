use voxcode::parakeet;

#[test]
fn find_model_dir_in_bundled_resources_subdirectory() {
    // Tauri bundles "resources/models/**/*" at <resource_dir>/resources/models/...
    let tmp = tempfile::tempdir().unwrap();
    let model_dir = tmp.path().join("resources/models/parakeet-tdt-0.6b-v2");
    std::fs::create_dir_all(&model_dir).unwrap();
    for name in [
        "encoder-model.onnx",
        "encoder-model.onnx.data",
        "decoder_joint-model.onnx",
        "nemo128.onnx",
        "vocab.txt",
    ] {
        std::fs::write(model_dir.join(name), "fake").unwrap();
    }

    let result = parakeet::find_model_dir(Some(tmp.path())).unwrap();
    assert_eq!(result, model_dir);
}
