use std::ffi::c_void;
use std::mem::size_of;

use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_R, VK_RWIN, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetSystemMetrics, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN,
};

use super::{
    scale_physical_bounds, DisplayBounds, ModifierState, PlatformWindowProvider, WindowRect,
};

fn system_dpi_scale() -> f32 {
    let dpi = unsafe { GetDpiForSystem() };
    if dpi >= 96 {
        dpi as f32 / 96.0
    } else {
        1.0
    }
}

pub struct WindowsWindowProvider;

impl WindowsWindowProvider {
    pub fn new() -> Self {
        Self
    }
}

struct EnumContext {
    exclude_pid: u32,
    scale_factor: f32,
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

    // Filter out cloaked UWP / suspended / other-virtual-desktop windows
    let mut cloaked: u32 = 0;
    let cloak_hr = DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED as u32,
        (&mut cloaked as *mut u32).cast::<c_void>(),
        size_of::<u32>() as u32,
    );
    if cloak_hr == 0 && cloaked != 0 {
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

    let (x, y, width, height) = scale_physical_bounds(
        rect.left,
        rect.top,
        rect.right,
        rect.bottom,
        ctx.scale_factor,
    );
    if width < 60.0 || height < 40.0 {
        return 1;
    }

    ctx.windows.push(WindowRect {
        id: hwnd as usize as u32,
        pid,
        x,
        y,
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
            scale_factor: system_dpi_scale(),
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
        let scale = system_dpi_scale();
        let vx = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
        let vy = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
        let vw = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
        let vh = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) };

        if vw > 0 && vh > 0 {
            let (x, y, width, height) = scale_physical_bounds(vx, vy, vx + vw, vy + vh, scale);
            return DisplayBounds {
                x,
                y,
                width: width.max(800.0),
                height: height.max(600.0),
            };
        }

        let pw = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(800);
        let ph = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(600);
        let (_, _, width, height) = scale_physical_bounds(0, 0, pw, ph, scale);
        DisplayBounds {
            x: 0.0,
            y: 0.0,
            width: width.max(800.0),
            height: height.max(600.0),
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

    fn is_flip_key_held(&self) -> bool {
        unsafe { GetAsyncKeyState(VK_R as i32) < 0 }
    }
}
