pub fn should_hide(focused: bool, interacting: bool) -> bool {
    !focused && !interacting
}
#[cfg(feature = "desktop")]
pub fn apply(window: &tauri::WebviewWindow) -> bool {
    #[cfg(target_os = "macos")]
    let applied = window_vibrancy::apply_vibrancy(
        window,
        window_vibrancy::NSVisualEffectMaterial::HudWindow,
        Some(window_vibrancy::NSVisualEffectState::Active),
        Some(14.0),
    )
    .is_ok();
    #[cfg(windows)]
    let applied = window_vibrancy::apply_mica(window, None)
        .or_else(|_| window_vibrancy::apply_acrylic(window, Some((30, 30, 32, 210))))
        .is_ok();
    applied
}
