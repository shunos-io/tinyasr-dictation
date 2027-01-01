use std::ffi::{CString, c_char, c_void};
use std::fs::OpenOptions;
use std::process::Command;
use std::ptr;
use std::sync::atomic::{AtomicPtr, AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, Once, OnceLock};
use std::thread;
use std::time::Duration;

use crate::{app_log_path, ensure_parent_dir};

type Id = *mut c_void;
type Sel = *mut c_void;
type Class = *mut c_void;
type Imp = extern "C" fn(Id, Sel, Id);

const NS_APPLICATION_ACTIVATION_POLICY_ACCESSORY: isize = 1;
const NS_VARIABLE_STATUS_ITEM_LENGTH: f64 = -1.0;
const NS_IMAGE_ONLY: usize = 1;
const NS_IMAGE_LEFT: usize = 2;
const NS_CONTROL_STATE_OFF: isize = 0;
const NS_CONTROL_STATE_ON: isize = 1;

pub const STATE_IDLE: u8 = 0;
pub const STATE_RECORDING: u8 = 1;
pub const STATE_TRANSCRIBING: u8 = 2;
pub const STATE_NO_ACCESSIBILITY: u8 = 3;
pub const STATE_LOADING: u8 = 4;
pub const STATE_COPIED: u8 = 5;

pub struct LangMenuItem {
    pub title: &'static str,
    pub short_tag: &'static str,
    pub available: bool,
}

type SelectLangCallback = Box<dyn FnMut(usize) + Send + 'static>;

static CURRENT_STATE: AtomicU8 = AtomicU8::new(STATE_IDLE);
static STATE_GEN: AtomicU64 = AtomicU64::new(0);
static ACTIVE_LANG_IDX: AtomicUsize = AtomicUsize::new(0);
static STATUS_BUTTON: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static STATUS_ITEM_LABEL: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static LANG_MENU_ITEMS: OnceLock<Vec<AtomicPtr<c_void>>> = OnceLock::new();
static LANG_SHORT_TAGS: OnceLock<Vec<&'static str>> = OnceLock::new();
static ON_SELECT_LANG: OnceLock<Mutex<SelectLangCallback>> = OnceLock::new();
static REGISTER_TARGET: Once = Once::new();

#[link(name = "Foundation", kind = "framework")]
unsafe extern "C" {}

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {}

#[link(name = "objc", kind = "dylib")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> Class;
    fn sel_registerName(name: *const c_char) -> Sel;
    fn objc_allocateClassPair(superclass: Class, name: *const c_char, extra_bytes: usize) -> Class;
    fn objc_registerClassPair(cls: Class);
    fn class_addMethod(cls: Class, name: Sel, imp: Imp, types: *const c_char) -> bool;
    fn objc_msgSend();
}

unsafe extern "C" {
    static _dispatch_main_q: c_void;
    fn dispatch_async_f(
        queue: *const c_void,
        context: *mut c_void,
        work: extern "C" fn(*mut c_void),
    );
}

unsafe fn cls(name: &'static str) -> Class {
    let c = CString::new(name).expect("valid class name");
    unsafe { objc_getClass(c.as_ptr()) }
}

unsafe fn sel(name: &'static str) -> Sel {
    let c = CString::new(name).expect("valid selector name");
    unsafe { sel_registerName(c.as_ptr()) }
}

unsafe fn msg_id0(obj: Id, s: Sel) -> Id {
    let f: unsafe extern "C" fn(Id, Sel) -> Id =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s) }
}

unsafe fn msg_id1(obj: Id, s: Sel, a1: Id) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, Id) -> Id =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s, a1) }
}

unsafe fn msg_id1_f64(obj: Id, s: Sel, a1: f64) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, f64) -> Id =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s, a1) }
}

unsafe fn msg_id1_cstr(obj: Id, s: Sel, a1: *const c_char) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, *const c_char) -> Id =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s, a1) }
}

unsafe fn msg_id2(obj: Id, s: Sel, a1: Id, a2: Id) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, Id, Id) -> Id =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s, a1, a2) }
}

unsafe fn msg_id3_sel(obj: Id, s: Sel, a1: Id, a2: Sel, a3: Id) -> Id {
    let f: unsafe extern "C" fn(Id, Sel, Id, Sel, Id) -> Id =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s, a1, a2, a3) }
}

unsafe fn msg_bool_isize(obj: Id, s: Sel, a1: isize) -> bool {
    let f: unsafe extern "C" fn(Id, Sel, isize) -> bool =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s, a1) }
}

unsafe fn msg_isize0(obj: Id, s: Sel) -> isize {
    let f: unsafe extern "C" fn(Id, Sel) -> isize =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s) }
}

