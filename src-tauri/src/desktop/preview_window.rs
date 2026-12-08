pub fn preview_size(screen_width: f64, screen_height: f64) -> (f64, f64) {
    (
        (screen_width - 80.0).clamp(240.0, 1000.0),
        (screen_height - 80.0).clamp(200.0, 760.0),
    )
}
#[cfg(feature = "desktop")]
pub fn open(app: &tauri::AppHandle, id: &str) -> Result<(), String> {
    use tauri::Manager;
    // ID is validated against existing history by caller and must be a UUID.
    uuid::Uuid::parse_str(id).map_err(|_| "无效条目 ID")?;
    let label = format!("preview-{id}");
    // Set before focusing/building: main's focus-loss event may arrive first.
    app.state::<crate::state::AppState>()
        .preview_open
        .store(true, std::sync::atomic::Ordering::Release);
    if let Some(window) = app.get_webview_window(&label) {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
        return Ok(());
    }
    // Keep at most one full-resolution preview in memory.
    for (name, window) in app.webview_windows() {
        if name.starts_with("preview-") {
            window.close().map_err(|e| e.to_string())?;
        }
    }
    let monitor = app
        .get_webview_window("main")
        .and_then(|w| w.current_monitor().ok().flatten());
    let (width, height) = monitor
        .map(|m| {
            let size = m.size();
            preview_size(
                size.width as f64 / m.scale_factor(),
                size.height as f64 / m.scale_factor(),
            )
        })
        .unwrap_or((1000.0, 760.0));
    tauri::WebviewWindowBuilder::new(
        app,
        label,
        tauri::WebviewUrl::App(format!("index.html?preview={id}").into()),
    )
    .title("图片预览 · LightPaste")
    .inner_size(width, height)
    .min_inner_size(240.0, 200.0)
    .resizable(true)
    .center()
    .build()
    .map_err(|e| {
        app.state::<crate::state::AppState>()
            .preview_open
            .store(false, std::sync::atomic::Ordering::Release);
        e.to_string()
    })?;
    Ok(())
}
