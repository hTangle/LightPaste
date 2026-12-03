#![cfg(feature = "desktop")]
use lightpaste_lib::{
    desktop::clipboard::{ClipboardSource, SystemClipboard},
    model::CaptureInput,
};
// Explicit opt-in: runner must preserve/restore the system clipboard first.
#[test]
#[ignore = "writes system clipboard; run through scripts/test-macos-clipboard.swift"]
fn real_system_text_and_image_roundtrip() {
    let mut clipboard = SystemClipboard(arboard::Clipboard::new().unwrap());
    clipboard
        .0
        .set_text("LightPaste 实机剪贴板验证 😀".to_owned())
        .unwrap();
    match clipboard.read().unwrap().unwrap() {
        CaptureInput::Text(t) => assert_eq!(t, "LightPaste 实机剪贴板验证 😀"),
        _ => panic!("expected text"),
    }
    clipboard
        .0
        .set_image(arboard::ImageData {
            width: 2,
            height: 2,
            bytes: std::borrow::Cow::Owned(vec![
                255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
            ]),
        })
        .unwrap();
    match clipboard.read().unwrap().unwrap() {
        CaptureInput::Image(png) => {
            let image = image::load_from_memory(&png).unwrap();
            assert_eq!(image.width(), 2);
            assert_eq!(image.height(), 2);
        }
        _ => panic!("expected image"),
    }
}
