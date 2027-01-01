# リリース履歴 (RELEASE_NOTES.md)

`tinyasr-dictation`（macOS 向け純 Rust Push-to-Talk 音声入力デーモン）の変更履歴です。新しい日付を先頭に記載します。

---

## 2027-01-01 (v0.1.63)

### ドキュメント追加

- [docs/faq/macos-and-troubleshooting.md](./docs/faq/macos-and-troubleshooting.md)・[docs/faq/README.md](./docs/faq/README.md)：「実行バイナリ単体へ署名」の意味・必要性（Apple Silicon の署名必須要件と TCC 権限維持）・検証する主体（`amfid` / `tccd` / `codesign` / Gatekeeper）・`rebuild.sh` と `package-app.sh` の比較を FAQ に追記。

---

## 2027-01-01 (v0.1.62)

### ドキュメント追加

- [docs/faq/macos-and-troubleshooting.md](./docs/faq/macos-and-troubleshooting.md)：Gemini Web 入力の FAQ に、修正前（`v0.1.40`〜`v0.1.59`）にできなかったこと・原因（Chrome / Obsidian の `-25212` 誤判定）・当時のログ例・修正前後の比較表を追記。

---

## 2027-01-01 (v0.1.61)

### ドキュメント追加

- [docs/faq/macos-and-troubleshooting.md](./docs/faq/macos-and-troubleshooting.md)・[docs/faq/README.md](./docs/faq/README.md)：Gemini Web ページへの直接入力の仕組み（ローカル認識 → `pbpaste` 退避 → `pbcopy` → 疑似 `Cmd+V` 送信 → 復元、および `v0.1.60` の Chrome AX 無効時フォールバック）と特徴・制約を FAQ に追記。

---

## 2027-01-01 (v0.1.60)

### バグ修正

- [src/macos.rs](./src/macos.rs)：Chrome（Gemini Web UI 等）や Obsidian のようにアクセシビリティツリーを既定で無効化しているアプリで `AXFocusedUIElement` が `kAXErrorNoValue (-25212)` を返した際、`v0.1.40` で `NotEditable` と誤判定されて `Cmd+V` 貼り付けがスキップされていた問題を修正。
  - `CoreFoundation` の `CFBooleanGetTypeID` / `CFBooleanGetValue` を追加し、`ax_copy_bool_attr()` で `AXEnhancedUserInterface` と `AXManualAccessibility` を `CFBoolean` として参照。
  - フォーカス要素欠落時（`-25212` / `-25200` / `null`）にいずれかが `Some(false)` の場合、`classify_missing_focused_element()` で `TextInputFocus::Unknown` を返し、アプリ側の内部 AX 設定を書き換えずに `Cmd+V` ＋クリップボード復元へフォールバックするように変更（ネイティブアプリ等で未設定・`Some(true)` の場合は従来どおり `NotEditable` としてコピー保持）。
  - 単体テスト `classify_missing_focused_element_falls_back_when_ax_tree_disabled` を追加。

### ドキュメント更新

- [README.md](./README.md)・[docs/faq/macos-and-troubleshooting.md](./docs/faq/macos-and-troubleshooting.md)：Chrome / Obsidian の `AXEnhancedUserInterface` / `AXManualAccessibility` が `false` 時の `Cmd+V` フォールバック挙動とトレードオフを追記。
- [docs/rust-study/09-ffi-and-unsafe.md](./docs/rust-study/09-ffi-and-unsafe.md)・[10-exercises.md](./docs/rust-study/10-exercises.md)・[13-static-lifetime.md](./docs/rust-study/13-static-lifetime.md)・[15-std-thread.md](./docs/rust-study/15-std-thread.md)・[README.md](./docs/rust-study/README.md)・[assets/flow-demo.js](./docs/rust-study/assets/flow-demo.js)：`src/macos.rs` の行番号リンクを更新。

### 検証状況

- 確認済み：`cargo clippy --no-deps --all-targets`（自クレート警告ゼロ）、`cargo test`（4/4 pass）、`./scripts/rebuild.sh`、`./scripts/package-app.sh --install`、`/Applications/tinyasr-dictation.app` 再起動（PID `69995`）。
- 未確認：実機での Chrome Gemini Web 入力欄・Obsidian への音声自動貼り付け、および Finder / デスクトップでのコピー保持（`COPY` 表示）。

---

## 2027-01-01 (v0.1.59)

### ドキュメント追加

- [docs/faq/rust-and-codebase.md](./docs/faq/rust-and-codebase.md)：`vendor/` Q&A に `dkaraush/tinyasr` が必要な理由（音声認識コア提供、純 Rust・依存ゼロで単一バイナリ化、完全ローカル・多言語、`Apache-2.0`）を追記。

---

## 2027-01-01 (v0.1.58)

### ドキュメント追加

- [docs/faq/rust-and-codebase.md](./docs/faq/rust-and-codebase.md)・[docs/faq/README.md](./docs/faq/README.md)：`vendor/` ディレクトリの役割（`dkaraush/tinyasr` の固定同梱、サイズ約 `844 KB`・依存ゼロ、`Cargo.toml` パス参照、保守上の注意点）と目次リンクを追記。

---

## 2027-01-01 (v0.1.57)

### ドキュメント追加

- [docs/rust-study/15-std-thread.md](./docs/rust-study/15-std-thread.md)：`use std::thread;`（`spawn` / `move` / `join()` / `sleep`・並列実行・`mpsc` 常駐ワーカー連携）の 3 サンプルと本アプリ内の利用箇所一覧を追加（全 3 サンプルを `rustc --edition 2024` で警告ゼロ確認済み）。
- [docs/rust-study/README.md](./docs/rust-study/README.md)・[scripts/prepare-pages.py](./scripts/prepare-pages.py) に追加。

---

## 2027-01-01 (v0.1.56)

### ドキュメント追加

