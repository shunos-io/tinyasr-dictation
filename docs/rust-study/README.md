# tinyasr-dictation で学ぶ Rust 入門

実際に動く macOS 向け Push-to-Talk 音声入力デーモン（約 770 行）を教材にして、Rust の基礎から実用的な所有権・並列処理・FFI までを **章ごとに少しずつ** 読み解く学習ディレクトリです。

> [!TIP]
> 各章のソース参照リンク（例: `../../src/main.rs#L102-L191`）は VS Code やエディタ上でそのまま該当行へジャンプできます。

---

## 全体データフロー

```mermaid
flowchart LR
    Fn["Fn キー (CGEventTap / src/macos.rs)"] -->|HotkeyEvent| Worker["認識ワーカー (src/main.rs)"]
    Worker -->|AudioCmd::Start / Stop| Audio["録音スレッド (cpal / src/audio.rs)"]
    Audio -->|16kHz mono Vec&lt;f32&gt;| Worker
    Worker -->|tinyasr 推論| Text["認識テキスト"]
    Text -->|pbcopy + Cmd+V| Paste["フォーカス中アプリ (src/macos.rs)"]
```

### 起動から `Fn` 押下・貼り付けまでの流れ（日本語ガイド）

<!-- FLOW_DEMO -->

> 動作イメージを単独ページで開く場合は [assets/flow-demo.html](./assets/flow-demo.html) を参照してください。

