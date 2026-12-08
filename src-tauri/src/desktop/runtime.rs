use crate::{
    desktop::clipboard::{ClipboardMonitor, SystemClipboard},
    history::HistoryStore,
    state::AppState,
};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{Emitter, Manager};
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
pub fn show(app: &tauri::AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut saved) = state.target.lock() {
            *saved = super::platform::remember();
        }
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
        let _ = app.emit("panel-shown", ());
    }
}
pub fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(not(feature = "desktop-smoke"))]
    let directory = app.path().app_data_dir()?;
    #[cfg(feature = "desktop-smoke")]
    let directory = std::path::PathBuf::from(std::env::var("LIGHTPASTE_SMOKE_DATA")?);
    let storage = HistoryStore::open(&directory);
    let (store, error) = match storage {
        Ok(s) => (Some(s), None),
        Err(e) => (None, Some(e.to_string())),
    };
    let monitor = arboard::Clipboard::new()
        .ok()
        .map(|c| ClipboardMonitor::new(SystemClipboard(c)));
    let shortcut = store.as_ref().map(|s| s.settings().shortcut);
    #[cfg(feature = "desktop-smoke")]
    let shortcut = shortcut.map(|_| "Control+Alt+Shift+F11".to_string());
    let material = app
        .get_webview_window("main")
        .is_some_and(|w| super::appearance::apply(&w));
    app.manage(AppState {
        interacting: AtomicBool::new(false),
        preview_open: AtomicBool::new(false),
        material: AtomicBool::new(material),
        store: Mutex::new(store),
        monitor: Mutex::new(monitor),
        paused: AtomicBool::new(false),
        stopping: AtomicBool::new(false),
        error: Mutex::new({
            let mut status = super::status::CaptureStatus::default();
            if let Some(error) = error {
                status.fatal(error);
            }
            status
        }),
        target: Mutex::new(None),
        shortcut: Mutex::new(None),
    });
    if let Some(shortcut) = shortcut {
        if let Err(e) = super::shortcut::register(app.handle(), &shortcut) {
            app.state::<AppState>().error.lock().unwrap().fatal(e);
        }
    }
    use tauri::{
        menu::{Menu, MenuItem},
        tray::TrayIconBuilder,
    };
    let show_item = MenuItem::with_id(app, "show", "显示 LightPaste", true, None::<&str>)?;
    let pause_item = MenuItem::with_id(app, "pause", "暂停 / 恢复记录", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "退出 LightPaste", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_item, &pause_item, &quit_item])?;
    TrayIconBuilder::with_id("lightpaste-tray")
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("LightPaste · 本地剪贴板历史")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show(app),
            "pause" => {
                let s = app.state::<AppState>();
                let old = s.paused.load(Ordering::Relaxed);
                s.paused.store(!old, Ordering::Relaxed);
                let _ = app.emit("capture-status", ());
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    let handle = app.handle().clone();
    let worker = super::worker::Worker::spawn(move |stop| {
        let mut ticks = 0u64;
        loop {
            let state = handle.state::<AppState>();
            if stop.load(Ordering::Acquire) {
                break;
            }
            let capture = state
                .monitor
                .lock()
                .map_err(|_| anyhow::anyhow!("剪贴板状态异常"))
                .and_then(|mut m| {
                    m.as_mut()
                        .ok_or_else(|| anyhow::anyhow!("系统剪贴板不可用"))
                        .and_then(|m| m.tick(state.paused.load(Ordering::Relaxed)))
                });
            let result = capture.and_then(|input| {
                let mut store = state
                    .store
                    .lock()
                    .map_err(|_| anyhow::anyhow!("存储状态异常"))?;
                if let Some(s) = store.as_mut() {
                    if let Some(input) = input {
                        s.capture(input, now_ms())?;
                        let _ = handle.emit("history-changed", ());
                    }
                    if ticks.is_multiple_of(120) && s.prune(now_ms())? {
                        let _ = handle.emit("history-changed", ());
                    }
                }
                Ok(())
            });
            if let Err(e) = result {
                if let Ok(mut monitor) = state.monitor.lock() {
                    if let Some(m) = monitor.as_mut() {
                        m.retry();
                    }
                }
                if let Ok(mut error) = state.error.lock() {
                    let message = e.to_string();
                    if error.message().as_ref() != Some(&message) {
                        error.failed(message);
                        let _ = handle.emit("capture-status", ());
                    }
                }
            } else if let Ok(mut error) = state.error.lock() {
                let before = error.message();
                error.succeeded();
                if before != error.message() {
                    let _ = handle.emit("capture-status", ());
                }
            }
            ticks += 1;
            std::thread::sleep(Duration::from_millis(500));
        }
    });
    app.manage(worker);
    #[cfg(feature = "desktop-smoke")]
    crate::desktop_smoke::start(app.handle());
    Ok(())
}
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(feature = "desktop-smoke")]
    let builder = builder.invoke_handler(tauri::generate_handler![
        crate::commands::search_history,
        crate::commands::get_detail,
        crate::commands::get_thumbnail,
        crate::commands::open_image_preview,
        crate::commands::set_title,
        crate::commands::copy_clip,
        crate::commands::list_tags,
        crate::commands::get_settings,
        crate::commands::get_status,
        crate::commands::set_panel_interacting,
        crate::commands::set_favorite,
        crate::commands::set_tags,
        crate::commands::create_tag,
        crate::commands::set_paused,
        crate::commands::hide_window,
        crate::desktop_smoke::smoke_ui_result
    ]);
    #[cfg(not(feature = "desktop-smoke"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)));
    let builder = builder
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(setup)
        .on_window_event(|window, event| {
            if window.label().starts_with("preview-") {
                if matches!(event, tauri::WindowEvent::Destroyed) {
                    let app = window.app_handle().clone();
                    // Replacing a preview must not return focus to main between previews.
                    if !app
                        .webview_windows()
                        .keys()
                        .any(|label| label.starts_with("preview-") && label != window.label())
                    {
                        app.state::<AppState>()
                            .preview_open
                            .store(false, Ordering::Release);
                        if let Some(main) = app.get_webview_window("main") {
                            let _ = main.show();
                            let _ = main.set_focus();
                        }
                    }
                }
                return;
            }
            if window.label() != "main" {
                return;
            }
            if let tauri::WindowEvent::Focused(focused) = event {
                let state = window.state::<AppState>();
                if super::appearance::should_hide_with_preview(
                    *focused,
                    state.interacting.load(Ordering::Relaxed),
                    state.preview_open.load(Ordering::Acquire),
                ) {
                    let _ = window.hide();
                }
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        });
    #[cfg(not(feature = "desktop-smoke"))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        crate::commands::search_history,
        crate::commands::get_detail,
        crate::commands::get_thumbnail,
        crate::commands::open_image_preview,
        crate::commands::set_title,
        crate::commands::copy_clip,
        crate::commands::set_favorite,
        crate::commands::list_tags,
        crate::commands::create_tag,
        crate::commands::rename_tag,
        crate::commands::delete_tag,
        crate::commands::set_tags,
        crate::commands::delete_clip,
        crate::commands::clear_history,
        crate::commands::get_settings,
        crate::commands::save_settings,
        crate::commands::set_paused,
        crate::commands::get_status,
        crate::commands::set_panel_interacting,
        crate::commands::activate_clip,
        crate::commands::hide_window
    ]);
    builder
        .build(tauri::generate_context!())
        .expect("LightPaste 桌面初始化失败")
        .run(|app, event| {
            if matches!(
                event,
                tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit
            ) {
                app.state::<super::worker::Worker>().stop_and_join();
            }
        });
}
