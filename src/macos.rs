use std::ffi::c_void;
use std::io::Write;
use std::process::{Command, Stdio};
use std::ptr;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyEvent {
    FnDown,
    FnUp,
}

const K_VK_FUNCTION: i64 = 63;
const K_VK_ANSI_V: u16 = 9;
const K_CG_KEYBOARD_EVENT_KEYCODE: u32 = 9;

const K_CG_EVENT_FLAGS_CHANGED: u32 = 12;
const K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const K_CG_EVENT_TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;

const K_CG_SESSION_EVENT_TAP: u32 = 1;
const K_CG_HID_EVENT_TAP: u32 = 0;
const K_CG_HEAD_INSERT_EVENT_TAP: u32 = 0;
const K_CG_EVENT_TAP_OPTION_LISTEN_ONLY: u32 = 1;

const K_CG_EVENT_FLAG_MASK_SHIFT: u64 = 0x0002_0000;
const K_CG_EVENT_FLAG_MASK_CONTROL: u64 = 0x0004_0000;
const K_CG_EVENT_FLAG_MASK_ALTERNATE: u64 = 0x0008_0000;
const K_CG_EVENT_FLAG_MASK_COMMAND: u64 = 0x0010_0000;
const K_CG_EVENT_FLAG_MASK_SECONDARY_FN: u64 = 0x0080_0000;
const K_CG_EVENT_FLAG_MASK_OTHER_MODS: u64 = K_CG_EVENT_FLAG_MASK_SHIFT
    | K_CG_EVENT_FLAG_MASK_CONTROL
    | K_CG_EVENT_FLAG_MASK_ALTERNATE
    | K_CG_EVENT_FLAG_MASK_COMMAND;

type CFMachPortRef = *mut c_void;
type CFRunLoopSourceRef = *mut c_void;
type CFRunLoopRef = *mut c_void;
type CFStringRef = *const c_void;
type CGEventTapProxy = *mut c_void;
type CGEventRef = *mut c_void;
type CGEventSourceRef = *mut c_void;
type CGEventTapCallBack = extern "C" fn(
    proxy: CGEventTapProxy,
    event_type: u32,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: CGEventTapCallBack,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetFlags(event: CGEventRef) -> u64;
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGEventCreateKeyboardEvent(
        source: CGEventSourceRef,
        virtual_key: u16,
        key_down: bool,
    ) -> CGEventRef;
    fn CGEventSetFlags(event: CGEventRef, flags: u64);
    fn CGEventPost(tap: u32, event: CGEventRef);
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFRunLoopCommonModes: CFStringRef;
    fn CFMachPortCreateRunLoopSource(
        allocator: *const c_void,
        port: CFMachPortRef,
        order: isize,
    ) -> CFRunLoopSourceRef;
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);
    fn CFRunLoopRun();
    fn CFRelease(cf: *const c_void);
}

struct TapContext {
    tx: Sender<HotkeyEvent>,
    fn_down: bool,
    tap: CFMachPortRef,
}

pub fn is_accessibility_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

