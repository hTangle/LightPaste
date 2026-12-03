use crate::{history::HistoryStore, model::*, state::AppState};
use base64::Engine;
use std::sync::atomic::Ordering;
use tauri::{Emitter, State};
type CmdResult<T> = Result<T, String>;
fn with_store<T>(
    state: &AppState,
    f: impl FnOnce(&mut HistoryStore) -> anyhow::Result<T>,
) -> CmdResult<T> {
    let mut guard = state.store.lock().map_err(|_| "存储状态异常")?;
    let store = guard.as_mut().ok_or_else(|| {
        state
            .error
            .lock()
            .ok()
            .and_then(|e| e.message())
            .unwrap_or("存储不可用".into())
    })?;
    f(store).map_err(|e| e.to_string())
}
fn notify(app: &tauri::AppHandle) {
    let _ = app.emit("history-changed", ());
}
#[tauri::command]
pub fn search_history(state: State<AppState>, request: SearchRequest) -> CmdResult<SearchPage> {
    with_store(&state, |s| s.search(request))
}
#[tauri::command]
pub fn get_detail(state: State<AppState>, id: String) -> CmdResult<ClipDetail> {
    with_store(&state, |s| {
        let clip = s.detail(&id)?;
        Ok(ClipDetail {
            item: clip.summary(),
            text: clip.text,
            image_base64: clip
                .png
                .map(|p| base64::engine::general_purpose::STANDARD.encode(p)),
        })
    })
}
#[tauri::command]
pub fn open_image_preview(
    app: tauri::AppHandle,
    state: State<AppState>,
    id: String,
) -> CmdResult<()> {
    let clip = with_store(&state, |s| s.detail(&id))?;
    if clip.kind != "image" {
        return Err("此条目不是图片".into());
    }
    crate::desktop::preview_window::open(&app, &id)
}
#[tauri::command]
pub fn get_thumbnail(state: State<AppState>, id: String) -> CmdResult<Option<String>> {
    let clip = with_store(&state, |s| s.detail(&id))?;
    clip.png
        .map(|png| {
            crate::history::make_thumbnail(&png)
                .map(|bytes| base64::engine::general_purpose::STANDARD.encode(bytes))
                .map_err(|e| e.to_string())
        })
        .transpose()
}
#[tauri::command]
pub fn copy_clip(state: State<AppState>, id: String) -> CmdResult<String> {
    let clip = with_store(&state, |s| s.detail(&id))?;
    let mut monitor = state.monitor.lock().map_err(|_| "剪贴板状态异常")?;
    let input = if clip.kind == "image" {
        CaptureInput::Image(clip.png.clone().ok_or("图片不存在")?)
    } else {
        CaptureInput::Text(clip.text.clone().unwrap_or_default())
    };
    let mut clipboard = arboard::Clipboard::new().map_err(|_| "无法打开系统剪贴板")?;
    match &input {
        CaptureInput::Text(text) => clipboard
            .set_text(text.clone())
            .map_err(|_| "复制文本失败")?,
        CaptureInput::Image(png) => {
            let image = image::load_from_memory(png)
                .map_err(|_| "图片损坏")?
                .into_rgba8();
            clipboard
                .set_image(arboard::ImageData {
                    width: image.width() as usize,
                    height: image.height() as usize,
                    bytes: std::borrow::Cow::Owned(image.into_raw()),
                })
                .map_err(|_| "复制图片失败")?;
        }
    }
    if let Some(m) = monitor.as_mut() {
        m.suppress(&input);
    }
    Ok("已复制，可返回目标应用粘贴".into())
}
#[tauri::command]
pub fn set_favorite(
    app: tauri::AppHandle,
    state: State<AppState>,
    id: String,
    value: bool,
) -> CmdResult<()> {
    with_store(&state, |s| s.set_favorite(&id, value))?;
    notify(&app);
    Ok(())
}
#[tauri::command]
pub fn set_title(
    app: tauri::AppHandle,
    state: State<AppState>,
    id: String,
    title: String,
) -> CmdResult<()> {
    with_store(&state, |s| s.set_title(&id, &title))?;
    notify(&app);
    Ok(())
}
#[tauri::command]
pub fn list_tags(state: State<AppState>) -> CmdResult<Vec<Tag>> {
    with_store(&state, |s| Ok(s.tags()))
}
#[tauri::command]
pub fn create_tag(app: tauri::AppHandle, state: State<AppState>, name: String) -> CmdResult<Tag> {
    let tag = with_store(&state, |s| s.create_tag(&name))?;
    notify(&app);
    Ok(tag)
}
#[tauri::command]
pub fn rename_tag(
    app: tauri::AppHandle,
    state: State<AppState>,
    id: String,
    name: String,
) -> CmdResult<()> {
    with_store(&state, |s| s.rename_tag(&id, &name))?;
    notify(&app);
    Ok(())
}
#[tauri::command]
pub fn delete_tag(app: tauri::AppHandle, state: State<AppState>, id: String) -> CmdResult<()> {
    with_store(&state, |s| s.delete_tag(&id))?;
    notify(&app);
    Ok(())
}
#[tauri::command]
pub fn set_tags(
    app: tauri::AppHandle,
    state: State<AppState>,
    id: String,
    tag_ids: Vec<String>,
) -> CmdResult<()> {
    with_store(&state, |s| s.set_tags(&id, tag_ids))?;
    notify(&app);
    Ok(())
}
#[tauri::command]
pub fn delete_clip(app: tauri::AppHandle, state: State<AppState>, id: String) -> CmdResult<()> {
    with_store(&state, |s| s.delete(&id))?;
    notify(&app);
    Ok(())
}
#[tauri::command]
pub fn clear_history(app: tauri::AppHandle, state: State<AppState>) -> CmdResult<()> {
    with_store(&state, HistoryStore::clear)?;
    notify(&app);
    Ok(())
}
#[tauri::command]
pub fn get_settings(state: State<AppState>) -> CmdResult<Settings> {
    with_store(&state, |s| Ok(s.settings()))
}
#[tauri::command]
pub fn save_settings(
    app: tauri::AppHandle,
    state: State<AppState>,
    settings: Settings,
) -> CmdResult<()> {
    let old = with_store(&state, |s| Ok(s.settings()))?;
    crate::desktop::shortcut::register(&app, &settings.shortcut)?;
    if let Err(e) = with_store(&state, |s| s.save_settings(settings)) {
        let _ = crate::desktop::shortcut::register(&app, &old.shortcut);
        return Err(e);
    }
    notify(&app);
    Ok(())
}
#[tauri::command]
pub fn hide_window(app: tauri::AppHandle) -> CmdResult<()> {
    use tauri::Manager;
    app.get_webview_window("main")
        .ok_or("窗口不存在")?
        .hide()
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub fn activate_clip(
    app: tauri::AppHandle,
    state: State<AppState>,
    id: String,
) -> CmdResult<String> {
    copy_clip(state.clone(), id)?;
    let enabled = with_store(&state, |s| Ok(s.settings().auto_paste))?;
    if !enabled {
        hide_window(app)?;
        return Ok("已复制，可返回目标应用粘贴".into());
    }
    let target = state.target.lock().map_err(|_| "目标窗口状态异常")?.clone();
    hide_window(app.clone())?;
    let mut platform = crate::desktop::platform::NativePaste { target };
    Ok(
        match crate::desktop::paste::attempt_paste(&mut platform, true) {
            crate::desktop::paste::PasteOutcome::Pasted => "已向目标应用发送粘贴快捷键".into(),
            crate::desktop::paste::PasteOutcome::CopiedOnly(reason) => {
                crate::desktop::runtime::show(&app);
                reason
            }
        },
    )
}
#[tauri::command]
pub fn set_panel_interacting(state: State<AppState>, interacting: bool) {
    state.interacting.store(interacting, Ordering::Relaxed);
}
#[tauri::command]
pub fn set_paused(app: tauri::AppHandle, state: State<AppState>, paused: bool) {
    state.paused.store(paused, Ordering::Relaxed);
    let _ = app.emit("capture-status", ());
}
#[derive(serde::Serialize)]
pub struct Status {
    paused: bool,
    error: Option<String>,
    bytes_used: u64,
    auto_paste_available: bool,
    native_material: bool,
}
#[tauri::command]
pub fn get_status(state: State<AppState>) -> Status {
    Status {
        native_material: state.material.load(Ordering::Relaxed),
        auto_paste_available: cfg!(target_os = "macos"),
        paused: state.paused.load(Ordering::Relaxed),
        error: state.error.lock().ok().and_then(|e| e.message()),
        bytes_used: state
            .store
            .lock()
            .ok()
            .and_then(|s| s.as_ref().map(HistoryStore::bytes_used))
            .unwrap_or(0),
    }
}
