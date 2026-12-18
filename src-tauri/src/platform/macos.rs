use std::ffi::{c_char, c_void, CString};

use super::{
    union_display_bounds, DisplayBounds, ModifierState, PlatformWindowProvider, SystemTheme,
    WindowRect,
};

type CFTypeRef = *const c_void;
type CFArrayRef = *const c_void;
type CFDictionaryRef = *const c_void;
type CFStringRef = *const c_void;
type CFNumberRef = *const c_void;
type CFIndex = isize;

const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
const K_CF_COMPARE_CASE_INSENSITIVE: usize = 1;
const K_CF_NUMBER_SINT32_TYPE: i32 = 3;
const K_CF_NUMBER_FLOAT64_TYPE: i32 = 6;

const K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY: u32 = 1 << 0;
const K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS: u32 = 1 << 4;
const K_CG_EVENT_SOURCE_STATE_COMBINED_SESSION_STATE: i32 = 0;

const K_CG_EVENT_FLAG_MASK_SHIFT: u64 = 1 << 17;
const K_CG_EVENT_FLAG_MASK_CONTROL: u64 = 1 << 18;
const K_CG_EVENT_FLAG_MASK_ALTERNATE: u64 = 1 << 19;
const K_CG_EVENT_FLAG_MASK_COMMAND: u64 = 1 << 20;
const K_VK_ANSI_R: u16 = 0x0F;
const MAX_ACTIVE_DISPLAYS: u32 = 16;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct CGSize {
    width: f64,
    height: f64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct CGRect {
    origin: CGPoint,
    size: CGSize,
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFPreferencesAnyApplication: CFStringRef;
    fn CFArrayGetCount(the_array: CFArrayRef) -> CFIndex;
    fn CFArrayGetValueAtIndex(the_array: CFArrayRef, idx: CFIndex) -> CFTypeRef;
    fn CFDictionaryGetValue(the_dict: CFDictionaryRef, key: CFTypeRef) -> CFTypeRef;
    fn CFNumberGetValue(number: CFNumberRef, the_type: i32, value_ptr: *mut c_void) -> bool;
    fn CFStringCreateWithCString(
        alloc: CFTypeRef,
        c_str: *const c_char,
        encoding: u32,
    ) -> CFStringRef;
    fn CFPreferencesAppSynchronize(application_id: CFStringRef) -> bool;
    fn CFPreferencesCopyAppValue(key: CFStringRef, application_id: CFStringRef) -> CFTypeRef;
    fn CFGetTypeID(cf: CFTypeRef) -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFStringCompare(
        the_string1: CFStringRef,
        the_string2: CFStringRef,
        compare_options: usize,
    ) -> CFIndex;
    fn CFRelease(cf: CFTypeRef);
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to_window: u32) -> CFArrayRef;
    fn CGRectMakeWithDictionaryRepresentation(dict: CFDictionaryRef, rect: *mut CGRect) -> bool;
    fn CGMainDisplayID() -> u32;
    fn CGGetActiveDisplayList(
        max_displays: u32,
        active_displays: *mut u32,
        display_count: *mut u32,
    ) -> i32;
    fn CGDisplayBounds(display: u32) -> CGRect;
    fn CGEventSourceFlagsState(state_id: i32) -> u64;
    fn CGEventSourceKeyState(state_id: i32, key: u16) -> bool;
}

struct CFKey {
    ptr: CFStringRef,
}

impl CFKey {
    fn new(name: &str) -> Self {
        let cstr = CString::new(name).expect("valid CFString key");
        let ptr = unsafe {
            CFStringCreateWithCString(std::ptr::null(), cstr.as_ptr(), K_CF_STRING_ENCODING_UTF8)
        };
        Self { ptr }
    }
}

impl Drop for CFKey {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe { CFRelease(self.ptr) };
        }
    }
}