- [docs/rust-study/14-worker-handle-pattern.md](./docs/rust-study/14-worker-handle-pattern.md)：実際のシナリオ（`Fn` 押下〜録音〜停止〜返信〜終了までの 5 ステップ）と、この仕組みを使う理由の比較表を日本語で追記。

---

## 2027-01-01 (v0.1.55)

### ドキュメント追加

- [docs/rust-study/14-worker-handle-pattern.md](./docs/rust-study/14-worker-handle-pattern.md)：`AudioRecorder { tx: Sender<AudioCmd> }` の仕組み（専用スレッド＋リモコン構造体パターン、ワンショット返信チャネル、`Drop`＋`JoinHandle` 自動終了）の 3 サンプルと [src/audio.rs](./src/audio.rs) 実例埋め込みを追加（全 3 サンプルを `rustc --edition 2024` で警告ゼロ確認済み）。
- [docs/rust-study/README.md](./docs/rust-study/README.md)・[scripts/prepare-pages.py](./scripts/prepare-pages.py) に追加。

---

## 2027-01-01 (v0.1.54)

### ドキュメント改善

- [docs/faq/](./docs/faq/)：`README.md` および各カテゴリ 3 ファイル（[models-and-benchmark.md](./docs/faq/models-and-benchmark.md)・[macos-and-troubleshooting.md](./docs/faq/macos-and-troubleshooting.md)・[rust-and-codebase.md](./docs/faq/rust-and-codebase.md)）に、全 20 件の質問へ直接飛べる目次（アンカーリンク付き）を追加。

---

## 2027-01-01 (v0.1.53)

### ドキュメント追加

- [docs/rust-study/13-static-lifetime.md](./docs/rust-study/13-static-lifetime.md)：`&'static str` の意味、`String` との使い分け、`const` プリセット配列、`+ 'static` の補足、`src/main.rs`（`LangPreset` / `LANG_PRESETS`）実例埋め込みを追加（全 3 サンプルを `rustc --edition 2024` で警告ゼロ確認済み）。
- [docs/rust-study/README.md](./docs/rust-study/README.md)・[scripts/prepare-pages.py](./scripts/prepare-pages.py) に追加。

---

## 2027-01-01 (v0.1.52)

### ドキュメント追加

- [docs/rust-study/12-std-fmt.md](./docs/rust-study/12-std-fmt.md)：`use std::fmt;` の意味・書き方の慣例、`fmt::Display`（`{}` / `format!` / `.to_string()`）、`write!` での数値フォーマット、独自エラー型（`enum AppError` + `std::error::Error`）の 3 サンプルを追加（すべて `rustc --edition 2024` で警告ゼロ確認済み）。
- [docs/rust-study/README.md](./docs/rust-study/README.md)・[scripts/prepare-pages.py](./scripts/prepare-pages.py) に追加。

---

## 2027-01-01 (v0.1.51)

### ドキュメント追加

- [docs/rust-study/11-derive-and-debug.md](./docs/rust-study/11-derive-and-debug.md)：`#[derive(Debug)]` の意味、`{:?}` / `{:#?}` / `dbg!`、`Display` との違い、定番セット（`Clone` / `Copy` / `PartialEq` / `Eq`）、`src/macos.rs` 実例埋め込みを追加（全 3 サンプルを `rustc --edition 2024` で警告ゼロ確認済み）。
- [docs/rust-study/README.md](./docs/rust-study/README.md)・[scripts/prepare-pages.py](./scripts/prepare-pages.py) に追加。

---

## 2027-01-01 (v0.1.50)

### ドキュメント追加

- [docs/faq/models-and-benchmark.md](./docs/faq/models-and-benchmark.md)：`Cohere Transcribe 2` の開発・公開元（Cohere / Cohere Labs、2026 年 12 月 7 日公開、Apache 2.0、2B / Nano 450M、14 言語対応）および `tinyasr` との位置づけの違いを追記。

---

## 2027-01-01 (v0.1.49)

### ドキュメント追加

- [docs/faq/models-and-benchmark.md](./docs/faq/models-and-benchmark.md)：`scripts/fetch-models.sh` で取得する各モデルのダウンロード URL（`.gz`）一覧とスキップ・保存先仕様を追記。

---

## 2027-01-01 (v0.1.48)

### ドキュメント追加

- [docs/faq/macos-and-troubleshooting.md](./docs/faq/macos-and-troubleshooting.md)：メニューバーで言語を切り替える際にデーモンは再起動されず、同一プロセス内の認識ワーカーでモデルを差し替えている仕組み（同一モデル内 `0 ms`・別モデル切替・失敗時ロールバック・録音中ガード・`last-lang` 保存）を追記。

---

## 2027-01-01 (v0.1.47)

### 構成変更

- [docs/rust-study/](./docs/rust-study/)：読む順に合わせて全 Markdown ファイルに `00-`〜`10-` の連番プレフィックスを付与（`01-control-flow.md`〜`04-option-result.md`、従来の `01`〜`06` を `05-overview-and-cargo.md`〜`10-exercises.md` へリネーム、`README.md` と `00-hello-world.md` は維持）。
- 本文の章番号表記（`第1章`〜`第6章` → `第5章`〜`第10章`）、章間リンク、[scripts/prepare-pages.py](./scripts/prepare-pages.py) を一括更新。
- ※ GitHub Pages 上の該当 10 ページの URL も新しいファイル名（`/<xx-name>.html`）へ変更されます。

---

## 2027-01-01 (v0.1.46)

### 構成変更

- [docs/rust-study/](./docs/rust-study/)：`snippets/` ディレクトリを廃止し、`control-flow.md`・`struct-enum.md`・`impl-and-methods.md`・`option-result.md` を `docs/rust-study/` 直下へ移動して階層をフラット化。
- [scripts/prepare-pages.py](./scripts/prepare-pages.py)・各章 Markdown・ルート [README.md](./README.md) の相対リンクおよび `SNIPPET_PAGES` を更新（不要になった `../../../` 変換分岐も整理）。
- ※ GitHub Pages 上の該当 4 ページ URL は `/snippets/<name>.html` から `/<name>.html` へ変更されます。

