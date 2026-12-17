#![cfg(target_os = "macos")]

use voxcode::paste::copy_to_clipboard;

use std::sync::Mutex;

// Concurrent access to the system pasteboard crashes, so the tests hold this lock.
static PASTEBOARD_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn copy_to_clipboard_and_read_back() {
    let _pasteboard = PASTEBOARD_LOCK.lock().unwrap();
    let text = "voxcode_clipboard_test_marker_42";
    copy_to_clipboard(text).expect("copy_to_clipboard should succeed");

    let mut clipboard = arboard::Clipboard::new().expect("open clipboard");
    let result = clipboard.get_text().expect("read clipboard");
    assert_eq!(result, text);
}

#[test]
fn copy_to_clipboard_unicode() {
    let _pasteboard = PASTEBOARD_LOCK.lock().unwrap();
    let text = "Ünîcödé test voxcode";
    copy_to_clipboard(text).expect("copy_to_clipboard should succeed");

    let mut clipboard = arboard::Clipboard::new().expect("open clipboard");
    let result = clipboard.get_text().expect("read clipboard");
    assert_eq!(result, text);
}

#[test]
fn copy_to_clipboard_multiline() {
    let _pasteboard = PASTEBOARD_LOCK.lock().unwrap();
    let text = "line one\nline two\nline three";
    copy_to_clipboard(text).expect("copy_to_clipboard should succeed");

    let mut clipboard = arboard::Clipboard::new().expect("open clipboard");
    let result = clipboard.get_text().expect("read clipboard");
    assert_eq!(result, text);
}

#[test]
fn copy_to_clipboard_empty_string() {
    let _pasteboard = PASTEBOARD_LOCK.lock().unwrap();
    copy_to_clipboard("").expect("copy_to_clipboard should succeed for empty string");
}
