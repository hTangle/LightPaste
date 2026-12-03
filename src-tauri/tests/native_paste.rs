#![cfg(feature = "desktop")]
use lightpaste_lib::desktop::{
    paste::{attempt_paste, PasteOutcome},
    platform::NativePaste,
};
#[test]
fn option_space_and_recorded_physical_keys_parse() {
    for value in [
        "Alt+Space",
        "Alt+KeyA",
        "Control+Enter",
        "Command+Shift+Digit1",
    ] {
        assert!(
            value
                .parse::<tauri_plugin_global_shortcut::Shortcut>()
                .is_ok(),
            "{value}"
        );
    }
}
#[test]
fn missing_native_target_fails_closed() {
    let mut native = NativePaste { target: None };
    assert!(matches!(
        attempt_paste(&mut native, true),
        PasteOutcome::CopiedOnly(_)
    ));
}