---

## 2027-01-01 (v0.1.45)

### ドキュメント追加

- [docs/faq/macos-and-troubleshooting.md](./docs/faq/macos-and-troubleshooting.md)：`scripts/package-app.sh` における各 `codesign` コマンドの役割・`rebuild.sh` との違い・配布時署名の補足を追記。

---

## 2027-01-01 (v0.1.44)

### ドキュメント追加

- [docs/faq/models-and-benchmark.md](./docs/faq/models-and-benchmark.md)：`silero_vad.onnx` が本プロジェクト内で実際にどの箇所（`src/main.rs` → `lib.rs` → `vad.rs` → `file.rs`）で使われているかの解説とソースリンクを追記。

---

## 2027-01-01 (v0.1.43)

### ドキュメント追加

- [docs/faq/models-and-benchmark.md](./docs/faq/models-and-benchmark.md)：`models/` 配下の各ファイル（`zh.tzf`・`ja.tzf`・`en-es-it-pt.tzf`・`silero_vad.onnx`・`tinypar.tpar`）の役割・サイズ・必須/任意区分・切替時の挙動を追記。

---

## 2027-01-01 (v0.1.42)

### ドキュメント追加

- [docs/faq/rust-and-codebase.md](./docs/faq/rust-and-codebase.md)：`dist/` ディレクトリと `target/` ディレクトリの違い（生成元・中身・サイズ目安・削除可否・`.gitignore`・ビルド〜インストールまでの流れ）を追記。

---

## 2027-01-01 (v0.1.41)

### ドキュメント追加

- [docs/faq/](./docs/faq/) を新規作成し、開発・利用中に出た質問・調査結果・提案を 3 カテゴリ（[models-and-benchmark.md](./docs/faq/models-and-benchmark.md)・[macos-and-troubleshooting.md](./docs/faq/macos-and-troubleshooting.md)・[rust-and-codebase.md](./docs/faq/rust-and-codebase.md)）と目次 [README.md](./docs/faq/README.md) に整理。
- ルート [README.md](./README.md) に [docs/faq/README.md](./docs/faq/README.md) へのリンクを追加。

---

## 2027-01-01 (v0.1.40)

### 追加

- [src/macos.rs](./src/macos.rs)：案 A として Accessibility API によるフォーカス判定（`NSWorkspace.sharedWorkspace.frontmostApplication` → `AXUIElementCreateApplication(pid)` → `AXFocusedUIElement` / `AXRole` / `AXValue`・`AXSelectedText` の `IsAttributeSettable`）を追加。`CfGuard`（RAII）と `0.25s` タイムアウト付き。入力欄なし（`NotEditable`）と判定したときは `Cmd+V` を送らず、認識結果をクリップボードに保持（`PasteOutcome::CopiedOnly`）。判定不能（`Unknown`）時は従来どおり `Cmd+V`＋復元。単体テスト `classify_focus_handles_editable_and_non_editable` を追加。
- [src/menubar.rs](./src/menubar.rs)・[src/main.rs](./src/main.rs)：コピーのみ実行時のメニューバー一時表示 `STATE_COPIED`（`doc.on.clipboard`＋`COPY`、`1.5` 秒表示）と世代カウンタ付き `flash_state()`（連続 `Fn` 操作時の表示上書き防止）を追加し、ログに `[paste] no editable cursor -> copied to clipboard (...)` を出力。
- [README.md](./README.md)・[docs/rust-study/](./docs/rust-study/)：カーソルなし時の動作と、`src/main.rs`・`src/macos.rs` の参照行番号を更新。

### 補足（調査結果）

- macOS 27.2.1（`26B131`）で `AXUIElementCreateSystemWide()` の `AXFocusedUIElement` / `AXFocusedApplication` が `-25204`（`CannotComplete`）を返すケースを確認したため、`frontmostApplication` の PID から `AXUIElementCreateApplication(pid)` で取得する実装とした。

### 未確認事項

- 各アプリ（VS Code / Chrome / Obsidian / iTerm2 / Finder / Preview / デスクトップ等）での実機フォーカス判定・`COPY` 表示・`v0.1.37`–`v0.1.40` の `Fn` 入力・`Cmd+V` 自動貼り付け・英語モデル実機精度・M1 2020 実機計測は **未確認**。

---

## 2027-01-01 (v0.1.39)

### ドキュメント追加

- [README.md](./README.md)：macOS 27.2.1（`26B131`）でマイク終了時に `ControlCenter` のオレンジ色インジケータが一瞬カメラアイコンへ切り替わってフェードアウトする既知の OS 側表示挙動を追記（本アプリはカメラ権限・カメラ API 未使用、Apple 標準のボイスメモでも同様に再現）。

---

## 2027-01-01 (v0.1.38)

### 整理・テスト追加

- [src/audio.rs](./src/audio.rs)：`append_mono_f32` / `append_mono_i16` / `append_mono_u16` の 3 関数をジェネリクス＋クロージャ版 `append_mono<T: Copy>(..., to_f32: impl Fn(T) -> f32)` に統合。
- [src/audio.rs](./src/audio.rs)：ステレオ `i16` / `f32` / `u16` のモノラル平均・クランプを検証する単体テスト `append_mono_averages_stereo_and_clamps` を追加。
- [docs/rust-study/](./docs/rust-study/)：第 3 章・第 6 章（課題 1 完了反映）・`README.md`・`flow-demo.js`・`control-flow.md` の `src/audio.rs` 参照リンクを更新。

### 未確認事項

- `append_mono` 統合後の実機マイク録音・音声認識・`Cmd+V` 自動貼り付け・M1 2020 実機計測は **未確認**。

---

## 2027-01-01 (v0.1.37)

### 整理・リファクタリング

