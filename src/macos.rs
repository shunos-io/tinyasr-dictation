use std::ffi::{CStr, CString, c_char, c_void};
use std::io::Write;
use std::process::{Command, Stdio};
use std::ptr;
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

const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
const K_AX_ERROR_SUCCESS: i32 = 0;
const K_AX_ERROR_FAILURE: i32 = -25200;
const K_AX_ERROR_NO_VALUE: i32 = -25212;
const AX_MESSAGING_TIMEOUT_SECS: f32 = 0.25;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PasteOutcome {
    Pasted,
    CopiedOnly { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TextInputFocus {
    Editable(String),
    NotEditable(String),
    Unknown(String),
}

type CFMachPortRef = *mut c_void;
type CFRunLoopSourceRef = *mut c_void;
type CFRunLoopRef = *mut c_void;
type CFStringRef = *const c_void;
type CFTypeRef = *const c_void;
type AXUIElementRef = *const c_void;
type CGEventTapProxy = *mut c_void;
type CGEventRef = *mut c_void;
type CGEventSourceRef = *mut c_void;
type ObjcId = *mut c_void;
type ObjcSel = *mut c_void;
type ObjcClass = *mut c_void;
type CGEventTapCallBack = extern "C" fn(
    proxy: CGEventTapProxy,
    event_type: u32,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef;

struct CfGuard(*const c_void);

impl Drop for CfGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CFRelease(self.0) };
        }
    }
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXUIElementCreateApplication(pid: i32) -> AXUIElementRef;
    fn AXUIElementSetMessagingTimeout(element: AXUIElementRef, timeout_in_seconds: f32) -> i32;
    fn AXUIElementCopyAttributeValue(
        element: AXUIElementRef,
        attribute: CFStringRef,
        value: *mut CFTypeRef,
    ) -> i32;
    fn AXUIElementIsAttributeSettable(
        element: AXUIElementRef,
        attribute: CFStringRef,
        settable: *mut u8,
    ) -> i32;
}

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {}

#[link(name = "objc", kind = "dylib")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> ObjcClass;
    fn sel_registerName(name: *const c_char) -> ObjcSel;
    fn objc_msgSend();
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
    fn CFStringCreateWithCString(
        alloc: *const c_void,
        c_str: *const c_char,
        encoding: u32,
    ) -> CFStringRef;
    fn CFStringGetCString(
        the_string: CFStringRef,
        buffer: *mut c_char,
        buffer_size: isize,
        encoding: u32,
    ) -> u8;
    fn CFGetTypeID(cf: CFTypeRef) -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFBooleanGetTypeID() -> usize;
    fn CFBooleanGetValue(boolean: CFTypeRef) -> u8;
    fn CFRelease(cf: *const c_void);
}

type HotkeyCallback = Box<dyn FnMut(HotkeyEvent)>;