unsafe fn msg_void0(obj: Id, s: Sel) {
    let f: unsafe extern "C" fn(Id, Sel) =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s) }
}

unsafe fn msg_void1(obj: Id, s: Sel, a1: Id) {
    let f: unsafe extern "C" fn(Id, Sel, Id) =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s, a1) }
}

unsafe fn msg_void_bool(obj: Id, s: Sel, a1: bool) {
    let f: unsafe extern "C" fn(Id, Sel, bool) =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s, a1) }
}

unsafe fn msg_void_isize(obj: Id, s: Sel, a1: isize) {
    let f: unsafe extern "C" fn(Id, Sel, isize) =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s, a1) }
}

unsafe fn msg_void_usize(obj: Id, s: Sel, a1: usize) {
    let f: unsafe extern "C" fn(Id, Sel, usize) =
        unsafe { std::mem::transmute(objc_msgSend as *const ()) };
    unsafe { f(obj, s, a1) }
}

unsafe fn nsstring(text: &str) -> Id {
    let c = CString::new(text).unwrap_or_else(|_| CString::new("").unwrap());
    unsafe {
        msg_id1_cstr(
            cls("NSString") as Id,
            sel("stringWithUTF8String:"),
            c.as_ptr(),
        )
    }
}

unsafe fn system_symbol(name: &str, desc: &str) -> Id {
    unsafe {
        let img = msg_id2(
            cls("NSImage") as Id,
            sel("imageWithSystemSymbolName:accessibilityDescription:"),
            nsstring(name),
            nsstring(desc),
        );
        if !img.is_null() {
            msg_void_bool(img, sel("setTemplate:"), true);
        }
        img
    }
}

extern "C" fn on_select_lang(_this: Id, _cmd: Sel, sender: Id) {
    if sender.is_null() {
        return;
    }
    let tag = unsafe { msg_isize0(sender, sel("tag")) };
    if tag < 0 {
        return;
    }
    if let Some(cb) = ON_SELECT_LANG.get()
        && let Ok(mut guard) = cb.lock()
    {
        guard(tag as usize);
    }
}

extern "C" fn on_open_log(_this: Id, _cmd: Sel, _sender: Id) {
    if let Some(path) = app_log_path() {
        ensure_parent_dir(&path);
        if !path.exists() {
            let _ = OpenOptions::new().create(true).append(true).open(&path);
        }
        let _ = Command::new("open").arg(path).spawn();
    }
}

extern "C" fn on_open_accessibility(_this: Id, _cmd: Sel, _sender: Id) {
    let _ = Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .spawn();
}

extern "C" fn on_quit(_this: Id, _cmd: Sel, _sender: Id) {
    unsafe {
        let app = msg_id0(cls("NSApplication") as Id, sel("sharedApplication"));
        msg_void1(app, sel("terminate:"), ptr::null_mut());
    }
}

fn target_class() -> Class {
    REGISTER_TARGET.call_once(|| unsafe {
        let super_cls = cls("NSObject");
        let name = CString::new("TinyASRMenuTarget").unwrap();
        let target_cls = objc_allocateClassPair(super_cls, name.as_ptr(), 0);
        if !target_cls.is_null() {
            let types = CString::new("v@:@").unwrap();
            class_addMethod(target_cls, sel("selectLang:"), on_select_lang, types.as_ptr());
            class_addMethod(target_cls, sel("openLog:"), on_open_log, types.as_ptr());
            class_addMethod(
                target_cls,
                sel("openAccessibility:"),
                on_open_accessibility,
                types.as_ptr(),
            );
            class_addMethod(target_cls, sel("quitApp:"), on_quit, types.as_ptr());
            objc_registerClassPair(target_cls);
        }
    });
    unsafe { cls("TinyASRMenuTarget") }
}

unsafe fn make_menu_item(title: &str, action: Option<&'static str>, target: Id, key: &str) -> Id {
    unsafe {
        let alloc = msg_id0(cls("NSMenuItem") as Id, sel("alloc"));
        let act_sel = action.map(|a| sel(a)).unwrap_or(ptr::null_mut());
        let item = msg_id3_sel(
            alloc,
            sel("initWithTitle:action:keyEquivalent:"),
            nsstring(title),
            act_sel,
            nsstring(key),
        );
        if action.is_some() {
            msg_void1(item, sel("setTarget:"), target);
        } else {
            msg_void_bool(item, sel("setEnabled:"), false);
        }
        item
    }
}

