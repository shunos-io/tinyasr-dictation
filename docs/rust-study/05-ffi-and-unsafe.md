# 第5章: FFI・`unsafe` と macOS API 連携

`src/macos.rs` は外部クレート（`objc2` や `core-graphics`）に頼らず、macOS の C フレームワークを直接呼び出しています。Rust の `unsafe` をどう最小範囲に閉じ込めるかが見どころです。

---

## 1. フレームワークのリンクと `unsafe extern "C"`

参照: [src/macos.rs (L52-L91)](../../src/macos.rs#L52-L91)

- `#[link(name = "CoreGraphics", kind = "framework")]`（[src/macos.rs#L57](../../src/macos.rs#L57)）：macOS 標準フレームワークへリンクする属性。
- **`unsafe extern "C"`**（[src/macos.rs#L53](../../src/macos.rs#L53)、[L58](../../src/macos.rs#L58)、[L80](../../src/macos.rs#L80)）：Rust 2024 edition では、C 関数宣言ブロック自体に `unsafe` が必須になった。
- `type CFMachPortRef = *mut c_void;`（[src/macos.rs#L38](../../src/macos.rs#L38)）：C の不透明ポインタ型を型エイリアスで分かりやすく表現。

---

## 2. 安全なラッパー関数 `is_accessibility_trusted()`

参照: [src/macos.rs (L99-L101)](../../src/macos.rs#L99-L101)

```rust
pub fn is_accessibility_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}
```

- 呼び出し側（`src/main.rs`）からは **`unsafe` を意識させない**。これが Rust で FFI を書く基本原則。

---

## 3. `CGEventTap` コールバックと `Box` → 生ポインタ

参照: [src/macos.rs (L103-L191)](../../src/macos.rs#L103-L191)

- `extern "C" fn event_tap_callback(...)`（[src/macos.rs#L103](../../src/macos.rs#L103)）：C API から呼び返される関数は `extern "C"` 呼び出し規約が必須。
- **`Box::new(TapContext { ... })`**（[src/macos.rs#L149-L154](../../src/macos.rs#L149-L154)）：
  - `ctx` をヒープに置いてアドレスを固定し、`(&mut *ctx as *mut TapContext) as *mut c_void` として `user_info` へ渡す。
  - `CFRunLoopRun()`（[src/macos.rs#L184](../../src/macos.rs#L184)）が戻らない限り `ctx` はこの関数のスタックフレームに生き続けるため、コールバック内の参照変換（[src/macos.rs#L112](../../src/macos.rs#L112)）が有効であり続ける。
- **重要なドメイン知識**：
  - タイムアウト等で OS がタップを止めたときに `CGEventTapEnable(ctx.tap, true)` で自動復活（[src/macos.rs#L114-L120](../../src/macos.rs#L114-L120)）。
  - 矢印キー等でも `SecondaryFn` フラグが立つため、`keycode == K_VK_FUNCTION`（63）の確認が必須（[src/macos.rs#L126-L130](../../src/macos.rs#L126-L130)）。
- **リファクタリングのチャンス**：エラー分岐や関数末尾で手動 `CFRelease` を呼んでいる（[src/macos.rs#L176](../../src/macos.rs#L176)、[L185-L186](../../src/macos.rs#L185-L186)）。第 6 章の課題 3 で `Drop` ラッパーにできる。

---

## 4. `pbpaste` / `pbcopy` と `CGEventPost` による貼り付け

参照: [src/macos.rs (L193-L261)](../../src/macos.rs#L193-L261)

- `Command::new("pbcopy").env("LC_CTYPE", "UTF-8").stdin(Stdio::piped()).spawn()`（[src/macos.rs#L206-L210](../../src/macos.rs#L206-L210)）：`.app` 起動時は `LANG` / `LC_CTYPE` が未設定になるため、`LC_CTYPE=UTF-8` を明示して UTF-8 バイト列のドロップを防ぎつつ、`stdin.write_all(bytes)` で渡す。
- `if let Some(mut stdin) = child.stdin.take()`（[src/macos.rs#L211](../../src/macos.rs#L211)）：`stdin` ブロックを抜けると自動で `drop`（EOF 送信）され、直後の `child.wait()` がデッドロックしない。
- `post_cmd_v()`（[src/macos.rs#L225-L248](../../src/macos.rs#L225-L248)）：`key_down` / `key_up` の両方を作成し、`Command` フラグを付けて `CGEventPost`（間に `10ms` 待機）、最後に必ず `CFRelease`。
- `paste_text()`（[src/macos.rs#L251-L261](../../src/macos.rs#L251-L261)）：退避 → 書き込み → 20ms 待機 → `Cmd+V` → `restore_delay` 待機 → 復元。

---

## 注意点

- 実際に `unsafe` なコードを書き換えた場合は、必ず [AGENTS.md](../../AGENTS.md) に沿って `cargo test && ./scripts/rebuild.sh` を実行し、実機確認のうえ [RELEASE_NOTES.md](../../RELEASE_NOTES.md) を更新してください。

前章: [第4章: スレッド・mpsc・Arc<Mutex<T>>・Drop](./04-concurrency-and-drop.md) / 次章: [第6章: 手を動かすリファクタリング・機能追加課題](./06-exercises.md)