extern "C" fn event_tap_callback(
    _proxy: CGEventTapProxy,
    event_type: u32,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef {
    if user_info.is_null() {
        return event;
    }
    let ctx = unsafe { &mut *(user_info as *mut TapContext) };

    if event_type == K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT
        || event_type == K_CG_EVENT_TAP_DISABLED_BY_USER_INPUT
    {
        if !ctx.tap.is_null() {
            unsafe { CGEventTapEnable(ctx.tap, true) };
        }
        return event;
    }

    if event_type != K_CG_EVENT_FLAGS_CHANGED || event.is_null() {
        return event;
    }

    let keycode = unsafe { CGEventGetIntegerValueField(event, K_CG_KEYBOARD_EVENT_KEYCODE) };
    if keycode != K_VK_FUNCTION {
        return event;
    }

    let flags = unsafe { CGEventGetFlags(event) };
    let now_fn = (flags & K_CG_EVENT_FLAG_MASK_SECONDARY_FN) != 0;
    let other_mods = (flags & K_CG_EVENT_FLAG_MASK_OTHER_MODS) != 0;

    if !ctx.fn_down && now_fn && !other_mods {
        ctx.fn_down = true;
        let _ = ctx.tx.send(HotkeyEvent::FnDown);
    } else if ctx.fn_down && !now_fn {
        ctx.fn_down = false;
        let _ = ctx.tx.send(HotkeyEvent::FnUp);
    }

    event
}

/// Keeps the listen-only `CGEventTap` alive while the main `CFRunLoop` (or `NSApp run`) executes.
pub struct FnKeyTapGuard {
    _ctx: Box<TapContext>,
    tap: CFMachPortRef,
    source: CFRunLoopSourceRef,
}

impl Drop for FnKeyTapGuard {
    fn drop(&mut self) {
        unsafe {
            if !self.source.is_null() {
                CFRelease(self.source);
            }
            if !self.tap.is_null() {
                CFRelease(self.tap);
            }
        }
    }
}

/// Attaches a listen-only `CGEventTap` for the Fn (Globe) key to the current thread's RunLoop.
pub fn install_fn_key_listener(tx: Sender<HotkeyEvent>) -> Result<FnKeyTapGuard, String> {
    let mut ctx = Box::new(TapContext {
        tx,
        fn_down: false,
        tap: ptr::null_mut(),
    });
    let ctx_ptr = (&mut *ctx as *mut TapContext) as *mut c_void;
    let mask = 1u64 << K_CG_EVENT_FLAGS_CHANGED;

    let tap = unsafe {
        CGEventTapCreate(
            K_CG_SESSION_EVENT_TAP,
            K_CG_HEAD_INSERT_EVENT_TAP,
            K_CG_EVENT_TAP_OPTION_LISTEN_ONLY,
            mask,
            event_tap_callback,
            ctx_ptr,
        )
    };
    if tap.is_null() {
        return Err(
            "failed to create CGEventTap (grant Accessibility permission in System Settings > Privacy & Security > Accessibility)"
                .to_string(),
        );
    }
    ctx.tap = tap;

    let source = unsafe { CFMachPortCreateRunLoopSource(ptr::null(), tap, 0) };
    if source.is_null() {
        unsafe { CFRelease(tap) };
        return Err("failed to create CFRunLoopSource".to_string());
    }

    unsafe {
        let rl = CFRunLoopGetCurrent();
        CFRunLoopAddSource(rl, source, kCFRunLoopCommonModes);
        CGEventTapEnable(tap, true);
    }

    Ok(FnKeyTapGuard {
        _ctx: ctx,
        tap,
        source,
    })
}

/// Blocks the current thread running a listen-only `CGEventTap` for the Fn (Globe) key.
#[allow(dead_code)]
pub fn run_fn_key_listener(tx: Sender<HotkeyEvent>) -> Result<(), String> {
    let _guard = install_fn_key_listener(tx)?;
    unsafe { CFRunLoopRun() };
    Ok(())
}

fn read_pasteboard_text_bytes() -> Option<Vec<u8>> {
    let out = Command::new("pbpaste")
        .env("LC_CTYPE", "UTF-8")
        .output()
        .ok()?;
    if out.status.success() {
        Some(out.stdout)
    } else {
        None
    }
}

fn write_pasteboard_bytes(bytes: &[u8]) -> Result<(), String> {
    let mut child = Command::new("pbcopy")
        .env("LC_CTYPE", "UTF-8")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to launch pbcopy: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(bytes)
            .map_err(|e| format!("failed to write to pbcopy: {e}"))?;
    }
    let status = child
        .wait()
        .map_err(|e| format!("failed waiting for pbcopy: {e}"))?;
    if !status.success() {
        return Err(format!("pbcopy exited with {status}"));
    }
    Ok(())
}

fn post_cmd_v() -> Result<(), String> {
    let key_down = unsafe { CGEventCreateKeyboardEvent(ptr::null_mut(), K_VK_ANSI_V, true) };
    let key_up = unsafe { CGEventCreateKeyboardEvent(ptr::null_mut(), K_VK_ANSI_V, false) };
    if key_down.is_null() || key_up.is_null() {
        if !key_down.is_null() {
            unsafe { CFRelease(key_down) };
        }
        if !key_up.is_null() {
            unsafe { CFRelease(key_up) };
        }
        return Err("failed to create CGEvent for Cmd+V".to_string());
    }

    unsafe {
        CGEventSetFlags(key_down, K_CG_EVENT_FLAG_MASK_COMMAND);
        CGEventSetFlags(key_up, K_CG_EVENT_FLAG_MASK_COMMAND);
        CGEventPost(K_CG_HID_EVENT_TAP, key_down);
        thread::sleep(Duration::from_millis(10));
        CGEventPost(K_CG_HID_EVENT_TAP, key_up);
        CFRelease(key_down);
        CFRelease(key_up);
    }
    Ok(())
}

/// Inserts text into the focused app via pasteboard + Cmd+V, then restores plain-text clipboard content.
pub fn paste_text(text: &str, restore_delay: Duration) -> Result<(), String> {
    let previous = read_pasteboard_text_bytes();
    write_pasteboard_bytes(text.as_bytes())?;
    thread::sleep(Duration::from_millis(20));
    let post_res = post_cmd_v();
    thread::sleep(restore_delay);
    if let Some(prev_bytes) = previous {
        let _ = write_pasteboard_bytes(&prev_bytes);
    }
    post_res
}