fn dict_get_i32(dict: CFDictionaryRef, key: &CFKey) -> Option<i32> {
    if key.ptr.is_null() {
        return None;
    }
    // SAFETY: `dict` is a valid CFDictionaryRef from CoreGraphics and `key.ptr` is non-null.
    let val = unsafe { CFDictionaryGetValue(dict, key.ptr) };
    if val.is_null() {
        return None;
    }
    let mut out: i32 = 0;
    // SAFETY: `val` is a valid CFNumberRef borrowed from `dict`; `out` is stack-allocated.
    let ok = unsafe {
        CFNumberGetValue(
            val as CFNumberRef,
            K_CF_NUMBER_SINT32_TYPE,
            (&mut out as *mut i32).cast::<c_void>(),
        )
    };
    ok.then_some(out)
}

fn dict_get_f64(dict: CFDictionaryRef, key: &CFKey) -> Option<f64> {
    if key.ptr.is_null() {
        return None;
    }
    // SAFETY: `dict` is a valid CFDictionaryRef from CoreGraphics and `key.ptr` is non-null.
    let val = unsafe { CFDictionaryGetValue(dict, key.ptr) };
    if val.is_null() {
        return None;
    }
    let mut out: f64 = 0.0;
    // SAFETY: `val` is a valid CFNumberRef borrowed from `dict`; `out` is stack-allocated.
    let ok = unsafe {
        CFNumberGetValue(
            val as CFNumberRef,
            K_CF_NUMBER_FLOAT64_TYPE,
            (&mut out as *mut f64).cast::<c_void>(),
        )
    };
    ok.then_some(out)
}

fn dict_get_rect(dict: CFDictionaryRef, key: &CFKey) -> Option<CGRect> {
    if key.ptr.is_null() {
        return None;
    }
    // SAFETY: `dict` is a valid CFDictionaryRef from CoreGraphics and `key.ptr` is non-null.
    let val = unsafe { CFDictionaryGetValue(dict, key.ptr) };
    if val.is_null() {
        return None;
    }
    let mut rect = CGRect::default();
    // SAFETY: `val` is a CGRect dictionary representation; `rect` is valid writable memory.
    let ok = unsafe { CGRectMakeWithDictionaryRepresentation(val as CFDictionaryRef, &mut rect) };
    ok.then_some(rect)
}

pub fn detect_system_theme() -> Option<SystemTheme> {
    let key_style = CFKey::new("AppleInterfaceStyle");
    let key_dark = CFKey::new("Dark");
    if key_style.ptr.is_null() || key_dark.ptr.is_null() {
        return None;
    }

    // SAFETY: CoreFoundation global preference lookup with valid CFString keys;
    // any non-null value returned by CFPreferencesCopyAppValue is owned and released below.
    unsafe {
        CFPreferencesAppSynchronize(kCFPreferencesAnyApplication);
        let val = CFPreferencesCopyAppValue(key_style.ptr, kCFPreferencesAnyApplication);
        if val.is_null() {
            return Some(SystemTheme::Light);
        }
        let is_dark = if CFGetTypeID(val) == CFStringGetTypeID() {
            CFStringCompare(
                val as CFStringRef,
                key_dark.ptr,
                K_CF_COMPARE_CASE_INSENSITIVE,
            ) == 0
        } else {
            false
        };
        CFRelease(val);
        Some(if is_dark {
            SystemTheme::Dark
        } else {
            SystemTheme::Light
        })
    }
}

pub struct MacOsWindowProvider;

impl MacOsWindowProvider {
    pub fn new() -> Self {
        Self
    }

    fn active_display_rects() -> Vec<DisplayBounds> {
        let mut ids = [0u32; MAX_ACTIVE_DISPLAYS as usize];
        let mut count: u32 = 0;
        let err =
            unsafe { CGGetActiveDisplayList(MAX_ACTIVE_DISPLAYS, ids.as_mut_ptr(), &mut count) };
        if err == 0 && count > 0 {
            let n = (count as usize).min(ids.len());
            let mut out = Vec::with_capacity(n);
            for &id in &ids[..n] {
                let rect = unsafe { CGDisplayBounds(id) };
                if rect.size.width > 0.0 && rect.size.height > 0.0 {
                    out.push(DisplayBounds {
                        x: rect.origin.x as f32,
                        y: rect.origin.y as f32,
                        width: rect.size.width as f32,
                        height: rect.size.height as f32,
                    });
                }
            }
            if !out.is_empty() {
                return out;
            }
        }
        let rect = unsafe { CGDisplayBounds(CGMainDisplayID()) };
        vec![DisplayBounds {
            x: rect.origin.x as f32,
            y: rect.origin.y as f32,
            width: rect.size.width.max(800.0) as f32,
            height: rect.size.height.max(600.0) as f32,
        }]
    }
}

