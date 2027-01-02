//! Single-instance guard for the GUI.
//!
//! On Windows a session-local named mutex is held for the lifetime of the
//! process. A second launch sees `ERROR_ALREADY_EXISTS`, makes a best effort to
//! bring the existing window to the foreground (restoring it from minimized or
//! hidden-to-tray), and exits before loading settings or starting any worker
//! threads. The OS releases the mutex when the process ends, so a crash never
//! leaves a stale lock behind.
//!
//! Other platforms keep the old behaviour (no guard): the app targets Windows
//! x86_64.

/// Held for the lifetime of the process; dropping it releases the lock.
pub struct InstanceGuard {
    #[cfg(windows)]
    handle: *mut core::ffi::c_void,
}

/// Acquire the single-instance lock. Returns `None` when another instance
/// already owns it (and makes a best effort to activate that window).
pub fn acquire(window_title: &str) -> Option<InstanceGuard> {
    #[cfg(windows)]
    {
        imp::acquire(window_title).map(|handle| InstanceGuard { handle })
    }
    #[cfg(not(windows))]
    {
        let _ = window_title;
        Some(InstanceGuard {})
    }
}

#[cfg(windows)]
impl Drop for InstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            imp::close_handle(self.handle);
        }
    }
}

#[cfg(windows)]
mod imp {
    use core::ffi::c_void;
    use core::ptr::{null, null_mut};

    type Handle = *mut c_void;
    type Hwnd = *mut c_void;
    type Bool = i32;

    const ERROR_ALREADY_EXISTS: u32 = 183;
    const SW_SHOW: i32 = 5;
    const SW_RESTORE: i32 = 9;
    const MB_OK_ICON_INFORMATION: u32 = 0x0000_0040;

    const MUTEX_NAME: &str = "Local\\RuststrataUI.SingleInstance";

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateMutexW(
            lp_mutex_attributes: *const c_void,
            b_initial_owner: Bool,
            lp_name: *const u16,
        ) -> Handle;
        fn GetLastError() -> u32;
        fn CloseHandle(h_object: Handle) -> Bool;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> Hwnd;
        fn IsIconic(h_wnd: Hwnd) -> Bool;
        fn ShowWindow(h_wnd: Hwnd, n_cmd_show: i32) -> Bool;
        fn SetForegroundWindow(h_wnd: Hwnd) -> Bool;
        fn MessageBoxW(
            h_wnd: Hwnd,
            lp_text: *const u16,
            lp_caption: *const u16,
            u_type: u32,
        ) -> i32;
    }

    pub(super) fn acquire(window_title: &str) -> Option<Handle> {
        let name = wide(MUTEX_NAME);
        let handle = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
        // Per the Win32 contract, an existing mutex still returns a valid
        // handle and reports ERROR_ALREADY_EXISTS through GetLastError.
        let already_running =
            !handle.is_null() && unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        if already_running {
            unsafe { CloseHandle(handle) };
            activate_existing(window_title);
            None
        } else {
            Some(handle)
        }
    }

    pub(super) fn close_handle(handle: Handle) {
        unsafe { CloseHandle(handle) };
    }

    /// Bring the existing main window forward. The window is found by its
    /// exact title (the same `RuststrataUI <version>` string this process
    /// would use); if it cannot be found, the user gets a small notice box.
    fn activate_existing(window_title: &str) {
        let title = wide(window_title);
        let hwnd = unsafe { FindWindowW(null(), title.as_ptr()) };
        if !hwnd.is_null() {
            unsafe {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                } else {
                    // Also brings back a window hidden to the tray.
                    ShowWindow(hwnd, SW_SHOW);
                }
                SetForegroundWindow(hwnd);
            }
            return;
        }
        let text = wide("RuststrataUI is already running.");
        let caption = wide("RuststrataUI");
        unsafe {
            MessageBoxW(null_mut(), text.as_ptr(), caption.as_ptr(), MB_OK_ICON_INFORMATION);
        }
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
}
