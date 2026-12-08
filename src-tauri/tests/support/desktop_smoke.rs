// Compiled only with desktop-smoke. Never shipped in release bundles.
use crate::{model::SearchRequest, state::AppState};
use std::sync::atomic::Ordering;
use tauri::{Emitter, Manager};
#[tauri::command]
pub fn smoke_ui_result(app: tauri::AppHandle, ok: bool, message: String) {
    let path = std::env::var("LIGHTPASTE_SMOKE_REPORT").expect("report path");
    std::fs::write(
        path,
        serde_json::json!({"ok":ok,"message":message}).to_string(),
    )
    .unwrap();
    app.exit(if ok { 0 } else { 1 });
}
pub fn start(app: &tauri::AppHandle) {
    let handle = app.clone();
    std::thread::spawn(move || {
        let result = (|| -> anyhow::Result<()> {
            let mut clipboard = arboard::Clipboard::new()?;
            let text = "LightPaste desktop smoke 中文 😀";
            clipboard.set_text(text.to_string())?;
            let mut captured = None;
            for _ in 0..50 {
                {
                    let state = handle.state::<AppState>();
                    let guard = state.store.lock().unwrap();
                    let store = guard
                        .as_ref()
                        .ok_or_else(|| anyhow::anyhow!("store unavailable"))?;
                    let page = store.search(SearchRequest {
                        query: text.into(),
                        ..Default::default()
                    })?;
                    captured = page.items.first().map(|i| i.id.clone());
                }
                if captured.is_some() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            let id =
                captured.ok_or_else(|| anyhow::anyhow!("background text capture timed out"))?;
            {
                let state = handle.state::<AppState>();
                let mut guard = state.store.lock().unwrap();
                let store = guard.as_mut().unwrap();
                store.set_favorite(&id, true)?;
                let tag = store.create_tag("实机标签")?;
                store.set_tags(&id, vec![tag.id])?;
            }
            clipboard.set_image(arboard::ImageData {
                width: 2,
                height: 2,
                bytes: std::borrow::Cow::Owned(vec![120; 16]),
            })?;
            let mut found = false;
            for _ in 0..50 {
                {
                    let state = handle.state::<AppState>();
                    let guard = state.store.lock().unwrap();
                    found = guard
                        .as_ref()
                        .unwrap()
                        .search(SearchRequest {
                            kind: Some("image".into()),
                            ..Default::default()
                        })?
                        .total
                        > 0;
                }
                if found {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            anyhow::ensure!(found, "background image capture timed out");
            let state = handle.state::<AppState>();
            state.paused.store(true, Ordering::Relaxed);
            clipboard.set_text("must not capture while paused")?;
            std::thread::sleep(std::time::Duration::from_millis(800));
            {
                let guard = state.store.lock().unwrap();
                anyhow::ensure!(
                    guard
                        .as_ref()
                        .unwrap()
                        .search(SearchRequest {
                            query: "must not capture while paused".into(),
                            ..Default::default()
                        })?
                        .total
                        == 0,
                    "pause failed"
                );
            }
            {
                let image_id = {
                    let guard = state.store.lock().unwrap();
                    guard
                        .as_ref()
                        .unwrap()
                        .search(SearchRequest {
                            kind: Some("image".into()),
                            ..Default::default()
                        })?
                        .items[0]
                        .id
                        .clone()
                };
                crate::desktop::preview_window::open(&handle, &image_id)
                    .map_err(anyhow::Error::msg)?;
                let preview = handle
                    .get_webview_window(&format!("preview-{image_id}"))
                    .ok_or_else(|| anyhow::anyhow!("preview window missing"))?;
                anyhow::ensure!(preview.is_resizable()?, "preview not resizable");
                let size = preview.inner_size()?;
                anyhow::ensure!(
                    size.width > 640 && size.height > 420,
                    "preview not larger than search panel"
                );
                anyhow::ensure!(
                    handle.get_webview_window("main").unwrap().is_visible()?,
                    "main hidden while preview open"
                );
                preview.close()?;
                std::thread::sleep(std::time::Duration::from_millis(250));
                anyhow::ensure!(
                    handle.get_webview_window("main").unwrap().is_visible()?,
                    "main not restored after preview close"
                );
                anyhow::ensure!(
                    !state.preview_open.load(Ordering::Acquire),
                    "preview state not cleared"
                );
            }
            let _ = handle.emit("history-changed", ());
            let window = handle.get_webview_window("main").unwrap();
            let size = window.inner_size()?;
            anyhow::ensure!(size.width >= 420, "window width invalid");
            anyhow::ensure!(!window.is_decorated()?, "Spotlight window still decorated");
            handle
                .state::<AppState>()
                .interacting
                .store(true, Ordering::Relaxed);
            window.hide()?;
            anyhow::ensure!(!window.is_visible()?, "window did not hide");
            crate::desktop::runtime::show(&handle);
            anyhow::ensure!(window.is_visible()?, "window did not show");
            {
                use tauri_plugin_global_shortcut::GlobalShortcutExt;
                let shortcut = state.shortcut.lock().unwrap();
                anyhow::ensure!(
                    shortcut
                        .as_ref()
                        .is_some_and(|s| handle.global_shortcut().is_registered(*s)),
                    "global shortcut not registered"
                );
            }
            anyhow::ensure!(
                handle.tray_by_id("lightpaste-tray").is_some(),
                "tray missing"
            );
            crate::desktop::shortcut::register(&handle, "Alt+Space").map_err(anyhow::Error::msg)?;
            {
                use tauri_plugin_global_shortcut::GlobalShortcutExt;
                anyhow::ensure!(
                    handle.global_shortcut().is_registered("Alt+Space"),
                    "Option Space registration failed"
                );
            }
            window.eval(r#"setTimeout(async()=>{try{const invoke=window.__TAURI_INTERNALS__.invoke;const p=await invoke('search_history',{request:{query:'#实机标签',limit:50}});if(p.total!==1||!p.items[0].favorite)throw Error('IPC tagged favorite missing');const d=await invoke('get_detail',{id:p.items[0].id});if(d.text!=='LightPaste desktop smoke 中文 😀')throw Error('IPC detail mismatch');await invoke('copy_clip',{id:p.items[0].id});if(!document.querySelector('.compact-panel')||!document.querySelector('input[type=search]'))throw Error('UI not mounted');const permissions=await invoke('plugin:window|is_visible',{label:'main'});if(permissions!==true)throw Error('window permission failed');await invoke('smoke_ui_result',{ok:true,message:'Native background text/image capture, pause, favorite/tag, frontend IPC/detail/copy, compact React UI passed'});}catch(e){await window.__TAURI_INTERNALS__.invoke('smoke_ui_result',{ok:false,message:String(e)});}},1200)"#)?;
            Ok(())
        })();
        if let Err(e) = result {
            smoke_ui_result(handle, false, e.to_string());
        }
    });
}