extern "C" fn apply_state_on_main(_ctx: *mut c_void) {
    let state = CURRENT_STATE.load(Ordering::Relaxed);
    let active_idx = ACTIVE_LANG_IDX.load(Ordering::Relaxed);
    let button = STATUS_BUTTON.load(Ordering::Relaxed);
    let status_item = STATUS_ITEM_LABEL.load(Ordering::Relaxed);
    if button.is_null() || status_item.is_null() {
        return;
    }

    let idle_title: String;
    let (symbol, fallback_title, btn_title, img_pos, label, tooltip) = match state {
        STATE_RECORDING => (
            "mic.fill",
            "REC",
            " REC",
            NS_IMAGE_LEFT,
            "状態: 録音中…",
            "TinyASR Dictation — 録音中",
        ),
        STATE_TRANSCRIBING => (
            "waveform",
            "...",
            " ...",
            NS_IMAGE_LEFT,
            "状態: 認識中…",
            "TinyASR Dictation — 認識中",
        ),
        STATE_LOADING => (
            "arrow.triangle.2.circlepath",
            "...",
            " ...",
            NS_IMAGE_LEFT,
            "状態: モデル切替中…",
            "TinyASR Dictation — モデル切替中",
        ),
        STATE_COPIED => (
            "doc.on.clipboard",
            "COPY",
            " COPY",
            NS_IMAGE_LEFT,
            "状態: コピー済み（入力欄なし）",
            "TinyASR Dictation — クリップボードにコピーしました",
        ),
        STATE_NO_ACCESSIBILITY => (
            "exclamationmark.triangle",
            "!",
            "",
            NS_IMAGE_ONLY,
            "状態: アクセシビリティ権限が必要です",
            "TinyASR Dictation — 権限が必要です",
        ),
        _ => {
            let short_tag = LANG_SHORT_TAGS
                .get()
                .and_then(|tags| tags.get(active_idx).copied())
                .unwrap_or("");
            idle_title = if short_tag.is_empty() {
                String::new()
            } else {
                format!(" {short_tag}")
            };
            let pos = if idle_title.is_empty() {
                NS_IMAGE_ONLY
            } else {
                NS_IMAGE_LEFT
            };
            (
                "mic",
                if short_tag.is_empty() { "ASR" } else { short_tag },
                idle_title.as_str(),
                pos,
                "状態: 待機中（Fn 長押しで録音）",
                "TinyASR Dictation — 待機中",
            )
        }
    };

    unsafe {
        let img = system_symbol(symbol, "TinyASR Dictation");
        if !img.is_null() {
            msg_void1(button, sel("setImage:"), img);
            msg_void1(button, sel("setTitle:"), nsstring(btn_title));
            msg_void_usize(button, sel("setImagePosition:"), img_pos);
        } else {
            msg_void1(button, sel("setImage:"), ptr::null_mut());
            msg_void1(button, sel("setTitle:"), nsstring(fallback_title));
        }
        msg_void1(button, sel("setToolTip:"), nsstring(tooltip));
        msg_void1(status_item, sel("setTitle:"), nsstring(label));

        if let Some(items) = LANG_MENU_ITEMS.get() {
            for (i, slot) in items.iter().enumerate() {
                let item = slot.load(Ordering::Relaxed);
                if !item.is_null() {
                    let mark = if i == active_idx && state != STATE_NO_ACCESSIBILITY {
                        NS_CONTROL_STATE_ON
                    } else {
                        NS_CONTROL_STATE_OFF
                    };
                    msg_void_isize(item, sel("setState:"), mark);
                }
            }
        }
    }
}

/// Updates the menu bar icon and status text from any thread.
pub fn set_state(state: u8) {
    STATE_GEN.fetch_add(1, Ordering::SeqCst);
    CURRENT_STATE.store(state, Ordering::Relaxed);
    unsafe {
        dispatch_async_f(&_dispatch_main_q, ptr::null_mut(), apply_state_on_main);
    }
}

