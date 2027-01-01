# 第10章: 手を動かすリファクタリング・機能追加課題

各課題は **1 回 15〜30 分** で取り組めるサイズです。書けたら `cargo test`（動作反映時は `./scripts/rebuild.sh`）で検証しましょう。

---

## 課題 1（初級・実装済み）: `append_mono_*` の 3 関数を共通化する

- **対象**: [src/audio.rs (L164-L178)](../../src/audio.rs#L164-L178)
- **実装済み（`v0.1.38`）**: `append_mono_f32` / `append_mono_i16` / `append_mono_u16` を 1 関数に統合済み。
- **ゴール**:
  - ジェネリクス＋クロージャで 1 関数にまとめる：

    ```rust
    fn append_mono<T: Copy>(
        buf: &Arc<Mutex<Vec<f32>>>,
        data: &[T],
        channels: usize,
        to_f32: impl Fn(T) -> f32,
    )
    ```

  - [src/audio.rs#L207-L240](../../src/audio.rs#L207-L240) の `tests` モジュールに、ステレオ入力をモノラル平均する単体テスト（`append_mono_averages_stereo_and_clamps`）を追加済み。
- **学べる概念**: ジェネリクス、`impl Fn`、`Copy` トレイト境界、`#[cfg(test)]`。

---

## 課題 2（初級〜中級）: `String` エラーを独自 `enum` エラー型へ置き換える

- **対象**: [src/main.rs (L102-L191)](../../src/main.rs#L102-L191)（慣れてきたら `audio.rs` / `macos.rs` も）
- **ゴール**: `enum AppError` を定義し、`std::fmt::Display` と `std::error::Error` を実装して `parse_args() -> Result<Config, AppError>` にする。
- **学べる概念**: `enum`、トレイト実装、`?` 演算子、型安全なエラー設計。

---

## 課題 3（中級）: `CFRelease` 用の `Drop` ラッパー（RAII）を作る

- **対象**: [src/macos.rs (L239-L286)](../../src/macos.rs#L239-L286) / [L320-L343](../../src/macos.rs#L320-L343)
- **ゴール**: `struct CfGuard(*const c_void);` に `impl Drop`（非 null 時のみ `CFRelease`）を実装し、手動の `CFRelease` 呼び出しをなくす。
- **学べる概念**: RAII、`Drop` トレイト、`unsafe` の安全なカプセル化。

---

## 課題 4（中級）: 録音スレッドのクリーン終了 ＋ 状態機械化 ＋ キャンセル

- **対象**: [src/audio.rs (L17-L47)](../../src/audio.rs#L17-L47) / [src/main.rs (L318-L449)](../../src/main.rs#L318-L449)
- **ゴール**:
  1. `AudioRecorder` に `handle: Option<JoinHandle<()>>` を持たせ、`Drop` 時に `join()` する。
  2. `is_recording: bool` を `enum RecorderState { Idle, Recording }` に置き換える。
  3. 余裕があれば `--max-seconds`（最大録音時間）や `Esc` キャンセルを追加する。
- **学べる概念**: `JoinHandle`、`enum` 状態機械、並列終了処理。

---

## 課題 5（上級）: クリップボード全タイプ退避・復元（実課題の解消）

- **対象**: [src/macos.rs (L288-L343)](../../src/macos.rs#L288-L343) / [L541-L560](../../src/macos.rs#L541-L560) / 既知の制限: [RELEASE_NOTES.md](../../RELEASE_NOTES.md)
- **ゴール**: `pbpaste` / `pbcopy`（プレーンテキスト限定）を `NSPasteboard` による全タイプ退避・復元へ置き換え、画像やリッチテキストを壊さないようにする。
- **学べる概念**: macOS フレームワーク連携、FFI、実用上の制約解決。

---

前章: [第9章: FFI・unsafe と macOS API 連携](./09-ffi-and-unsafe.md) / 目次: [README.md](./README.md)
