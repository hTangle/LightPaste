use super::paste::PastePlatform;
#[cfg(target_os = "macos")]
mod native {
    use super::*;
    use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication, NSWorkspace};
    use std::{ffi::c_void, sync::Arc};
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
        fn AXUIElementCreateApplication(pid: i32) -> *const c_void;
        fn AXUIElementCopyAttributeValue(
            element: *const c_void,
            attribute: *const c_void,
            value: *mut *const c_void,
        ) -> i32;
        fn AXUIElementGetPid(element: *const c_void, pid: *mut i32) -> i32;
        fn CGEventCreateKeyboardEvent(source: *const c_void, key: u16, down: bool)
            -> *const c_void;
        fn CGEventSetFlags(event: *const c_void, flags: u64);
        fn CGEventPost(tap: u32, event: *const c_void);
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringCreateWithCString(
            allocator: *const c_void,
            value: *const i8,
            encoding: u32,
        ) -> *const c_void;
        fn CFRelease(value: *const c_void);
        fn CFEqual(a: *const c_void, b: *const c_void) -> bool;
    }
    struct AxRef(*const c_void);
    // AXUIElement references are immutable identity handles; native calls verify
    // live PID and exact focused window before posting input.
    unsafe impl Send for AxRef {}
    unsafe impl Sync for AxRef {}
    impl Drop for AxRef {
        fn drop(&mut self) {
            unsafe {
                CFRelease(self.0);
            }
        }
    }
    #[derive(Clone)]
    pub struct TargetWindow {
        pid: i32,
        window: Arc<AxRef>,
        app_identity: String,
    }
    pub struct NativePaste {
        pub target: Option<TargetWindow>,
    }
    fn focused_window(pid: i32) -> Option<AxRef> {
        unsafe {
            let app = AXUIElementCreateApplication(pid);
            if app.is_null() {
                return None;
            }
            let attr = CFStringCreateWithCString(
                std::ptr::null(),
                c"AXFocusedWindow".as_ptr(),
                0x08000100,
            );
            let mut value = std::ptr::null();
            let status = AXUIElementCopyAttributeValue(app, attr, &mut value);
            CFRelease(attr);
            CFRelease(app);
            if status == 0 && !value.is_null() {
                Some(AxRef(value))
            } else {
                None
            }
        }
    }
    fn identity(app: &NSRunningApplication) -> String {
        format!("{:?}:{:?}", app.bundleIdentifier(), app.launchDate())
    }
    pub fn remember() -> Option<TargetWindow> {
        if !unsafe { AXIsProcessTrusted() } {
            return None;
        }
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        let pid = app.processIdentifier();
        if pid == std::process::id() as i32 {
            return None;
        }
        Some(TargetWindow {
            pid,
            window: Arc::new(focused_window(pid)?),
            app_identity: identity(&app),
        })
    }
    impl PastePlatform for NativePaste {
        fn allowed(&self) -> bool {
            unsafe { AXIsProcessTrusted() }
        }
        fn restore(&mut self) -> bool {
            let Some(t) = &self.target else {
                return false;
            };
            let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(t.pid)
            else {
                return false;
            };
            if identity(&app) != t.app_identity {
                return false;
            }
            #[allow(deprecated)]
            let activated =
                app.activateWithOptions(NSApplicationActivationOptions::ActivateIgnoringOtherApps);
            if !activated {
                return false;
            }
            for _ in 0..12 {
                if self.target_matches() {
                    return true;
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            false
        }
        fn target_matches(&self) -> bool {
            let Some(t) = &self.target else {
                return false;
            };
            let Some(app) = NSWorkspace::sharedWorkspace().frontmostApplication() else {
                return false;
            };
            if app.processIdentifier() != t.pid || identity(&app) != t.app_identity {
                return false;
            }
            let mut pid = 0;
            if unsafe { AXUIElementGetPid(t.window.0, &mut pid) } != 0 || pid != t.pid {
                return false;
            }
            focused_window(t.pid).is_some_and(|current| unsafe { CFEqual(current.0, t.window.0) })
        }
        fn send(&mut self) -> bool {
            if !self.target_matches() {
                return false;
            }
            unsafe {
                let down = CGEventCreateKeyboardEvent(std::ptr::null(), 9, true);
                let up = CGEventCreateKeyboardEvent(std::ptr::null(), 9, false);
                if down.is_null() || up.is_null() {
                    if !down.is_null() {
                        CFRelease(down);
                    }
                    if !up.is_null() {
                        CFRelease(up);
                    }
                    return false;
                }
                CGEventSetFlags(down, 1 << 20);
                CGEventSetFlags(up, 1 << 20);
                if !self.target_matches() {
                    CFRelease(down);
                    CFRelease(up);
                    return false;
                }
                CGEventPost(0, down);
                CGEventPost(0, up);
                CFRelease(down);
                CFRelease(up);
                true
            }
        }
    }
}
#[cfg(windows)]
mod native {
    use super::*;
    use windows::Win32::{
        Foundation::{CloseHandle, FILETIME, HANDLE, HWND},
        Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY},
        System::Threading::{
            GetCurrentProcess, GetProcessTimes, OpenProcess, OpenProcessToken,
            PROCESS_QUERY_LIMITED_INFORMATION,
        },
        UI::{
            Input::KeyboardAndMouse::{
                SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL,
                VK_V,
            },
            WindowsAndMessaging::{
                GetForegroundWindow, GetWindowThreadProcessId, IsWindow, SetForegroundWindow,
            },
        },
    };
    #[derive(Clone)]
    pub struct TargetWindow {
        window: isize,
        pid: u32,
        created: u64,
    }
    pub struct NativePaste {
        pub target: Option<TargetWindow>,
    }
    fn process_identity(pid: u32) -> Option<u64> {
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let (mut created, mut exited, mut kernel, mut user) = (
                FILETIME::default(),
                FILETIME::default(),
                FILETIME::default(),
                FILETIME::default(),
            );
            let result =
                GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user);
            let _ = CloseHandle(process);
            result.ok()?;
            Some((u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime))
        }
    }
    fn elevated(process: HANDLE) -> Option<bool> {
        unsafe {
            let mut token = HANDLE::default();
            OpenProcessToken(process, TOKEN_QUERY, &mut token).ok()?;
            let mut elevation = TOKEN_ELEVATION::default();
            let mut size = 0;
            let result = GetTokenInformation(
                token,
                TokenElevation,
                Some(&mut elevation as *mut _ as *mut _),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut size,
            );
            let _ = CloseHandle(token);
            result.ok()?;
            Some(elevation.TokenIsElevated != 0)
        }
    }
    fn window_matches(target: &TargetWindow) -> bool {
        unsafe {
            let hwnd = HWND(target.window as *mut _);
            let mut pid = 0;
            if !IsWindow(Some(hwnd)).as_bool() {
                return false;
            }
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            pid == target.pid && process_identity(pid) == Some(target.created)
        }
    }
    pub fn remember() -> Option<TargetWindow> {
        unsafe {
            let hwnd = GetForegroundWindow();
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if hwnd.0.is_null() || pid == std::process::id() {
                return None;
            }
            Some(TargetWindow {
                window: hwnd.0 as isize,
                pid,
                created: process_identity(pid)?,
            })
        }
    }
    impl PastePlatform for NativePaste {
        fn allowed(&self) -> bool {
            let Some(target) = &self.target else {
                return false;
            };
            if !window_matches(target) {
                return false;
            }
            unsafe {
                let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, target.pid)
                else {
                    return false;
                };
                let target_elevated = elevated(process);
                let own = elevated(GetCurrentProcess());
                let _ = CloseHandle(process);
                matches!(
                    (own, target_elevated),
                    (Some(true), Some(_)) | (Some(false), Some(false))
                )
            }
        }
        fn restore(&mut self) -> bool {
            let Some(target) = &self.target else {
                return false;
            };
            if !window_matches(target) {
                return false;
            }
            if !unsafe { SetForegroundWindow(HWND(target.window as *mut _)) }.as_bool() {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(80));
            self.target_matches()
        }
        fn target_matches(&self) -> bool {
            self.target.as_ref().is_some_and(|t| {
                window_matches(t) && unsafe { GetForegroundWindow().0 as isize == t.window }
            })
        }
        fn send(&mut self) -> bool {
            if !self.allowed() || !self.target_matches() {
                return false;
            }
            unsafe {
                let key = |vk, up| INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: vk,
                            dwFlags: if up {
                                KEYEVENTF_KEYUP
                            } else {
                                Default::default()
                            },
                            ..Default::default()
                        },
                    },
                };
                let inputs = [
                    key(VK_CONTROL, false),
                    key(VK_V, false),
                    key(VK_V, true),
                    key(VK_CONTROL, true),
                ];
                SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) == 4
            }
        }
    }
}
pub use native::{remember, NativePaste, TargetWindow};