- [src/macos.rs](./src/macos.rs)：未使用だった `run_fn_key_listener()`（`#[allow(dead_code)]`）と `CFRunLoopRun()` FFI 宣言を削除し、`install_fn_key_listener()` をコールバック渡し（`FnMut(HotkeyEvent)`）へ変更（`listenOnly`・自動再有効化・`keycode == 63` は維持）。
- [src/main.rs](./src/main.rs)：キーイベント中継スレッド・中継チャネル（`hk_tx` / `hk_rx`）を廃止し、`install_fn_key_listener` から直接 `WorkerEvent::Hotkey` を送信。`default_asset_path()` の `manifest_rel` を必要時のみ生成し、`ensure_parent_dir()` を共通化。
- [src/menubar.rs](./src/menubar.rs)：`set_active_lang_and_state()` を追加して言語切替完了時の UI 更新を 1 回へ集約。`idle_title` を待機時のみ生成するよう変更し、言語配列長 `4` のハードコードをスライス / `Vec` 化。
- `cargo clippy --no-deps --all-targets` の指摘（`type_complexity` 1 件・`collapsible_if` 4 件）を解消（`tinyasr-dictation` 側の警告ゼロ）。
- [docs/rust-study/](./docs/rust-study/)：行番号シフトに合わせて `src/main.rs`・`src/macos.rs` の参照リンクを更新。

### 未確認事項

- コールバック化・UI 更新集約後の実機 `Fn` 入力・手動言語切替・`Cmd+V` 自動貼り付け・`ja.tzf` / `en-es-it-pt.tzf` 実機精度および `tinypar.tpar` 併用・M1 2020 計測は **未確認**。

---

## 2027-01-01 (v0.1.36)

### 追加

- [scripts/fetch-models.sh](./scripts/fetch-models.sh)・[scripts/package-app.sh](./scripts/package-app.sh)：日本語モデル `ja.tzf`（`ja` / `ja-Hira` / `ja-Kana`）および英語を含む多言語パック `en-es-it-pt.tzf`（`en` / `es` / `it` / `pt`）を取得・`.app` バンドルへ同梱。
- [src/main.rs](./src/main.rs)・[src/menubar.rs](./src/menubar.rs)：メニューバーから **中国語（簡体字）／中国語（繁体字）／日本語／英語** を手動切替できる機能（ネイティブチェックマーク、メニューバー上の言語タグ `中` / `繁` / `日` / `EN`、選択言語の記憶 `~/Library/Application Support/tinyasr-dictation/last-lang`、モデル切替時の `STATE_LOADING` 表示）を追加。
- [README.md](./README.md)：同梱モデル・言語切替手順を更新。

### 未確認事項

- メニューバーからの手動言語切替動作、日本語（`ja.tzf`）・英語（`en-es-it-pt.tzf`）の実機認識精度・`tinypar.tpar` との併用・M1 2020 実機計測は **未確認**。

---

## 2027-01-01 (v0.1.35)

### 追加

- [src/menubar.rs](./src/menubar.rs)：外部クレートゼロ（`AppKit` / `libobjc` の FFI＋SF Symbols＋`dispatch_async_f`）で右上メニューバー常駐アイコン（`NSStatusItem`）を実装。待機（`mic`）・録音中（`mic.fill` + `REC`）・認識中（`waveform` + `...`）・権限不足（`exclamationmark.triangle`）を表示し、メニューから「ログを開く」「アクセシビリティ設定を開く」「終了（`Cmd+Q`）」が可能。
- [src/macos.rs](./src/macos.rs)：`install_fn_key_listener()` ＋ `FnKeyTapGuard`（`Drop` で `CFRelease`）へ分割し、`NSApplication.run()` と同一のメイン `CFRunLoop` で `CGEventTap` を安全に共存（`listenOnly`・再有効化・`keycode == 63` は維持）。
- [src/main.rs](./src/main.rs)・[README.md](./README.md)：録音・認識・待機・権限不足時のメニューバー状態連携と使い方ドキュメントを更新。
- [docs/rust-study/](./docs/rust-study/)：`src/main.rs`・`src/macos.rs` の行番号変更と `FnKeyTapGuard` 導入に合わせて参照リンク・解説を更新。

### 確認済み（直前の実機ログ）

- `LC_CTYPE=UTF-8` 修正版で 3 連続の音声認識（`3.15s -> 99.9ms`・`2.88s -> 80.0ms`・`3.51s -> 91.4ms`）および新メニューバー版の起動（`load=155.3 ms`・生存確認）を確認。

### 未確認事項

- 右上メニューバーアイコンの描画・状態切替・メニュー操作、および修正後の実機 `Cmd+V` 自動貼り付け動作・M1 2020 実機計測は **未確認**。

---

## 2027-01-01 (v0.1.34)

### 修正

- [src/macos.rs](./src/macos.rs)：Finder / Applications 起動時（`LANG` / `LC_CTYPE` 未設定）に `pbcopy` / `pbpaste` が UTF-8 文字列を無言でドロップして（終了コード `0` のまま空貼り付けになる）問題を修正するため、`LC_CTYPE=UTF-8` を明示指定。また `post_cmd_v()` で `key_down` と `key_up` の間に `10ms` の間隔を追加。

### 確認済み（実機ログ）

- `/Applications/tinyasr-dictation.app` からの起動、同梱モデルロード（`192.6 ms`）、`Fn` キー押下検知、ローカル音声認識（`5.18s -> 99.7ms, 52.0x`）を確認。

### 未確認事項

- `LC_CTYPE=UTF-8` 修正後の実機 `Cmd+V` 自動貼り付け動作および M1 2020 実機計測は引き続き **未確認**。

---

## 2027-01-01 (v0.1.33)

### 追加

- [AGENTS.md](./AGENTS.md)：「5. 個人情報・機密チェック（Commit / Push 前必須）」を追加（Public リポジトリ向けに禁止パターン、ステージ済み diff 検査コマンド、`noreply` 作成者メール確認手順を明文化）。