1. **バイナリを起動する（`./target/release/tinyasr-dictation`）**
   - CLI 引数を解析（[src/main.rs#L102-L191](../../src/main.rs#L102-L191)）し、`AXIsProcessTrusted()` でアクセシビリティ（macOS 27 では「デバイスの制御とデータへのアクセス」）権限を確認する（[src/main.rs#L277-L285](../../src/main.rs#L277-L285)、[src/macos.rs#L170-L172](../../src/macos.rs#L170-L172)）。
   - `models/` から選択中のモデル（既定は `zh.tzf`）・`silero_vad.onnx`（存在すれば `tinypar.tpar` も）をメモリへ常駐ロードし、選択言語がモデルに含まれるか起動時に検証する（[src/main.rs#L287-L302](../../src/main.rs#L287-L302)、[src/main.rs#L460-L480](../../src/main.rs#L460-L480)）。
   - 録音専用スレッド（`AudioRecorder::spawn()`：[src/audio.rs#L22-L26](../../src/audio.rs#L22-L26)）と認識ワーカースレッドを起動したあと、メインスレッドで `CGEventTap` の監視ループに入る（[src/main.rs#L304-L458](../../src/main.rs#L304-L458)）。
   - **この待機中はマイクを開いていない**ため、オレンジ色のマイクランプは消灯したまま。

2. **`Fn` キーを押し続ける（録音開始）**
   - メインスレッドの listen-only `CGEventTap` が `keycode == 63`（`kVK_Function`）＋ `SecondaryFn` フラグ（他修飾キーなし）を検知し、`HotkeyEvent::FnDown` を認識ワーカーへ送る（[src/macos.rs#L174-L216](../../src/macos.rs#L174-L216)）。
   - 認識ワーカーが `recorder.start()` を呼び、録音専用スレッドへ `AudioCmd::Start` を送信（[src/audio.rs#L28-L30](../../src/audio.rs#L28-L30)）。
   - 録音専用スレッドが `cpal` でマイクを開き、`f32` / `i16` / `u16` の入力をモノラル平均化して共有バッファ（`Arc<Mutex<Vec<f32>>>`）へ溜め込む（[src/audio.rs#L61-L74](../../src/audio.rs#L61-L74)、[src/audio.rs#L101-L178](../../src/audio.rs#L101-L178)）。この間だけマイクランプが点灯。

3. **`Fn` キーを離す（録音停止・音声変換）**
   - `CGEventTap` が `HotkeyEvent::FnUp` を送信。
   - 認識ワーカーが `recorder.stop()` を呼び、`AudioCmd::Stop { reply }` でワンショット返信用チャネルを渡して待機する（[src/audio.rs#L32-L40](../../src/audio.rs#L32-L40)）。
   - 録音専用スレッドが `cpal::Stream` を即 `drop()` してマイクを閉じ（ランプ消灯）、バッファを `std::mem::take` で取り出して線形リサンプリングで `16kHz` mono に変換して返す（[src/audio.rs#L75-L91](../../src/audio.rs#L75-L91)、[src/audio.rs#L181-L205](../../src/audio.rs#L181-L205)）。
   - 録音が `--min-ms`（既定 `250ms`）未満の短い誤タップなら認識せずスキップする（[src/main.rs#L397-L404](../../src/main.rs#L397-L404)）。

4. **ローカル音声認識 & 自動貼り付け（入力欄なし時はコピー保持）**
   - 認識ワーカーが常駐モデル（`tinyasr`）でテキスト化し、ターミナルへ `[asr] ...` を出力する（[src/main.rs#L406-L444](../../src/main.rs#L406-L444)）。
   - `--no-paste` が付いていなければ `paste_text()` を呼び、入力欄なら `pbpaste` 退避 → `pbcopy` → `Cmd+V` 送信 → `--restore-delay-ms` 後に復元。編集可能な入力欄がないときは `Cmd+V` を送らずクリップボードに保持し、メニューバーへ `COPY` を約 `1.5` 秒表示する（[src/macos.rs#L493-L560](../../src/macos.rs#L493-L560)）。

5. **終了する（`Ctrl + C`）**
   - SIGINT によりプロセスが終了する（通常終了して `AudioRecorder` が破棄されるときは `Drop` で `AudioCmd::Shutdown` を送信：[src/audio.rs#L43-L47](../../src/audio.rs#L43-L47)）。

---

## 目次・進捗チェックリスト

### 導入（まず動かす）

- [ ] [第0章: Hello, world! と基本の実行](./00-hello-world.md) — `fn main()`、`println!`、`let` / `let mut`、関数（Playground 実行対応）
- [条件分岐（if / match）](./01-control-flow.md)
- [struct・enum](./02-struct-enum.md)
- [impl（メソッド・Drop）](./03-impl-and-methods.md)
- [Option・Result・? 演算子](./04-option-result.md)

### 本編: `tinyasr-dictation` を読み解く

- [ ] [第5章: プロジェクト全体像と Cargo.toml](./05-overview-and-cargo.md) — `edition = "2024"`、依存クレート、`release` プロファイル、モジュール構成（`mod` / `use`）
- [ ] [第6章: struct / Option / Result と CLI 引数パース](./06-cli-and-errors.md) — `Config`、`default_asset_path`、`parse_args`、`format_words`、`?` 演算子
- [ ] [第7章: 音声処理・スライス・クロージャ・単体テスト](./07-audio-and-generics.md) — `cpal`、サンプル形式分岐、線形リサンプリング、`#[cfg(test)]`
- [ ] [第8章: スレッド・mpsc・Arc<Mutex<T>>・Drop (RAII)](./08-concurrency-and-drop.md) — 所有権をスレッド間で安全に扱う設計、`AudioRecorder` のアクター風構造
- [ ] [第9章: FFI・unsafe と macOS API 連携](./09-ffi-and-unsafe.md) — `extern "C"`、`CGEventTap` コールバック、`Box` によるコンテキスト受け渡し、`pbcopy`/`pbpaste`
- [ ] [第10章: 手を動かすリファクタリング・機能追加課題](./10-exercises.md) — 初級から上級まで 5 つの実践課題
- [ ] [`#[derive(Debug)]` と定番 `derive`](./11-derive-and-debug.md) — `{:?}` / `{:#?}` / `dbg!`、`Display` との違い、`Clone` / `Copy` / `PartialEq` / `Eq`
- [ ] [`use std::fmt;`（表示フォーマットの基本）](./12-std-fmt.md) — `fmt::Display`、`write!`、数値ゼロ埋め・小数点、独自エラー型への実装
- [ ] [`&'static str` と `'static` ライフタイム](./13-static-lifetime.md) — 文字列リテラル、`String` との使い分け、`const` プリセット配列、`+ 'static`
- [ ] [`tx: Sender<AudioCmd>` リモコン構造体パターン](./14-worker-handle-pattern.md) — 専用スレッドへの命令送信、ワンショット返信チャネル、`Drop` での自動終了
- [ ] [`use std::thread;`（スレッド起動と待機）](./15-std-thread.md) — `thread::spawn` / `move` / `join()` / `sleep`、常駐ワーカーとの連携

---

## 学習の進め方（おすすめ）

1. **1 日 1 章（15〜20 分）**：まず該当章のリンクを開き、実際のコードを目で追う。
2. **動かして確認**：各章末の確認コマンド（`cargo test` や `--help` など）を実行して挙動を確かめる。
3. **第 10 章で手を動かす**：1 課題ずつ自分で書き換えて、`cargo test`（変更を反映するなら `./scripts/rebuild.sh`）を通す。

```zsh
cd /path/to/tinyasr-dictation
cargo test
```

> [!NOTE]
> コードを変更した後は、固定コード署名を維持するため [scripts/rebuild.sh](../../scripts/rebuild.sh) でビルドします（詳細は [AGENTS.md](../../AGENTS.md)）。
