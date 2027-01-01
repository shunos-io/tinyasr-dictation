# 第8章: スレッド・`mpsc`・`Arc<Mutex<T>>`・`Drop` (RAII)

`cpal::Stream` はスレッドをまたいで移動できない制約があります。`tinyasr-dictation` では **専用スレッド＋チャネル通信（アクター風パターン）** で安全に解決しています。

---

## 1. メッセージを表す `enum AudioCmd`

参照: [src/audio.rs (L9-L13)](../../src/audio.rs#L9-L13)

```rust
enum AudioCmd {
    Start,
    Stop { reply: Sender<Result<Vec<f32>, String>> },
    Shutdown,
}
```

- **ワンショット返信パターン**：`Stop` の中に返信用チャネル（`reply: Sender<...>`）を持たせることで、同期的に録音データ `Result<Vec<f32>, String>` を受け取れる（[src/audio.rs#L32-L40](../../src/audio.rs#L32-L40)）。
- 共有状態に直接 `Mutex` を公開しないため、デッドロックや状態不整合が起きにくい。

---

## 2. `AudioRecorder` と `impl Drop`

参照: [src/audio.rs (L17-L47)](../../src/audio.rs#L17-L47)

- `AudioRecorder::spawn()`（[src/audio.rs#L22-L26](../../src/audio.rs#L22-L26)）：内部で `thread::spawn(move || run_audio_thread(rx))` を起動し、送信端 `tx` だけを保持するハンドルを返す。
- `impl Drop for AudioRecorder`（[src/audio.rs#L43-L47](../../src/audio.rs#L43-L47)）：`AudioRecorder` がスコープを抜けて破棄される瞬間に自動で `AudioCmd::Shutdown` を送る（**RAII**）。
- **発展ポイント**：今のコードは `JoinHandle` を捨てているため、スレッドの終了完了までは待たない（第 10 章の課題 4 で改善できます）。

---

## 3. `Option::take` と `std::mem::take`

参照: [src/audio.rs (L55-L99)](../../src/audio.rs#L55-L99)

- `let Some(cap) = active.take()`（[src/audio.rs#L76](../../src/audio.rs#L76)）：`active` から値を取り出し、元の変数には `None` を残す。取り出した `cap.stream` を **`drop(cap.stream);`**（[src/audio.rs#L77](../../src/audio.rs#L77)）することで、マイクストリームを即座に閉じている（オレンジ色のマイクランプ消灯）。
- `std::mem::take(&mut *buf)`（[src/audio.rs#L81](../../src/audio.rs#L81)）：`Vec<f32>` を **コピーせず所有権ごと取り出し**、元には空の `Vec` を入れる。録音データが大きくても O(1) で高速。

---

## 4. `main.rs` 側のスレッド構成

参照: [src/main.rs (L304-L458)](../../src/main.rs#L304-L458)

- **メインスレッド**：`install_fn_key_listener(move |ev| { ... })`（[src/main.rs#L451-L453](../../src/main.rs#L451-L453)）をメイン RunLoop に接続したあと、`menubar::run_menu_bar(...)`（[src/main.rs#L454-L456](../../src/main.rs#L454-L456)）でメニューバーと `CGEventTap` の両方を駆動する。
- **認識ワーカー**：`thread::spawn(move || { ... while let Ok(ev) = wk_rx.recv() { ... } })`（[src/main.rs#L318-L449](../../src/main.rs#L318-L449)）が `models` や `recorder` の所有権を受け取り、言語モデル切替・録音制御・推論・貼り付けを担当。
- `let context_refs: Vec<&str> = context_owned.iter().map(String::as_str).collect();`（[src/main.rs#L319](../../src/main.rs#L319)）：`Vec<String>` から借用スライス `&[&str]` の配列を作る定番イディオム。

---

## 復習ポイント

- **なぜ `Arc<Mutex<Vec<f32>>>` が必要か？**
  - `cpal` のコールバック（オーディオリアルタイムスレッド）と `run_audio_thread` の 2 つのスレッドから同じバッファへアクセスするため、`Arc`（複数所有）＋ `Mutex`（排他アクセス）を組み合わせている（[src/audio.rs#L51](../../src/audio.rs#L51)、[src/audio.rs#L113](../../src/audio.rs#L113)）。

前章: [第7章: 音声処理・スライス・クロージャ・単体テスト](./07-audio-and-generics.md) / 次章: [第9章: FFI・unsafe と macOS API 連携](./09-ffi-and-unsafe.md)