---

## 2027-01-01 (v0.1.32)

### 追加

- [scripts/package-app.sh](./scripts/package-app.sh)：`dist/tinyasr-dictation.app`（`--install` で `/Applications/tinyasr-dictation.app` へ配置）を組み立て・固定署名するスクリプトを追加（`LSUIElement = true`、`NSMicrophoneUsageDescription`、`Contents/Resources/models/` 同梱）。
- [src/main.rs](./src/main.rs)：`default_asset_path()` に `.app/Contents/Resources/models/` 探索を追加し、非 TTY 起動時（Finder / Applications 起動）にログおよびエラーを `~/Library/Logs/tinyasr-dictation.log` へ追記する処理を追加。
- [.gitignore](./.gitignore)：`/dist/` を追加。
- [README.md](./README.md)：「5. Applications から起動（`.app` バンドル化・Step 1）」を追加（Pages 運用メモを `6.` に変更）。
- [docs/rust-study/](./docs/rust-study/)：`src/main.rs` の行番号変更に合わせて学習章・スニペット・`flow-demo` のソース参照リンクを更新。

### 未確認事項

- `/Applications/tinyasr-dictation.app` からの実起動・マイク許可ダイアログ・`Fn` キー入力・`Cmd+V` 自動貼り付け・M1 2020 実機計測は引き続き **未確認**。

---

## 2027-01-01 (v0.1.31)

### 追加