/// Temporarily displays `state` and reverts to `fallback_state` after `duration`
/// unless another state transition occurs in the meantime.
pub fn flash_state(state: u8, fallback_state: u8, duration: Duration) {
    let token = STATE_GEN.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
    CURRENT_STATE.store(state, Ordering::Relaxed);
    unsafe {
        dispatch_async_f(&_dispatch_main_q, ptr::null_mut(), apply_state_on_main);
    }
    thread::spawn(move || {
        thread::sleep(duration);
        if STATE_GEN
            .compare_exchange(
                token,
                token.wrapping_add(1),
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .is_ok()
        {
            CURRENT_STATE.store(fallback_state, Ordering::Relaxed);
            unsafe {
                dispatch_async_f(&_dispatch_main_q, ptr::null_mut(), apply_state_on_main);
            }
        }
    });
}

/// Atomically updates both active language and state with a single main-thread UI refresh.
pub fn set_active_lang_and_state(idx: usize, state: u8) {
    STATE_GEN.fetch_add(1, Ordering::SeqCst);
    ACTIVE_LANG_IDX.store(idx, Ordering::Relaxed);
    CURRENT_STATE.store(state, Ordering::Relaxed);
    unsafe {
        dispatch_async_f(&_dispatch_main_q, ptr::null_mut(), apply_state_on_main);
    }
}

/// Initializes the macOS menu bar icon (`NSStatusItem`) and runs `NSApplication`.
/// Must be called on the main thread; drives the same main `CFRunLoop` as `CGEventTap`.
pub fn run_menu_bar<F>(
    initial_state: u8,
    lang_items: &[LangMenuItem],
    initial_lang_idx: usize,
    on_select: F,
) where
    F: FnMut(usize) + Send + 'static,
{
    CURRENT_STATE.store(initial_state, Ordering::Relaxed);
    ACTIVE_LANG_IDX.store(initial_lang_idx, Ordering::Relaxed);
    let _ = LANG_SHORT_TAGS.set(lang_items.iter().map(|item| item.short_tag).collect());
    let _ = ON_SELECT_LANG.set(Mutex::new(Box::new(on_select)));

    unsafe {
        let app = msg_id0(cls("NSApplication") as Id, sel("sharedApplication"));
        let _ = msg_bool_isize(
            app,
            sel("setActivationPolicy:"),
            NS_APPLICATION_ACTIVATION_POLICY_ACCESSORY,
        );

        let status_bar = msg_id0(cls("NSStatusBar") as Id, sel("systemStatusBar"));
        let status_item = msg_id1_f64(
            status_bar,
            sel("statusItemWithLength:"),
            NS_VARIABLE_STATUS_ITEM_LENGTH,
        );
        // Retain explicitly because `+statusItemWithLength:` returns an autoreleased object.
        msg_id0(status_item, sel("retain"));

        let button = msg_id0(status_item, sel("button"));
        STATUS_BUTTON.store(button, Ordering::Relaxed);

        let target_alloc = msg_id0(target_class() as Id, sel("alloc"));
        let target = msg_id0(target_alloc, sel("init"));

        let menu_alloc = msg_id0(cls("NSMenu") as Id, sel("alloc"));
        let menu = msg_id1(menu_alloc, sel("initWithTitle:"), nsstring("TinyASR Dictation"));

        let state_item = make_menu_item("状態: 起動中…", None, target, "");
        STATUS_ITEM_LABEL.store(state_item, Ordering::Relaxed);
        msg_void1(menu, sel("addItem:"), state_item);

        let sep0 = msg_id0(cls("NSMenuItem") as Id, sel("separatorItem"));
        msg_void1(menu, sel("addItem:"), sep0);

        let mut menu_ptrs = Vec::with_capacity(lang_items.len());
        for (i, meta) in lang_items.iter().enumerate() {
            let label = if meta.available {
                meta.title.to_string()
            } else {
                format!("{}（モデル未配置）", meta.title)
            };
            let action = if meta.available {
                Some("selectLang:")
            } else {
                None
            };
            let item = make_menu_item(&label, action, target, "");
            msg_void_isize(item, sel("setTag:"), i as isize);
            menu_ptrs.push(AtomicPtr::new(item));
            msg_void1(menu, sel("addItem:"), item);
        }
        let _ = LANG_MENU_ITEMS.set(menu_ptrs);

        let sep1 = msg_id0(cls("NSMenuItem") as Id, sel("separatorItem"));
        msg_void1(menu, sel("addItem:"), sep1);

        let log_item = make_menu_item("ログを開く", Some("openLog:"), target, "l");
        msg_void1(menu, sel("addItem:"), log_item);

        let ax_item = make_menu_item(
            "アクセシビリティ設定を開く",
            Some("openAccessibility:"),
            target,
            "",
        );
        msg_void1(menu, sel("addItem:"), ax_item);

        let sep2 = msg_id0(cls("NSMenuItem") as Id, sel("separatorItem"));
        msg_void1(menu, sel("addItem:"), sep2);

        let quit_item = make_menu_item("TinyASR Dictation を終了", Some("quitApp:"), target, "q");
        msg_void1(menu, sel("addItem:"), quit_item);

        msg_void1(status_item, sel("setMenu:"), menu);

        apply_state_on_main(ptr::null_mut());
        msg_void0(app, sel("run"));
    }
}
