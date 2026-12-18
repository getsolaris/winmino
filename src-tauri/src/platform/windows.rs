use std::ffi::c_void;
use std::mem::size_of;

use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetSystemMetrics, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    SM_CXSCREEN, SM_CYSCREEN,
};

use super::{DisplayBounds, ModifierState, PlatformWindowProvider, WindowRect};

pub struct WindowsWindowProvider;

impl WindowsWindowProvider {
    pub fn new() -> Self {
        Self
    }
}

struct EnumContext {
    exclude_pid: u32,
    windows: Vec<WindowRect>,
}

unsafe extern "system" fn enum_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam as *mut EnumContext);

    if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
        return 1;
    }

    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0 || pid == ctx.exclude_pid {
        return 1;
    }

    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    let hr = DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS as u32,
        (&mut rect as *mut RECT).cast::<c_void>(),
        size_of::<RECT>() as u32,
    );
    if hr != 0 {
        return 1;
    }

    let width = (rect.right - rect.left) as f32;
    let height = (rect.bottom - rect.top) as f32;
    if width < 60.0 || height < 40.0 {
        return 1;
    }

    ctx.windows.push(WindowRect {
        id: hwnd as usize as u32,
        pid,
        x: rect.left as f32,
        y: rect.top as f32,
        width,
        height,
        layer: 0,
    });

    1
}

impl PlatformWindowProvider for WindowsWindowProvider {
    fn list_visible_windows(&self, exclude_pid: u32) -> Vec<WindowRect> {
        let mut ctx = EnumContext {
            exclude_pid,
            windows: Vec::new(),
        };
        unsafe {
            EnumWindows(
                Some(enum_window_proc),
                (&mut ctx as *mut EnumContext) as LPARAM,
            );
        }
        ctx.windows
    }

    fn primary_display_bounds(&self) -> DisplayBounds {
        let width = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(800) as f32;
        let height = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(600) as f32;
        DisplayBounds {
            x: 0.0,
            y: 0.0,
            width,
            height,
        }
    }

    fn modifier_state(&self) -> ModifierState {
        let ctrl = unsafe { GetAsyncKeyState(VK_CONTROL as i32) } < 0;
        let alt = unsafe { GetAsyncKeyState(VK_MENU as i32) } < 0;
        let shift = unsafe { GetAsyncKeyState(VK_SHIFT as i32) } < 0;
        let win = unsafe { GetAsyncKeyState(VK_LWIN as i32) } < 0
            || unsafe { GetAsyncKeyState(VK_RWIN as i32) } < 0;
        ModifierState {
            control_held: ctrl,
            option_held: alt,
            shift_held: shift,
            command_held: win,
        }
    }
}
