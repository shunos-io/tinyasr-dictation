# 第9章: FFI・`unsafe` と macOS API 連携

`src/macos.rs` は外部クレート（`objc2` や `core-graphics`）に頼らず、macOS の C フレームワークを直接呼び出しています。Rust の `unsafe` をどう最小範囲に閉じ込めるかが見どころです。

---

## 1. フレームワークのリンクと `unsafe extern "C"`

参照: [src/macos.rs (L85-L166)](../../src/macos.rs#L85-L166)

- `#[link(name = "CoreGraphics", kind = "framework")]`（[src/macos.rs#L112](../../src/macos.rs#L112)）：macOS 標準フレームワークへリンクする属性。
- **`unsafe extern "C"`**（[src/macos.rs#L86](../../src/macos.rs#L86)、[L113](../../src/macos.rs#L113)、[L135](../../src/macos.rs#L135)）：Rust 2024 edition では、C 関数宣言ブロック自体に `unsafe` が必須になった。
- `type CFMachPortRef = *mut c_void;`（[src/macos.rs#L56](../../src/macos.rs#L56)）：C の不透明ポインタ型を型エイリアスで分かりやすく表現。

---

## 2. 安全なラッパー関数 `is_accessibility_trusted()`

参照: [src/macos.rs (L168-L170)](../../src/macos.rs#L168-L170)

```rust
pub fn is_accessibility_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}
```

- 呼び出し側（`src/main.rs`）からは **`unsafe` を意識させない**。これが Rust で FFI を書く基本原則。

---

## 3. `CGEventTap` コールバックと `Box` → 生ポインタ

参照: [src/macos.rs (L172-L284)](../../src/macos.rs#L172-L284)

- `extern "C" fn event_tap_callback(...)`（[src/macos.rs#L172](../../src/macos.rs#L172)）：C API から呼び返される関数は `extern "C"` 呼び出し規約が必須。
- **`Box::new(TapContext { ... })`**（[src/macos.rs#L241-L245](../../src/macos.rs#L241-L245)）：
  - `ctx` をヒープに置いてアドレスを固定し、`(&mut *ctx as *mut TapContext) as *mut c_void` として `user_info` へ渡す。
  - `FnKeyTapGuard` が `menubar::run_menu_bar()` 終了まで生き続けるため、コールバック内の参照変換（[src/macos.rs#L181](../../src/macos.rs#L181)）が有効であり続ける。
- **重要なドメイン知識**：
  - タイムアウト等で OS がタップを止めたときに `CGEventTapEnable(ctx.tap, true)` で自動復活（[src/macos.rs#L183-L189](../../src/macos.rs#L183-L189)）。
  - 矢印キー等でも `SecondaryFn` フラグが立つため、`keycode == K_VK_FUNCTION`（63）の確認が必須（[src/macos.rs#L196-L199](../../src/macos.rs#L196-L199)）。
- **`Drop` による自動解放**：`FnKeyTapGuard`（[src/macos.rs#L217-L234](../../src/macos.rs#L217-L234)）がスコープ終了時に `CFRelease(source)` / `CFRelease(tap)` を自動で呼ぶ。

---

## 4. `pbpaste` / `pbcopy` と `CGEventPost` による貼り付け・フォーカス判定

参照: [src/macos.rs (L286-L341)](../../src/macos.rs#L286-L341) / [src/macos.rs (L455-L518)](../../src/macos.rs#L455-L518)

- `Command::new("pbcopy").env("LC_CTYPE", "UTF-8").stdin(Stdio::piped()).spawn()`（[src/macos.rs#L299-L303](../../src/macos.rs#L299-L303)）：`.app` 起動時は `LANG` / `LC_CTYPE` が未設定になるため、`LC_CTYPE=UTF-8` を明示して UTF-8 バイト列のドロップを防ぎつつ、`stdin.write_all(bytes)` で渡す。
- `if let Some(mut stdin) = child.stdin.take()`（[src/macos.rs#L304](../../src/macos.rs#L304)）：`stdin` ブロックを抜けると自動で `drop`（EOF 送信）され、直後の `child.wait()` がデッドロックしない。
- `post_cmd_v()`（[src/macos.rs#L318-L341](../../src/macos.rs#L318-L341)）：`key_down` / `key_up` の両方を作成し、`Command` フラグを付けて `CGEventPost`（間に `10ms` 待機）、最後に必ず `CFRelease`。
- `detect_text_input_focus()`（[src/macos.rs#L455-L494](../../src/macos.rs#L455-L494)）：前面アプリの PID から `AXUIElementCreateApplication` でフォーカス要素を確認し、`CfGuard` で確実に `CFRelease` する。
- `paste_text()`（[src/macos.rs#L498-L518](../../src/macos.rs#L498-L518)）：入力欄なら退避 → 書き込み → 20ms 待機 → `Cmd+V` → `restore_delay` 待機 → 復元。非入力欄なら `Cmd+V` を送らずクリップボードに保持（`PasteOutcome::CopiedOnly`）。

---

## 注意点

- 実際に `unsafe` なコードを書き換えた場合は、必ず [AGENTS.md](../../AGENTS.md) に沿って `cargo test && ./scripts/rebuild.sh` を実行し、実機確認のうえ [RELEASE_NOTES.md](../../RELEASE_NOTES.md) を更新してください。

前章: [第8章: スレッド・mpsc・Arc<Mutex<T>>・Drop](./08-concurrency-and-drop.md) / 次章: [第10章: 手を動かすリファクタリング・機能追加課題](./10-exercises.md)
