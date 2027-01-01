# tinyasr-dictation で学ぶ Rust 入門

実際に動く macOS 向け Push-to-Talk 音声入力デーモン（約 770 行）を教材にして、Rust の基礎から実用的な所有権・並列処理・FFI までを **章ごとに少しずつ** 読み解く学習ディレクトリです。

> [!TIP]
> 各章のソース参照リンク（例: `../../src/main.rs#L44-L125`）は VS Code やエディタ上でそのまま該当行へジャンプできます。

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

---

## 目次・進捗チェックリスト

- [ ] [第1章: プロジェクト全体像と Cargo.toml](./01-overview-and-cargo.md) — `edition = "2024"`、依存クレート、`release` プロファイル、モジュール構成（`mod` / `use`）
- [ ] [第2章: struct / Option / Result と CLI 引数パース](./02-cli-and-errors.md) — `Config`、`default_asset_path`、`parse_args`、`format_words`、`?` 演算子
- [ ] [第3章: 音声処理・スライス・クロージャ・単体テスト](./03-audio-and-generics.md) — `cpal`、サンプル形式分岐、線形リサンプリング、`#[cfg(test)]`
- [ ] [第4章: スレッド・mpsc・Arc<Mutex<T>>・Drop (RAII)](./04-concurrency-and-drop.md) — 所有権をスレッド間で安全に扱う設計、`AudioRecorder` のアクター風構造
- [ ] [第5章: FFI・unsafe と macOS API 連携](./05-ffi-and-unsafe.md) — `extern "C"`、`CGEventTap` コールバック、`Box` によるコンテキスト受け渡し、`pbcopy`/`pbpaste`
- [ ] [第6章: 手を動かすリファクタリング・機能追加課題](./06-exercises.md) — 初級から上級まで 5 つの実践課題

---

## 学習の進め方（おすすめ）

1. **1 日 1 章（15〜20 分）**：まず該当章のリンクを開き、実際のコードを目で追う。
2. **動かして確認**：各章末の確認コマンド（`cargo test` や `--help` など）を実行して挙動を確かめる。
3. **第 6 章で手を動かす**：1 課題ずつ自分で書き換えて、`cargo test`（変更を反映するなら `./scripts/rebuild.sh`）を通す。

```zsh
cd /path/to/tinyasr-dictation
cargo test
```

> [!NOTE]
> コードを変更した後は、固定コード署名を維持するため [scripts/rebuild.sh](../../scripts/rebuild.sh) でビルドします（詳細は [AGENTS.md](../../AGENTS.md)）。