struct TapContext {
    on_event: HotkeyCallback,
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
        (ctx.on_event)(HotkeyEvent::FnDown);
    } else if ctx.fn_down && !now_fn {
        ctx.fn_down = false;
        (ctx.on_event)(HotkeyEvent::FnUp);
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
pub fn install_fn_key_listener<F>(on_event: F) -> Result<FnKeyTapGuard, String>
where
    F: FnMut(HotkeyEvent) + 'static,
{
    let mut ctx = Box::new(TapContext {
        on_event: Box::new(on_event),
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

fn frontmost_app_pid_and_id() -> Option<(i32, String)> {
    unsafe {
        let send_id0: unsafe extern "C" fn(ObjcId, ObjcSel) -> ObjcId =
            std::mem::transmute(objc_msgSend as *const ());
        let send_i32_0: unsafe extern "C" fn(ObjcId, ObjcSel) -> i32 =
            std::mem::transmute(objc_msgSend as *const ());
        let send_cstr0: unsafe extern "C" fn(ObjcId, ObjcSel) -> *const c_char =
            std::mem::transmute(objc_msgSend as *const ());

        let ws_cls = objc_getClass(c"NSWorkspace".as_ptr()) as ObjcId;
        if ws_cls.is_null() {
            return None;
        }
        let ws = send_id0(ws_cls, sel_registerName(c"sharedWorkspace".as_ptr()));
        if ws.is_null() {
            return None;
        }
        let app = send_id0(ws, sel_registerName(c"frontmostApplication".as_ptr()));
        if app.is_null() {
            return None;
        }
        let pid = send_i32_0(app, sel_registerName(c"processIdentifier".as_ptr()));
        if pid <= 0 {
            return None;
        }
        let bundle_ns = send_id0(app, sel_registerName(c"bundleIdentifier".as_ptr()));
        let bundle_id = if bundle_ns.is_null() {
            "<unknown>".to_string()
        } else {
            let ptr = send_cstr0(bundle_ns, sel_registerName(c"UTF8String".as_ptr()));
            if ptr.is_null() {
                "<unknown>".to_string()
            } else {
                CStr::from_ptr(ptr).to_string_lossy().into_owned()
            }
        };
        Some((pid, bundle_id))
    }
}

fn ax_copy_string_attr(elem: AXUIElementRef, attr_name: &str) -> Option<String> {
    let c_attr = CString::new(attr_name).ok()?;
    let cf_attr =
        unsafe { CFStringCreateWithCString(ptr::null(), c_attr.as_ptr(), K_CF_STRING_ENCODING_UTF8) };
    if cf_attr.is_null() {
        return None;
    }
    let _attr_guard = CfGuard(cf_attr);

    let mut raw: CFTypeRef = ptr::null();
    let err = unsafe { AXUIElementCopyAttributeValue(elem, cf_attr, &mut raw) };
    if err != K_AX_ERROR_SUCCESS || raw.is_null() {
        return None;
    }
    let _val_guard = CfGuard(raw);
    if unsafe { CFGetTypeID(raw) != CFStringGetTypeID() } {
        return None;
    }
    let mut buf = [0u8; 128];
    let ok = unsafe {
        CFStringGetCString(
            raw,
            buf.as_mut_ptr() as *mut c_char,
            buf.len() as isize,
            K_CF_STRING_ENCODING_UTF8,
        )
    };
    if ok == 0 {
        return None;
    }
    CStr::from_bytes_until_nul(&buf)
        .ok()
        .map(|s| s.to_string_lossy().into_owned())
}

fn ax_copy_bool_attr(elem: AXUIElementRef, attr_name: &str) -> Option<bool> {
    let c_attr = CString::new(attr_name).ok()?;
    let cf_attr =
        unsafe { CFStringCreateWithCString(ptr::null(), c_attr.as_ptr(), K_CF_STRING_ENCODING_UTF8) };
    if cf_attr.is_null() {
        return None;
    }
    let _attr_guard = CfGuard(cf_attr);

    let mut raw: CFTypeRef = ptr::null();
    let err = unsafe { AXUIElementCopyAttributeValue(elem, cf_attr, &mut raw) };
    if err != K_AX_ERROR_SUCCESS || raw.is_null() {
        return None;
    }
    let _val_guard = CfGuard(raw);
    if unsafe { CFGetTypeID(raw) != CFBooleanGetTypeID() } {
        return None;
    }
    Some(unsafe { CFBooleanGetValue(raw) != 0 })
}

fn ax_attr_is_settable(elem: AXUIElementRef, attr_name: &str) -> Option<bool> {
    let c_attr = CString::new(attr_name).ok()?;
    let cf_attr =
        unsafe { CFStringCreateWithCString(ptr::null(), c_attr.as_ptr(), K_CF_STRING_ENCODING_UTF8) };
    if cf_attr.is_null() {
        return None;
    }
    let _attr_guard = CfGuard(cf_attr);

    let mut settable: u8 = 0;
    let err = unsafe { AXUIElementIsAttributeSettable(elem, cf_attr, &mut settable) };
    (err == K_AX_ERROR_SUCCESS).then_some(settable != 0)
}

fn classify_focus(
    bundle_id: &str,
    role: Option<&str>,
    value_settable: Option<bool>,
    selected_text_settable: Option<bool>,
) -> TextInputFocus {
    let role_str = role.unwrap_or("<none>");
    let detail = format!(
        "app={bundle_id} role={role_str} val_set={value_settable:?} sel_set={selected_text_settable:?}"
    );
    if value_settable == Some(true) || selected_text_settable == Some(true) {
        return TextInputFocus::Editable(detail);
    }
    let is_text_role = matches!(
        role,
        Some("AXTextField" | "AXTextArea" | "AXComboBox" | "AXSearchField")
    );
    if is_text_role && value_settable.is_none() && selected_text_settable.is_none() {
        return TextInputFocus::Editable(detail);
    }
    TextInputFocus::NotEditable(detail)
}

fn classify_missing_focused_element(
    bundle_id: &str,
    err: i32,
    enhanced_ui: Option<bool>,
    manual_ax: Option<bool>,
) -> TextInputFocus {
    let detail =
        format!("app={bundle_id} focused_err={err} enh_ui={enhanced_ui:?} manual_ax={manual_ax:?}");
    if enhanced_ui == Some(false) || manual_ax == Some(false) {
        TextInputFocus::Unknown(detail)
    } else {
        TextInputFocus::NotEditable(detail)
    }
}

fn detect_text_input_focus() -> TextInputFocus {
    let Some((pid, bundle_id)) = frontmost_app_pid_and_id() else {
        return TextInputFocus::Unknown("frontmost app unavailable".to_string());
    };
    let ax_app = unsafe { AXUIElementCreateApplication(pid) };
    if ax_app.is_null() {
        return TextInputFocus::Unknown(format!("app={bundle_id} ax_app=null"));
    }
    let _app_guard = CfGuard(ax_app);
    unsafe {
        AXUIElementSetMessagingTimeout(ax_app, AX_MESSAGING_TIMEOUT_SECS);
    }

    let cf_focused = unsafe {
        CFStringCreateWithCString(
            ptr::null(),
            c"AXFocusedUIElement".as_ptr(),
            K_CF_STRING_ENCODING_UTF8,
        )
    };
    if cf_focused.is_null() {
        return TextInputFocus::Unknown(format!("app={bundle_id} cf_focused=null"));
    }
    let _focused_attr_guard = CfGuard(cf_focused);

    let mut focused: CFTypeRef = ptr::null();
    let err = unsafe { AXUIElementCopyAttributeValue(ax_app, cf_focused, &mut focused) };
    if err == K_AX_ERROR_NO_VALUE
        || err == K_AX_ERROR_FAILURE
        || (err == K_AX_ERROR_SUCCESS && focused.is_null())
    {
        let enhanced_ui = ax_copy_bool_attr(ax_app, "AXEnhancedUserInterface");
        let manual_ax = ax_copy_bool_attr(ax_app, "AXManualAccessibility");
        return classify_missing_focused_element(&bundle_id, err, enhanced_ui, manual_ax);
    }
    if err != K_AX_ERROR_SUCCESS {
        return TextInputFocus::Unknown(format!("app={bundle_id} focused_err={err}"));
    }
    let _focused_guard = CfGuard(focused);

    let role = ax_copy_string_attr(focused, "AXRole");
    let value_settable = ax_attr_is_settable(focused, "AXValue");
    let selected_text_settable = ax_attr_is_settable(focused, "AXSelectedText");
    classify_focus(&bundle_id, role.as_deref(), value_settable, selected_text_settable)
}

/// Inserts text into the focused editable control via Cmd+V (restoring the previous clipboard),
/// or leaves the text on the clipboard without posting Cmd+V when no text input is focused.
pub fn paste_text(text: &str, restore_delay: Duration) -> Result<PasteOutcome, String> {
    let focus = detect_text_input_focus();
    match focus {
        TextInputFocus::NotEditable(reason) => {
            write_pasteboard_bytes(text.as_bytes())?;
            Ok(PasteOutcome::CopiedOnly { reason })
        }
        TextInputFocus::Editable(_) | TextInputFocus::Unknown(_) => {
            let previous = read_pasteboard_text_bytes();
            write_pasteboard_bytes(text.as_bytes())?;
            thread::sleep(Duration::from_millis(20));
            let post_res = post_cmd_v();
            thread::sleep(restore_delay);
            if let Some(prev_bytes) = previous {
                let _ = write_pasteboard_bytes(&prev_bytes);
            }
            post_res.map(|()| PasteOutcome::Pasted)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{TextInputFocus, classify_focus, classify_missing_focused_element};

    #[test]
    fn classify_focus_handles_editable_and_non_editable() {
        assert!(matches!(
            classify_focus("com.microsoft.VSCode", Some("AXTextField"), Some(true), Some(true)),
            TextInputFocus::Editable(_)
        ));
        assert!(matches!(
            classify_focus("com.googlecode.iterm2", Some("AXTextArea"), Some(true), Some(false)),
            TextInputFocus::Editable(_)
        ));
        assert!(matches!(
            classify_focus("com.example.web", Some("AXGroup"), Some(false), Some(true)),
            TextInputFocus::Editable(_)
        ));
        assert!(matches!(
            classify_focus("com.example.custom", Some("AXTextField"), None, None),
            TextInputFocus::Editable(_)
        ));
        assert!(matches!(
            classify_focus("com.apple.finder", Some("AXGroup"), Some(false), Some(false)),
            TextInputFocus::NotEditable(_)
        ));
        assert!(matches!(
            classify_focus("com.apple.Safari", Some("AXWebArea"), Some(false), Some(false)),
            TextInputFocus::NotEditable(_)
        ));
        assert!(matches!(
            classify_focus("com.example.readonly", Some("AXTextField"), Some(false), Some(false)),
            TextInputFocus::NotEditable(_)
        ));
    }

    #[test]
    fn classify_missing_focused_element_falls_back_when_ax_tree_disabled() {
        assert!(matches!(
            classify_missing_focused_element("com.google.Chrome", -25212, Some(false), None),
            TextInputFocus::Unknown(_)
        ));
        assert!(matches!(
            classify_missing_focused_element("md.obsidian", -25212, Some(false), Some(false)),
            TextInputFocus::Unknown(_)
        ));
        assert!(matches!(
            classify_missing_focused_element("com.example.native", -25212, None, None),
            TextInputFocus::NotEditable(_)
        ));
        assert!(matches!(
            classify_missing_focused_element("com.google.Chrome", -25212, Some(true), None),
            TextInputFocus::NotEditable(_)
        ));
        assert!(matches!(
            classify_missing_focused_element("com.google.Chrome", -25212, Some(true), Some(true)),
            TextInputFocus::NotEditable(_)
        ));
    }
}
