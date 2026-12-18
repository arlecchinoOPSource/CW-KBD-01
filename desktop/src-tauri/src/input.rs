//! Permission-aware global key input (#7).
//!
//! macOS: a listen-only Quartz event tap, which needs Input Monitoring permission. Windows: a
//! low-level keyboard hook, which needs no permission. Each event is turned into a `Group` and an
//! `Edge` on the hook's own thread. The key code is then dropped: no key code, character or
//! history is stored, logged or sent to the renderer. The only state kept is which keys are
//! held right now, so auto-repeat stays silent; a key drops out of it when it is released.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

use crate::cartridge::{Edge, Group};

/// Where input stands, for the UI (#9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Starting,
    Listening,
    /// macOS: Input Monitoring is not granted. Input starts by itself once it is.
    Denied,
    /// macOS: a password field or other secure input has focus, so the system withholds keys.
    Protected,
    Unsupported,
}

static STATE: AtomicU8 = AtomicU8::new(0);
type Handler = Box<dyn Fn(Group, Edge) + Send + Sync>;
static HANDLER: OnceLock<Handler> = OnceLock::new();

fn set(status: Status) {
    STATE.store(status as u8, Ordering::Relaxed);
}

pub fn status() -> Status {
    let s = match STATE.load(Ordering::Relaxed) {
        1 => Status::Listening,
        2 => Status::Denied,
        4 => Status::Unsupported,
        _ => Status::Starting,
    };
    if s == Status::Listening && platform::secure_input() {
        return Status::Protected;
    }
    s
}

/// Starts listening on a thread of its own and calls `handler` for each press and release.
/// Only the first call starts anything.
pub fn start(handler: impl Fn(Group, Edge) + Send + Sync + 'static) {
    if HANDLER.set(Box::new(handler)).is_ok() {
        std::thread::Builder::new().name("cw-input".into()).spawn(platform::run).expect("start input thread");
    }
}

/// macOS: shows the system's Input Monitoring prompt (only once per install). Elsewhere: nothing.
pub fn request_access() {
    platform::request_access();
}

/// Drops auto-repeat and stray releases. Holds one bit per key code that is down right now.
#[derive(Default)]
struct Held([u64; 4]);

impl Held {
    fn edge(&mut self, code: u8, down: bool) -> Option<Edge> {
        let (word, bit) = (usize::from(code / 64), 1u64 << (code % 64));
        let was = self.0[word] & bit != 0;
        if down {
            self.0[word] |= bit;
            (!was).then_some(Edge::Press)
        } else {
            self.0[word] &= !bit;
            was.then_some(Edge::Release)
        }
    }
}

