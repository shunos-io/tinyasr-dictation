# Rust・コードベース・公開運用 FAQ

[FAQ 目次](./README.md) / [README.md](../../README.md)

## 目次

- [Q. ソースコードの中に無駄なコードはある？](#q-ソースコードの中に無駄なコードはある)
- [Q. `src/audio.rs` の `append_mono_*` 共通化とはどういうこと？](#q-srcaudiors-の-append_mono_-共通化とはどういうこと)
- [Q. `dist/` ディレクトリと `target/` ディレクトリの違いは？](#q-dist-ディレクトリと-target-ディレクトリの違いは)
- [Q. `vendor/` ディレクトリの役割は何？](#q-vendor-ディレクトリの役割は何)
- [Q. GitHub Pages の更新手順や学習資料はどこにある？](#q-github-pages-の更新手順や学習資料はどこにある)

---

## Q. ソースコードの中に無駄なコードはある？

`src/` 配下 4 ファイル・`Cargo.toml` および `cargo clippy --no-deps --all-targets` で監査し、見つかった項目は `v0.1.37`・`v0.1.38` で整理済みです。

### 整理済みの項目

- **未使用コード削除（`v0.1.37`）**：[src/macos.rs](../../src/macos.rs) の `run_fn_key_listener()`（`#[allow(dead_code)]`）と `CFRunLoopRun()` FFI 宣言を削除し、コールバック渡しへ変更。
- **中継スレッド廃止（`v0.1.37`）**：[src/main.rs](../../src/main.rs) の `hk_tx` / `hk_rx` 中継スレッド・チャネルを削除し、`install_fn_key_listener` から直接 `WorkerEvent::Hotkey` を送信。
- **`clippy` 警告解消（`v0.1.37`）**：`type_complexity` 1 件（`SelectLangCallback`）・`collapsible_if` 4 件を解消し、`tinyasr-dictation` 側の警告ゼロ。
- **軽微な整理（`v0.1.37`）**：言語切替完了時の UI 更新を `menubar::set_active_lang_and_state()` の 1 回へ集約、`idle_title` の文字列確保を待機時のみへ限定、`ensure_parent_dir()` 共通化、配列長 `4` のスライス / `Vec` 化。
- **重複関数統合（`v0.1.38`）**：[src/audio.rs](../../src/audio.rs) の `append_mono_*` 3 関数をジェネリクス＋クロージャ版 `append_mono` に統合し、単体テストを追加。

### 残すべきもの（誤削除注意）

- `src/macos.rs` の `K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT` / `K_CG_EVENT_TAP_DISABLED_BY_USER_INPUT` 再有効化処理と `keycode == 63`（`kVK_Function`）チェック（入力ロック・誤反応防止の必須ガード）。
- `src/menubar.rs` の `msg_*` ラッパー関数群（すべて使用中）。
- [vendor/tinyasr/src/model.rs](../../vendor/tinyasr/src/model.rs#L1361) の `code0` `dead_code` 警告（上流同梱クレートのため未変更）。

---

## Q. `src/audio.rs` の `append_mono_*` 共通化とはどういうこと？

**結論**：`f32` / `i16` / `u16` の 3 形式でほぼ同じだった処理を、**ジェネリクス `<T: Copy>` ＋ クロージャ `impl Fn(T) -> f32`** を使って 1 関数にまとめるリファクタリングです（`v0.1.38` で実装済み：[src/audio.rs](../../src/audio.rs#L164-L178)）。

- **同じ処理**：`buf.lock()` → `chunks_exact(channels)` でフレーム分割 → 合計・平均 → `.clamp(-1.0, 1.0)` → `out.push(...)`
- **違う処理**：サンプル 1 個を `-1.0〜1.0` の `f32` に直す計算式だけ（`|s| s`、`s as f32 / 32768.0`、`(s as f32 - 32768.0) / 32768.0`）

```rust
fn append_mono<T: Copy>(
    buf: &Arc<Mutex<Vec<f32>>>,
    data: &[T],
    channels: usize,
    to_f32: impl Fn(T) -> f32,
) {
    let Ok(mut out) = buf.lock() else {
        return;
    };
    let inv = 1.0 / channels as f32;
    for frame in data.chunks_exact(channels) {
        let sum: f32 = frame.iter().map(|&s| to_f32(s)).sum();
        out.push((sum * inv).clamp(-1.0, 1.0));
    }
}
```

- **性能影響**：Rust はコンパイル時に型ごとの専用コードを生成する（単相化）ため、実行速度はほぼ変わらない。

---

## Q. `dist/` ディレクトリと `target/` ディレクトリの違いは？

**結論**：`target/` は **Cargo のビルド作業場（中間成果物・単体バイナリ）**、`dist/` は **macOS 配布・インストール用にまとめた `.app` バンドル置き場** です。

| 項目 | `target/` | `dist/` |
| :--- | :--- | :--- |
| 生成元 | `cargo build` / `cargo test` / [scripts/rebuild.sh](../../scripts/rebuild.sh) | [scripts/package-app.sh](../../scripts/package-app.sh) |
| 中身 | `debug/`・`release/`（依存クレートの中間物・実行バイナリ単体） | `tinyasr-dictation.app`（実行バイナリ＋`models/`＋`Info.plist`＋コード署名一式） |
| サイズ目安（手元実測） | 約 `561 MB` | 約 `128 MB`（同梱モデル含む） |
| 削除しても大丈夫？ | 大丈夫（`cargo clean` 可。次回ビルドのみ時間がかかる） | 大丈夫（`/Applications/tinyasr-dictation.app` へインストール済みなら動作に影響なし） |
| Git 管理 | 対象外（`.gitignore` の `/target/`） | 対象外（`.gitignore` の `/dist/`） |

- 流れとしては `cargo` / `scripts/rebuild.sh` → `target/release/tinyasr-dictation` → `scripts/package-app.sh` → `dist/tinyasr-dictation.app` →（`--install` 指定時）`/Applications/tinyasr-dictation.app` の順で組み立てられます。

---

## Q. `vendor/` ディレクトリの役割は何？

**結論**：外部の公式音声認識ライブラリ **`dkaraush/tinyasr`** のソースコードをこのリポジトリ内に **丸ごと固定同梱（ベンダーリング）** し、外部リポジトリや `crates.io` に頼らず単独でビルドできるようにするためのディレクトリです。

| ファイル・ディレクトリ | 役割 |
| :--- | :--- |
| [vendor/tinyasr/](../../vendor/tinyasr/) | 公式 `dkaraush/tinyasr`（Apache-2.0、依存クレートゼロ、約 `844 KB`）の Rust 推論ライブラリ本体（`.git/` や `models/` は除外） |
| [vendor/UPSTREAM.md](../../vendor/UPSTREAM.md) | 取り込み元リポジトリ URL・固定コミット SHA・ライセンス・コピー日の記録 |

- **参照のされ方**：ルートの [Cargo.toml](../../Cargo.toml#L8) で `tinyasr = { path = "vendor/tinyasr" }` としてローカル依存に指定している。
- **メリット**：他ディレクトリやネットワーク上の特定コミット変更に影響されず、このリポジトリ単体で常に同じバージョンを再現ビルドできる。
- **注意点**：上流の同梱コードであるため、基本的に直接書き換えず（`vendor/tinyasr/src/model.rs` の `code0` 警告なども未変更）、更新したいときは上流リポジトリの新しいコミットへ入れ替えて [vendor/UPSTREAM.md](../../vendor/UPSTREAM.md) を更新する。

### なぜ `dkaraush/tinyasr` が必要なのか

`tinyasr-dictation` 自身は **macOS 側の操作・配線役**（`Fn` キー監視・マイク録音・メニューバー・フォーカス判定・`Cmd+V` 自動貼り付け）だけを担当しており、**音声を文字に変換する頭脳（推論エンジン）** として `dkaraush/tinyasr` が不可欠です（`src/main.rs` から `Models`・`Transcription`・`Word`・`SAMPLE_RATE` 等を直接利用）。

1. **音声認識コアを丸ごと提供**：INT4 量子化 `.tzf` モデルの推論・`silero_vad.onnx` による発話区間検出・`tinypar.tpar` の段落分割・ビームサーチ／語彙バイアス（`--context`）をすべて内包している。
2. **純 Rust・依存ゼロで単一バイナリ化できる**：`ONNX Runtime` や `Python`・別プロセスを常駐させる必要がなく、そのままアプリ本体に静的リンクして軽量・高速に動かせる。
3. **完全ローカル・多言語対応**：音声を外部クラウドへ送らず、日本語・英語・中国語などをオフラインで高速認識できる。
4. **`Apache-2.0` ライセンスで同梱しやすい**：公式モデル配布元（`TelegramMessenger/TinyASR`）の `.tzf` 形式をそのまま扱える。

---

## Q. GitHub Pages の更新手順や学習資料はどこにある？

- **更新手順・運用メモ**：[README.md §6 GitHub Pages の更新手順](../../README.md#6-github-pages-の更新手順運用メモ)
- **Rust 学習教材**：[docs/rust-study/README.md](../rust-study/README.md)（公開 URL: [https://shunos-io.github.io/tinyasr-dictation/](https://shunos-io.github.io/tinyasr-dictation/)）