impl PlatformWindowProvider for MacOsWindowProvider {
    fn list_visible_windows(&self, exclude_pid: u32) -> Vec<WindowRect> {
        let displays = Self::active_display_rects();
        let options =
            K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY | K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS;
        let array = unsafe { CGWindowListCopyWindowInfo(options, 0) };
        if array.is_null() {
            return Vec::new();
        }

        let key_layer = CFKey::new("kCGWindowLayer");
        let key_pid = CFKey::new("kCGWindowOwnerPID");
        let key_num = CFKey::new("kCGWindowNumber");
        let key_alpha = CFKey::new("kCGWindowAlpha");
        let key_bounds = CFKey::new("kCGWindowBounds");

        let count = unsafe { CFArrayGetCount(array) };
        let mut windows = Vec::with_capacity(count.max(0) as usize);

        for i in 0..count {
            let dict = unsafe { CFArrayGetValueAtIndex(array, i) as CFDictionaryRef };
            if dict.is_null() {
                continue;
            }

            let layer = dict_get_i32(dict, &key_layer).unwrap_or(-1);
            if layer != 0 {
                continue;
            }

            let pid = dict_get_i32(dict, &key_pid).unwrap_or(0) as u32;
            if pid == 0 || pid == exclude_pid {
                continue;
            }

            let alpha = dict_get_f64(dict, &key_alpha).unwrap_or(1.0);
            if alpha <= 0.05 {
                continue;
            }

            let id = dict_get_i32(dict, &key_num).unwrap_or(0) as u32;
            let Some(rect) = dict_get_rect(dict, &key_bounds) else {
                continue;
            };

            let width = rect.size.width as f32;
            let height = rect.size.height as f32;
            let x = rect.origin.x as f32;
            let y = rect.origin.y as f32;

            // Ignore tiny utility strips or menu bar remnants on each display
            let in_menu_bar_strip = displays.iter().any(|d| {
                let cx = x + width * 0.5;
                cx >= d.x && cx <= d.x + d.width && y >= d.y && y < d.y + 18.0
            });
            if width < 60.0 || height < 40.0 || in_menu_bar_strip {
                continue;
            }

            windows.push(WindowRect {
                id,
                pid,
                x,
                y,
                width,
                height,
                layer,
            });
        }

        unsafe { CFRelease(array) };
        windows
    }

    fn primary_display_bounds(&self) -> DisplayBounds {
        let displays = Self::active_display_rects();
        if let Some(combined) = union_display_bounds(&displays) {
            return combined;
        }
        let rect = unsafe { CGDisplayBounds(CGMainDisplayID()) };
        DisplayBounds {
            x: rect.origin.x as f32,
            y: rect.origin.y as f32,
            width: rect.size.width.max(800.0) as f32,
            height: rect.size.height.max(600.0) as f32,
        }
    }

    fn modifier_state(&self) -> ModifierState {
        let flags =
            unsafe { CGEventSourceFlagsState(K_CG_EVENT_SOURCE_STATE_COMBINED_SESSION_STATE) };
        ModifierState {
            control_held: (flags & K_CG_EVENT_FLAG_MASK_CONTROL) != 0,
            option_held: (flags & K_CG_EVENT_FLAG_MASK_ALTERNATE) != 0,
            shift_held: (flags & K_CG_EVENT_FLAG_MASK_SHIFT) != 0,
            command_held: (flags & K_CG_EVENT_FLAG_MASK_COMMAND) != 0,
        }
    }

    fn is_flip_key_held(&self) -> bool {
        unsafe {
            CGEventSourceKeyState(K_CG_EVENT_SOURCE_STATE_COMBINED_SESSION_STATE, K_VK_ANSI_R)
        }
    }
}