fn emit(held: &mut Held, code: u8, down: bool, group: Option<Group>) {
    if let (Some(group), Some(edge)) = (group, held.edge(code, down))
        && let Some(handler) = HANDLER.get()
    {
        handler(group, edge);
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::ptr::null_mut;
    use std::sync::atomic::AtomicPtr;
    use std::time::Duration;

    type Ref = *mut c_void;
    type TapCallback = extern "C" fn(Ref, u32, Ref, Ref) -> Ref;

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGRequestListenEventAccess() -> bool;
        fn CGEventTapCreate(tap: u32, place: u32, options: u32, mask: u64, callback: TapCallback, info: Ref) -> Ref;
        fn CGEventTapEnable(tap: Ref, enable: bool);
        fn CGEventGetIntegerValueField(event: Ref, field: u32) -> i64;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFRunLoopCommonModes: Ref;
        fn CFMachPortCreateRunLoopSource(allocator: Ref, port: Ref, order: isize) -> Ref;
        fn CFRunLoopGetCurrent() -> Ref;
        fn CFRunLoopAddSource(run_loop: Ref, source: Ref, mode: Ref);
        fn CFRunLoopRun();
    }

    #[link(name = "Carbon", kind = "framework")]
    unsafe extern "C" {
        fn IsSecureEventInputEnabled() -> bool;
    }

    const SESSION_TAP: u32 = 1;
    const HEAD_INSERT: u32 = 0;
    const LISTEN_ONLY: u32 = 1;
    const KEY_DOWN: u32 = 10;
    const KEY_UP: u32 = 11;
    const FLAGS_CHANGED: u32 = 12;
    const DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
    const DISABLED_BY_USER: u32 = 0xFFFF_FFFF;
    const FIELD_AUTOREPEAT: u32 = 8;
    const FIELD_KEYCODE: u32 = 9;

    static TAP: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
    thread_local! { static HELD: RefCell<Held> = RefCell::new(Held::default()); }

    pub fn secure_input() -> bool {
        unsafe { IsSecureEventInputEnabled() }
    }

    pub fn request_access() {
        unsafe {
            CGRequestListenEventAccess();
        }
    }

    extern "C" fn callback(_proxy: Ref, kind: u32, event: Ref, _info: Ref) -> Ref {
        if kind == DISABLED_BY_TIMEOUT || kind == DISABLED_BY_USER {
            unsafe { CGEventTapEnable(TAP.load(Ordering::Relaxed), true) };
            return event;
        }
        let (code, repeat) = unsafe { (CGEventGetIntegerValueField(event, FIELD_KEYCODE), CGEventGetIntegerValueField(event, FIELD_AUTOREPEAT)) };
        let Ok(code) = u8::try_from(code) else { return event };
        HELD.with_borrow_mut(|held| match kind {
            KEY_DOWN if repeat == 0 => emit(held, code, true, group(code)),
            KEY_UP => emit(held, code, false, group(code)),
            // A modifier went down if it was not held, up if it was.
            FLAGS_CHANGED => {
                let down = held.0[usize::from(code / 64)] & (1 << (code % 64)) == 0;
                emit(held, code, down, group(code));
            }
            _ => {}
        });
        event
    }

    pub fn run() {
        loop {
            // Not CGPreflightListenEventAccess: it caches its first answer per process, so a grant
            // made while the app runs would only count after a restart. Creating the tap asks afresh.
            {
                let mask = (1 << KEY_DOWN) | (1 << KEY_UP) | (1 << FLAGS_CHANGED);
                let tap = unsafe { CGEventTapCreate(SESSION_TAP, HEAD_INSERT, LISTEN_ONLY, mask, callback, null_mut()) };
                if !tap.is_null() {
                    TAP.store(tap, Ordering::Relaxed);
                    set(Status::Listening);
                    unsafe {
                        let source = CFMachPortCreateRunLoopSource(null_mut(), tap, 0);
                        CFRunLoopAddSource(CFRunLoopGetCurrent(), source, kCFRunLoopCommonModes);
                        CGEventTapEnable(tap, true);
                        CFRunLoopRun();
                    }
                }
            }
            set(Status::Denied);
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    /// macOS virtual key codes (HIToolbox kVK_*) to groups. Media keys arrive as system events,
    /// not key events, so they make no sound here.
    pub fn group(code: u8) -> Option<Group> {
        Some(match code {
            0x31 => Group::Space,
            0x24 | 0x4C => Group::Enter,
            0x33 | 0x75 => Group::Backspace,
            0x36..=0x3F => Group::Modifier,
            0x30 | 0x35 | 0x72..=0x74 | 0x77 | 0x79 | 0x7B..=0x7E => Group::Other,
            // Function keys F1–F20.
            0x40 | 0x4F | 0x50 | 0x5A | 0x60..=0x65 | 0x67 | 0x69 | 0x6A | 0x6B | 0x6D | 0x6F | 0x71 | 0x76 | 0x78 | 0x7A => Group::Other,
            0x00..=0x2F | 0x32 | 0x41..=0x4E | 0x51..=0x59 | 0x5B..=0x5F => Group::Key,
            _ => return None,
        })
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::cell::RefCell;
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{CallNextHookEx, GetMessageW, SetWindowsHookExW, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP};

    thread_local! { static HELD: RefCell<Held> = RefCell::new(Held::default()); }

    /// Windows has no system-wide secure-input flag. The secure desktop (sign-in, UAC) and
    /// elevated windows never reach a normal low-level hook.
    pub fn secure_input() -> bool {
        false
    }

    pub fn request_access() {}

    unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            let info = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
            // Typed by software (remote tools, password managers' auto-type), not by the user.
            if info.flags & LLKHF_INJECTED == 0 {
                let down = matches!(wparam as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
                let up = matches!(wparam as u32, WM_KEYUP | WM_SYSKEYUP);
                if let (true, Ok(vk)) = (down || up, u8::try_from(info.vkCode)) {
                    HELD.with_borrow_mut(|held| emit(held, vk, down, group(vk)));
                }
            }
        }
        unsafe { CallNextHookEx(null_mut(), code, wparam, lparam) }
    }

    pub fn run() {
        unsafe {
            if SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), GetModuleHandleW(std::ptr::null()), 0).is_null() {
                set(Status::Unsupported);
                return;
            }
            set(Status::Listening);
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {}
        }
    }

    /// Windows virtual-key codes to groups.
    pub fn group(vk: u8) -> Option<Group> {
        Some(match vk {
            0x20 => Group::Space,
            0x0D => Group::Enter,
            0x08 | 0x2E => Group::Backspace,
            0x10..=0x12 | 0x14 | 0x5B | 0x5C | 0xA0..=0xA5 => Group::Modifier,
            0x09 | 0x13 | 0x1B | 0x21..=0x28 | 0x2C | 0x2D | 0x5D | 0x70..=0x87 | 0x90 | 0x91 | 0xA6..=0xB7 => Group::Other,
            0x30..=0x39 | 0x41..=0x5A | 0x60..=0x6F | 0xBA..=0xC0 | 0xDB..=0xDF | 0xE2 => Group::Key,
            _ => return None,
        })
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod platform {
    use super::*;
    pub fn secure_input() -> bool {
        false
    }
    pub fn request_access() {}
    pub fn run() {
        set(Status::Unsupported);
    }
    #[allow(dead_code)]
    pub fn group(_: u8) -> Option<Group> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_repeat_and_stray_releases_are_dropped() {
        let mut held = Held::default();
        assert_eq!(held.edge(0x41, false), None, "release of a key pressed before start");
        assert_eq!(held.edge(0x41, true), Some(Edge::Press));
        for _ in 0..30 {
            assert_eq!(held.edge(0x41, true), None, "repeat while held");
        }
        assert_eq!(held.edge(0x20, true), Some(Edge::Press), "another key while one is held");
        assert_eq!(held.edge(0x41, false), Some(Edge::Release));
        assert_eq!(held.edge(0x41, true), Some(Edge::Press), "pressed again after release");
        assert_eq!(held.edge(0xFF, true), Some(Edge::Press), "highest code fits");
        assert_eq!(held.0.iter().map(|w| w.count_ones()).sum::<u32>(), 3, "only held keys are kept");
    }

    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn every_key_code_maps_to_one_group_or_none() {
        let groups: Vec<_> = (0..=255u8).filter_map(platform::group).collect();
        for g in Group::ALL {
            assert!(groups.contains(&g), "{g:?} is reachable");
        }
        // Letters, digits and punctuation dominate; specials are a handful each.
        let keys = groups.iter().filter(|g| **g == Group::Key).count();
        assert!(keys >= 45, "{keys} key codes");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn mac_codes() {
        use platform::group;
        assert_eq!(group(0x00), Some(Group::Key)); // A
        assert_eq!(group(0x31), Some(Group::Space));
        assert_eq!(group(0x24), Some(Group::Enter));
        assert_eq!(group(0x4C), Some(Group::Enter)); // keypad Enter
        assert_eq!(group(0x33), Some(Group::Backspace));
        assert_eq!(group(0x75), Some(Group::Backspace)); // forward delete
        assert_eq!(group(0x38), Some(Group::Modifier)); // Shift
        assert_eq!(group(0x37), Some(Group::Modifier)); // Command
        assert_eq!(group(0x39), Some(Group::Modifier)); // Caps Lock
        assert_eq!(group(0x3F), Some(Group::Modifier)); // Fn
        assert_eq!(group(0x30), Some(Group::Other)); // Tab
        assert_eq!(group(0x35), Some(Group::Other)); // Escape
        assert_eq!(group(0x7E), Some(Group::Other)); // Up
        assert_eq!(group(0x7A), Some(Group::Other)); // F1
        assert_eq!(group(0x52), Some(Group::Key)); // keypad 0
        assert_eq!(group(0x80), None);
    }

    #[cfg(windows)]
    #[test]
    fn windows_codes() {
        use platform::group;
        assert_eq!(group(0x41), Some(Group::Key)); // A
        assert_eq!(group(0x20), Some(Group::Space));
        assert_eq!(group(0x0D), Some(Group::Enter));
        assert_eq!(group(0x08), Some(Group::Backspace));
        assert_eq!(group(0x2E), Some(Group::Backspace)); // Delete
        assert_eq!(group(0xA0), Some(Group::Modifier)); // left Shift
        assert_eq!(group(0x5B), Some(Group::Modifier)); // left Windows
        assert_eq!(group(0x14), Some(Group::Modifier)); // Caps Lock
        assert_eq!(group(0x09), Some(Group::Other)); // Tab
        assert_eq!(group(0x26), Some(Group::Other)); // Up
        assert_eq!(group(0x70), Some(Group::Other)); // F1
        assert_eq!(group(0xAD), Some(Group::Other)); // volume mute
        assert_eq!(group(0x60), Some(Group::Key)); // numpad 0
        assert_eq!(group(0xBE), Some(Group::Key)); // period
        assert_eq!(group(0x01), None); // mouse button
    }

    #[test]
    fn nothing_leaves_input_but_group_and_edge() {
        // The renderer has no channel to input: nothing in this module emits to it, logs or prints.
        let source = include_str!("input.rs");
        let code = &source[..source.find("mod tests {").unwrap()]; // not "\n": Windows checks out CRLF
        for banned in ["println!", "eprintln!", "dbg!", "log::", "emit_to", ".emit(", "format!"] {
            assert!(!code.contains(banned), "input.rs uses {banned}");
        }
    }
}
