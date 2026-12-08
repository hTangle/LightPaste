use lightpaste_lib::desktop::appearance::{should_hide, should_hide_with_preview};
#[test]
fn opening_image_preview_does_not_hide_main() {
    assert!(!should_hide_with_preview(false, false, true));
    assert!(should_hide_with_preview(false, false, false));
    assert!(!should_hide_with_preview(false, true, false));
}
#[test]
fn popup_interaction_prevents_focus_loss_hide() {
    assert!(should_hide(false, false));
    assert!(!should_hide(false, true));
    assert!(!should_hide(true, false));
}
