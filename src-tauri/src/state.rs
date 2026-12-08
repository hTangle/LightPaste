use crate::{
    desktop::clipboard::{ClipboardMonitor, SystemClipboard},
    history::HistoryStore,
};
use std::sync::{atomic::AtomicBool, Mutex};
pub struct AppState {
    pub store: Mutex<Option<HistoryStore>>,
    pub monitor: Mutex<Option<ClipboardMonitor<SystemClipboard>>>,
    pub interacting: AtomicBool,
    pub preview_open: AtomicBool,
    pub material: AtomicBool,
    pub paused: AtomicBool,
    pub stopping: AtomicBool,
    pub error: Mutex<crate::desktop::status::CaptureStatus>,
    pub target: Mutex<Option<crate::desktop::platform::TargetWindow>>,
    pub shortcut: Mutex<Option<tauri_plugin_global_shortcut::Shortcut>>,
}