- [docs/rust-study/snippets/control-flow.md](./docs/rust-study/snippets/control-flow.md)：Issue [#3](https://github.com/shunos-io/tinyasr-dictation/issues/3) に対応し、`if / else if / else` と `match` の各サンプルコードが何をしているかを解説する表と実行結果を追加。

---

## 2027-01-01 (v0.1.30)

### 変更

- [scripts/prepare-pages.py](./scripts/prepare-pages.py)・[docs/rust-study/assets/custom.css](./docs/rust-study/assets/custom.css)・[docs/rust-study/README.md](./docs/rust-study/README.md)：`導入` 配下の `Hello, world! と基本の実行` と 4 つのスニペット項目のネストを解除し、すべて同じ左インデント位置に揃えた。

---

## 2027-01-01 (v0.1.29)

### 変更

- [scripts/prepare-pages.py](./scripts/prepare-pages.py)・[docs/rust-study/assets/custom.css](./docs/rust-study/assets/custom.css)：サイドバー目次から `第0章:`〜`第6章:` の接頭辞を削除し、不要になった `docs/rust-study/assets/toc-format.js` と `.toc-chap` / `.toc-sub` スタイルを整理（`Hello, world!` 配下スニペットのインデントは `1.1em` に調整）。

---

## 2027-01-01 (v0.1.28)

### 修正

- [.github/workflows/pages.yml](./.github/workflows/pages.yml)：mdBook が生成する `toc.js` の参照にも `?v=<SHA-256先頭8桁>` を自動付与し、GitHub Pages の `max-age=600` キャッシュで古いサイドバー目次が残る問題を解消。

---

## 2027-01-01 (v0.1.27)

### 変更

- [docs/rust-study/assets/custom.css](./docs/rust-study/assets/custom.css)：`ol.chapter .section` の `padding-inline-start` を `.toc-sub` と同じ `0.9em` に揃え、`第0章` 配下の `Hello, world! と基本の実行` と 4 つの文法スニペット項目が同じインデント位置に揃うよう調整。
- [docs/rust-study/README.md](./docs/rust-study/README.md)：見出しから不要な `・文法スニペット集` を削除。

---

## 2027-01-01 (v0.1.26)

### 変更

- [scripts/prepare-pages.py](./scripts/prepare-pages.py)・[docs/rust-study/README.md](./docs/rust-study/README.md)：文法スニペット集（4 ページ）を別パートではなく `第0章: Hello, world! と基本の実行` の子項目としてネスト表示するよう整理。

---

## 2027-01-01 (v0.1.25)

### 追加

- [docs/rust-study/snippets/impl-and-methods.md](./docs/rust-study/snippets/impl-and-methods.md)：`impl` の解説・最小サンプル 3 本（関連関数 `new` と `&self` / `&mut self`、`enum` への `impl`、`impl Drop for ...`）を追加（すべて Rust Playground 編集・実行対応）。
- [scripts/prepare-pages.py](./scripts/prepare-pages.py)・[docs/rust-study/README.md](./docs/rust-study/README.md)・[struct-enum.md](./docs/rust-study/snippets/struct-enum.md)・[option-result.md](./docs/rust-study/snippets/option-result.md)：目次・前後ナビゲーションリンクを更新。

---

## 2027-01-01 (v0.1.24)

### 変更

- [docs/rust-study/assets/toc-format.js](./docs/rust-study/assets/toc-format.js)・[custom.css](./docs/rust-study/assets/custom.css)・[scripts/prepare-pages.py](./scripts/prepare-pages.py)：サイドバー目次の `第N章: ...` 項目を 2 行表示（1 行目：`第N章`、2 行目：インデント付きフルタイトル）に整形し、各章の正式タイトルを復元。

---

## 2027-01-01 (v0.1.23)

### 修正

- [scripts/prepare-pages.py](./scripts/prepare-pages.py)・[docs/rust-study/assets/custom.css](./docs/rust-study/assets/custom.css)：GitHub Pages サイドバー目次の見栄えを改善（孤立していた「はじめに」を `# 導入` グループ内へ移動、各章タイトルを短縮して途中改行を抑制、mdBook 自動連番 `1.`〜`10.` と `第0章`〜`第6章` の二重番号を非表示化、パート見出しに区切り線と余白を追加）。

---

## 2027-01-01 (v0.1.22)

### 修正

- [scripts/prepare-pages.py](./scripts/prepare-pages.py)：mdBook の `[output.html.playground]` で `editable = true` / `runnable = true` / `copyable = true` を有効化し、`fn main()` を含む独立 `rust` コードブロックをビルド時に `rust,editable` へ変換して、GitHub Pages 上でその場編集・実行できるように修正（実ソースの折りたたみ引用ブロックは `rust,noplayground` を付与して読み取り専用のまま維持）。

---

## 2027-01-01 (v0.1.21)

### 追加

- [docs/rust-study/00-hello-world.md](./docs/rust-study/00-hello-world.md)：`Hello, world!`・`let` / `let mut`・関数・手元 `cargo run` 手順をまとめた第0章（全サンプル Rust Playground 実行対応）を追加。
- [docs/rust-study/snippets/](./docs/rust-study/snippets/)：文法単位の逆引きスニペット集（`control-flow.md`：`if` / `match`、`struct-enum.md`、`option-result.md`）を追加し、本編（第2・3章）および実ソース行と相互リンク。
- [scripts/prepare-pages.py](./scripts/prepare-pages.py)：`SUMMARY.md` を 3 部構成（`第0部: 基礎` / `本編` / `文法スニペット集`）に整理し、`snippets/` 配下の `../../../` リンク変換に対応。
- [docs/rust-study/assets/inline-questions.js](./docs/rust-study/assets/inline-questions.js)：`sourceFileHint()` が `snippets/*.html` のソースパス（`docs/rust-study/snippets/*.md`）を正しく推定するよう修正。
- [docs/rust-study/README.md](./docs/rust-study/README.md)・[README.md](./README.md)：目次構成と新章／スニペット追加手順を更新。

---

## 2027-01-01 (v0.1.20)

### 追加

- [docs/rust-study/02-cli-and-errors.md](./docs/rust-study/02-cli-and-errors.md)：Issue [#2](https://github.com/shunos-io/tinyasr-dictation/issues/2) の質問に対応し、`1. 設定をまとめる struct Config` に Rust Playground で実行できる `struct Config` のサンプルコード（省略記法・`Option<PathBuf>` の `if let Some` 分岐・`Vec<String>`・`#[derive(Debug)]`）を追加。

---

## 2027-01-01 (v0.1.19)

### 追加

- [docs/rust-study/03-audio-and-generics.md](./docs/rust-study/03-audio-and-generics.md)：Issue [#1](https://github.com/shunos-io/tinyasr-dictation/issues/1) の質問に対応し、`1. match によるサンプル形式の分岐` に `match` の最小サンプルコード（網羅性チェック・式として値を返す・`break` 不要・`src/audio.rs` との対応）を追加。

---

## 2027-01-01 (v0.1.18)

### 修正

- [scripts/prepare-pages.py](./scripts/prepare-pages.py)：`additional-css` / `additional-js` の出力ファイル名に内容ハッシュ（SHA-256 先頭 8 桁）を付与し、GitHub Pages の `max-age=600` キャッシュで古い CSS/JS が残る問題を解消。
- [docs/rust-study/assets/inline-questions.css](./docs/rust-study/assets/inline-questions.css)：mdBook 基準（`1rem = 10px`）に合わせて `.iq-panel` を `1.5rem`、`.iq-add-btn` を `1.8rem`（`32×32px`・バッジ時 `1.28rem`）で統一し、`h2` / `h3` / `p` / `li` どこに置いても同じサイズで読みやすく表示されるよう調整。

---

## 2027-01-01 (v0.1.17)

### 修正

- [docs/rust-study/assets/inline-questions.css](./docs/rust-study/assets/inline-questions.css)・[code-embed.css](./docs/rust-study/assets/code-embed.css)・[flow-demo.css](./docs/rust-study/assets/flow-demo.css)・[custom.css](./docs/rust-study/assets/custom.css)：mdBook 既定の `html { font-size: 62.5% }`（`1rem = 10px`）により小さく表示されていた単位を `rem` から `em`（親フォント基準）へ修正し、段落横 `+` ボタン・質問パネル・折りたたみ見出し・コメント注記を読みやすいサイズに拡大。`h1` の `text-wrap: balance` を外してカタカナ語の途中改行（`スライ / ス` 等）を抑制。

---

## 2027-01-01 (v0.1.16)

### 追加

- [docs/rust-study/assets/inline-questions.css](./docs/rust-study/assets/inline-questions.css)・[docs/rust-study/assets/inline-questions.js](./docs/rust-study/assets/inline-questions.js)：GitHub Pages 各段落（`h2` / `h3` / `p` / `li` / `blockquote` / `table`）の横に `+` 質問ボタンを追加。インライン入力欄からページ名・ソース候補・見出し・段落 ID・引用文付きの GitHub Issue（`study-question` ラベル）作成画面を開け、未対応 Issue がある段落は `💬 件数` バッジとリンクを自動表示。
- [scripts/prepare-pages.py](./scripts/prepare-pages.py)：`inline-questions.css` / `inline-questions.js` を `additional-css` / `additional-js` に登録。
- [README.md](./README.md)：運用メモの `docs/rust-study/assets/` 説明へ `inline-questions.*` を追記。

---

## 2027-01-01 (v0.1.15)

### 追加

- [docs/rust-study/assets/comments.js](./docs/rust-study/assets/comments.js)：GitHub Pages 各ページ末尾に **Utterances**（GitHub Issues 連動、`study-question` ラベル）のコメント欄を埋め込み（mdBook のライト／ダークテーマ切り替えに連動、`index.html` と `/` の Issue 重複を正規化で防止）。
- [docs/rust-study/assets/custom.css](./docs/rust-study/assets/custom.css)：コメント欄の区切り線・余白スタイルを追加。
- [scripts/prepare-pages.py](./scripts/prepare-pages.py)：`comments.js` を `additional-js` に登録。
- [README.md](./README.md)：運用メモに `comments.js` / `custom.css` の説明と `gh issue list --label study-question` 確認コマンドを追加。
- GitHub リポジトリに `study-question` ラベルを作成。

### 備考

- 初回投稿前に [Utterances GitHub App](https://github.com/apps/utterances) を `shunos-io/tinyasr-dictation` リポジトリのみにインストールする必要があります。

---

## 2027-01-01 (v0.1.14)

### 追加

- [docs/rust-study/03-audio-and-generics.md](./docs/rust-study/03-audio-and-generics.md)：冒頭に `16kHz`（サンプリングレート）・`mono`（モノラル）・`Vec<f32>`（`-1.0`〜`1.0` 正規化波形）の補足説明を追加。

---

## 2027-01-01 (v0.1.13)

### 追加

- [docs/rust-study/01-overview-and-cargo.md](./docs/rust-study/01-overview-and-cargo.md)：「4. モジュール宣言（`mod` と `use`）」に、`クレート（crate）` の補足説明（バイナリ／ライブラリクレート・外部クレート・`crate::` の意味）を追加。

---

## 2027-01-01 (v0.1.12)

### 追加

- [docs/rust-study/assets/custom.css](./docs/rust-study/assets/custom.css)：GitHub Pages（mdBook）向けに `Inter` + `Noto Sans JP` + `JetBrains Mono`（Google Fonts）を適用し、日本語の行間（`1.75`）・箇条書き余白・インラインコードの枠と背景（ライト／ダーク対応）・見出し／本文の折り返しバランス（`balance` / `pretty`）を調整。
- [scripts/prepare-pages.py](./scripts/prepare-pages.py)：`custom.css` を `additional-css` の先頭に追加。

---

## 2027-01-01 (v0.1.11)

### 追加

- [.markdownlint.json](./.markdownlint.json)：VS Code / `markdownlint-cli2` 共通設定を追加（`MD013` 無効、`MD024` は `siblings_only: true`、`MD033` 無効、`MD022` / `MD032` 等の空行・構文ルールは維持）。
- [AGENTS.md](./AGENTS.md)：Markdown 編集後に `npx -y markdownlint-cli2 "*.md" "docs/**/*.md"` を通すルールを追加。

### 修正

- `RELEASE_NOTES.md`・`docs/rust-study/01-overview-and-cargo.md`・`docs/rust-study/06-exercises.md` の `markdownlint` 指摘（32 件：`MD022` / `MD031` / `MD032`）を解消。

---

## 2027-01-01 (v0.1.10)

### 追加

- [README.md](./README.md)：「5. GitHub Pages の更新手順（運用メモ）」を追加（自動更新対象パス・関連ファイル役割・確認コマンド・新章追加時の手順）。

---

## 2027-01-01 (v0.1.9)

### 追加

- [docs/rust-study/01-overview-and-cargo.md](./docs/rust-study/01-overview-and-cargo.md)：「4. モジュール宣言（`mod` と `use`）」に、`mod`（ファイル組み込み）と `use`（短い名前での参照）の簡単な説明を追加。

---

## 2027-01-01 (v0.1.8)

### 変更

- [docs/rust-study/01-overview-and-cargo.md](./docs/rust-study/01-overview-and-cargo.md)：「4. モジュール宣言（`mod` と `use`）」の箇条書きを、`3. Cargo.toml を読む` と同じ表形式（`コード` / `行` / `役割`、`L1` 等の短縮リンク表記）へ整理。

---

## 2027-01-01 (v0.1.7)

### 追加

- [scripts/prepare-pages.py](./scripts/prepare-pages.py)・[docs/rust-study/assets/code-embed.css](./docs/rust-study/assets/code-embed.css)・[docs/rust-study/assets/code-embed.js](./docs/rust-study/assets/code-embed.js)：GitHub Pages ビルド時に第1〜5章の全 `参照:` 行（19 箇所）の直下へ、実ソースから該当行を自動抽出した折りたたみ `<details>` コードブロック（シンタックスハイライト＋行番号ガター＋コピーボタン対応、ライト／ダークテーマ対応）を埋め込み表示するよう対応。
- [.github/workflows/pages.yml](./.github/workflows/pages.yml)：`Cargo.toml` / `src/**` 変更時にも GitHub Pages を自動再ビルドするよう `paths:` を追加。

---

## 2027-01-01 (v0.1.6)

### 追加

- [docs/rust-study/01-overview-and-cargo.md](./docs/rust-study/01-overview-and-cargo.md)：Rust（`rustc` / `rustup`）と `cargo` の関係（Mermaid 図・他言語対応表・主要サブコマンド）および Mac への導入手順（`xcode-select`・`rustup`・動作確認・`edition = "2024"` の要件）を追加し、見出し番号を整理。

---

## 2027-01-01 (v0.1.5)

### 変更

- [docs/rust-study/assets/flow-demo.html](./docs/rust-study/assets/flow-demo.html)：シミュレーション注記文言を「※ 英語モデル（`--model models/en.tzf`）利用時の動作イメージです。」のみに簡略化。

---

## 2027-01-01 (v0.1.4)

### 追加

- [docs/rust-study/assets/flow-demo.html](./docs/rust-study/assets/flow-demo.html)・`flow-demo.css`・`flow-demo.js`：バイナリ起動 → `Fn` 押下 → 英語発話 → 解放・リサンプリング → 認識・`Cmd+V` 自動貼り付け・クリップボード復元 → 終了の 6 ステップを再生/一時停止・ステップ送りできるインタラクティブ動作シミュレーション（ライト/ダークテーマ対応、`prefers-reduced-motion` 対応）を追加。
- [scripts/prepare-pages.py](./scripts/prepare-pages.py)：`docs/rust-study/assets/` のコピーと、`README.md` の `<!-- FLOW_DEMO -->` への埋め込み注入（ソースリンクの GitHub URL 自動変換、`additional-css`/`additional-js` 登録）を追加。

### 備考

- デモ内の英語発話・`[asr] (sample)` 表示は **動作イメージ（シミュレーション）** です。既定の `models/` は `zh.tzf` のみで、実機での `Fn` キー入力・`Cmd+V` 自動貼り付け・推論時間は引き続き **未確認** です。

---

## 2027-01-01 (v0.1.3)

### 変更

- [docs/rust-study/README.md](./docs/rust-study/README.md)：「全体データフロー」に、バイナリ起動から `Fn` キー押下・録音・停止・認識・`Cmd+V` 自動貼り付け・終了までの日本語ステップ解説（ソース該当行リンク付き）を追加。

---

## 2027-01-01 (v0.1.2)

### 追加（GitHub 公開 & GitHub Pages 自動配信）

- [scripts/prepare-pages.py](./scripts/prepare-pages.py)：`docs/rust-study/` を `mdBook` 形式へ変換し、相対ソースリンク（`../../src/...#L..`）を GitHub の該当行 URL（`shunos-io/tinyasr-dictation/blob/main/...`）へ自動変換、GitHub Alerts と Mermaid 図にも対応。
- [.github/workflows/pages.yml](./.github/workflows/pages.yml)：`main` への Push 時に `docs/rust-study/` を `mdBook` でビルドし GitHub Pages へ自動デプロイするワークフローを追加。
- [.gitignore](./.gitignore)：ビルド用一時ディレクトリ `/.pages-build/` を除外対象に追加。
- [README.md](./README.md)：GitHub Pages 公開 URL（`https://shunos-io.github.io/tinyasr-dictation/`）を追記。

---

## 2027-01-01 (v0.1.1)

### 変更（`tinyasr-eval` からの独立化）

- [Cargo.toml](./Cargo.toml)：`tinyasr` の参照先を `../tinyasr-eval/vendor/tinyasr` から同梱の `vendor/tinyasr` へ変更。
- `vendor/tinyasr/`：公式 `dkaraush/tinyasr`（コミット `388ffb2eb7d3ba39d9c6b39272f2d6a47b1dc454`、Apache-2.0、`.git/` 除外）をリポジトリ内に同梱し、[vendor/UPSTREAM.md](./vendor/UPSTREAM.md) を追加。
- [src/main.rs](./src/main.rs)：`default_asset_path()` から `../tinyasr-eval/models` 参照を削除し、`models/`（＋環境変数 `TINYASR_MODELS_DIR`）のみを参照するよう変更。
- [scripts/fetch-models.sh](./scripts/fetch-models.sh)：公式 Hugging Face から `zh.tzf` / `silero_vad.onnx` / `tinypar.tpar` を `models/` へ取得・展開するスクリプトを追加（ローカル `models/` へ配置済み）。
- [.gitignore](./.gitignore)：`/target/` と `/models/*.tzf` / `*.onnx` / `*.tpar` / `*.gz` を除外対象として追加。
- [AGENTS.md](./AGENTS.md) / [README.md](./README.md) / [docs/rust-study/](./docs/rust-study/README.md)：独立構成に合わせて説明とソース行リンクを更新。

---

## 2027-01-01 (v0.1.0)

### 追加

- [docs/rust-study/](./docs/rust-study/README.md)：`tinyasr-dictation` の実装を題材にした章別 Rust 学習ドキュメント（第1章〜第6章・全ソース行リンク付き）を新規追加。
- **Phase 1 MVP 初回実装**
  - [Cargo.toml](./Cargo.toml)：`tinyasr`（`../tinyasr-eval/vendor/tinyasr` 参照）と `cpal = "0.15"` のみの最小構成。
  - [src/audio.rs](./src/audio.rs)：専用スレッド上で `cpal` 入力ストリームを管理（録音中のみマイクオープン）。`f32` / `i16` / `u16`・マルチチャンネル入力をモノラル平均化し、線形補間で 16kHz へリサンプリング（単体テスト付き）。
  - [src/macos.rs](./src/macos.rs)：
    - listen-only `CGEventTap` による `Fn` キー（`kVK_Function = 63` + `kCGEventFlagMaskSecondaryFn`）監視。矢印キー等の誤爆を除外し、他修飾キー併用時はスキップ。タイムアウト無効化（`kCGEventTapDisabledByTimeout` / `ByUserInput`）時の自動再有効化に対応。
    - `AXIsProcessTrusted()` によるアクセシビリティ権限確認。
    - `pbpaste` / `pbcopy` + `CGEventPost`（`Cmd+V`）による貼り付けおよびプレーンテキスト退避・復元。
  - [src/main.rs](./src/main.rs)：
    - モデル常駐ロード・起動時言語コード検証・`--min-ms` 短押し無視・`--no-paste` デバッグ出力・`--check-permissions`・`--context` / `--context-file`（`set_context_phrases` ホットワード指定）。
    - `../tinyasr-eval/models/` を自動探索するためどの作業ディレクトリから起動しても既定モデルを検出可能。
  - [scripts/rebuild.sh](./scripts/rebuild.sh)：release ビルド＋`Apple Development` 証明書／固定 identifier（`com.tinyasr.dictation`）署名・検証スクリプト。
  - [AGENTS.md](./AGENTS.md) / [README.md](./README.md) を整備。

### 変更

- [README.md](./README.md)：「2. 初回設定（macOS）」に、アクセシビリティ／マイク設定画面を一発で開く `open "x-apple.systempreferences:..."` コマンド、`open -R` でのバイナリ表示、左メニュー直下の「アクセシビリティ」との取り違え注意、権限の用途・確認手順・ターミナル起動時の補足を追記。

### 既知の制限・未確認事項

- クリップボード退避・復元はプレーンテキスト（`pbpaste` / `pbcopy`）のみ対応（画像等の非テキスト内容は保持されません）。
- 実機でのアクセシビリティ / マイク権限付与後の `Fn` キー長押し録音・`Cmd+V` 自動貼り付け・M1 MacBook Pro（2020）実測性能は未確認。
