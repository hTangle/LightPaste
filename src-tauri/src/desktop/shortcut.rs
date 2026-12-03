use crate::state::AppState;
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
pub fn register(app: &tauri::AppHandle, value: &str) -> Result<(), String> {
    let shortcut: Shortcut = value
        .parse()
        .map_err(|_| "快捷键格式无效，例如 Command+Shift+V / Control+Shift+V")?;
    let state = app.state::<AppState>();
    let mut current = state.shortcut.lock().map_err(|_| "快捷键状态异常")?;
    if current.as_ref().is_some_and(|s| s == &shortcut) {
        return Ok(());
    }
    app.global_shortcut()
        .on_shortcut(shortcut, |app, _, event| {
            if event.state == ShortcutState::Pressed {
                if let Some(window) = app.get_webview_window("main") {
                    if window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false)
                    {
                        let _ = window.hide();
                    } else {
                        super::runtime::show(app);
                    }
                }
            }
        })
        .map_err(|_| "快捷键注册失败或已被占用；仍可通过托盘打开")?;
    if let Some(old) = current.take() {
        if app.global_shortcut().unregister(old).is_err() {
            let _ = app.global_shortcut().unregister(shortcut);
            *current = Some(old);
            return Err("旧快捷键注销失败，已回退".into());
        }
    }
    *current = Some(shortcut);
    let _ = app.emit("capture-status", ());
    Ok(())
}
