use lightpaste_lib::desktop::appearance::should_hide;
#[test]
fn popup_interaction_prevents_focus_loss_hide() {
    assert!(should_hide(false, false));
    assert!(!should_hide(false, true));
    assert!(!should_hide(true, false));
}
