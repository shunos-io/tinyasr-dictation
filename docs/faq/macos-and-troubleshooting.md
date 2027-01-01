# macOS 設定・トラブルシューティング・運用 FAQ

[FAQ 目次](./README.md) / [README.md](../../README.md)

## 目次

- [Q. スピーチ機能（macOS 標準の音声入力など）を Off にしたい](#q-スピーチ機能macos-標準の音声入力などを-off-にしたい)
- [Q. `Fn` を押すと「文字起こしできませんでした。クリックして音声を再送信…」が出る。Gemini の機能？Off にしたい](#q-fn-を押すと文字起こしできませんでしたクリックして音声を再送信が出るgemini-の機能off-にしたい)
- [Q. 入力が終わって `Fn` を離した際にカメラのマークが一瞬表示される。なぜ？](#q-入力が終わって-fn-を離した際にカメラのマークが一瞬表示されるなぜ)
- [Q. カーソルがどこにもない時に認識テキストをクリップボードへコピーしたい](#q-カーソルがどこにもない時に認識テキストをクリップボードへコピーしたい)
- [Q. どうやってしゃべった内容を直接 Gemini のウェブページに反映した？](#q-どうやってしゃべった内容を直接-gemini-のウェブページに反映した)
- [Q. 出力ログが膨大にならないように対策したい](#q-出力ログが膨大にならないように対策したい)
- [Q. `scripts/package-app.sh` の `codesign` コマンドの役割は何？](#q-scriptspackage-appsh-の-codesign-コマンドの役割は何)
- [Q. 「実行バイナリ単体へ署名」ってどういう意味？なぜ必要？だれが見る？](#q-実行バイナリ単体へ署名ってどういう意味なぜ必要だれが見る)
- [Q. メニューバーで言語を切り替えるとデーモンは再起動される？](#q-メニューバーで言語を切り替えるとデーモンは再起動される)

---

## Q. スピーチ機能（macOS 標準の音声入力など）を Off にしたい

**結論**：`Fn` / `🌐` キーを `tinyasr-dictation` 専用にするには、システム設定のキーボード画面から標準音声入力と `🌐` キー割り当てを Off にします。

1. `システム設定` → `キーボード` → **音声入力** を **OFF**
2. 同じ画面の **「🌐 キーを押して」** を **「何もしない」**（英語 UI: `Do Nothing`）へ変更

ターミナルから `🌐` キー割り当てのみ変更する場合（反映に再ログインが必要な場合あり）：

```zsh
# 0 = 何もしない / 1 = 入力ソース変更 / 2 = 絵文字と記号 / 3 = 音声入力を開始
defaults write com.apple.HIToolbox AppleFnUsageType -int 0
```

その他の機能：

- **Siri**：`システム設定` → `Apple Intelligence と Siri`（または `Siri`）→ OFF
- **音声コントロール**：`システム設定` → `アクセシビリティ` → `音声コントロール` → OFF
- **読み上げコンテンツ**：`システム設定` → `アクセシビリティ` → `読み上げコンテンツ` → 各スイッチを OFF
- **`tinyasr-dictation` 自体**：メニューバーアイコン → `TinyASR Dictation を終了`

---

## Q. `Fn` を押すと「文字起こしできませんでした。クリックして音声を再送信…」が出る。Gemini の機能？Off にしたい

**結論**：はい、**Google Gemini Mac アプリ（`Gemini.app`）の「どこでも音声入力」機能** です（アプリ内リソース `STREAM_TO_CURSOR_TOAST_NO_TRANSCRIPTION_WITH_AUDIO_ERROR` と文言一致）。既定のショートカットが `Fn` キー長押しのために `tinyasr-dictation` と競合します。

### Off にする手順

1. **Gemini** アプリを開き、メニューバー **Gemini → 設定…**（`Cmd + ,`）を開く
2. **どこでも音声入力**（または **Voice** / ショートカット設定）を開く
3. **「どこでも音声入力」を OFF** にするか、以下のショートカットの `Fn` 割り当てを解除・変更する
   - 「話しながら長押し」のキーボード ショートカット
   - 「タップして音声入力開始」のキーボード ショートカット
   - （設定されていれば）「常に Gemini を呼び出すキーボード ショートカット」

画面に出ているピル表示は左の `×` ボタンで閉じられます。あわせて macOS 標準の `🌐` キー設定（`AppleFnUsageType`）や `superwhisper.app` 等の常駐音声入力アプリとの重複も確認してください。

---

## Q. 入力が終わって `Fn` を離した際にカメラのマークが一瞬表示される。なぜ？

**結論**：**macOS 27.2.1（`26B131`）の `ControlCenter` 側の表示バグ／挙動** です。`tinyasr-dictation` はカメラを一切使用していません。

### 確認済みの事実

- **画面収録フレーム確認**：`Fn` 押下中は左側に **`[オレンジのマイク]`** が表示され、`Fn` を離した瞬間に **同じオレンジピルの中身だけが `マイク` → `カメラ` に切り替わって約 `0.2` 秒かけてフェードアウト** していた（緑のカメラ使用ランプではない）。
- **ログ確認**：`appleh13camerad` / `cameracaptured` / `avconferenced` の起動・アクセスログは 0 件。`ControlCenter` の記録も `mic:com.tinyasr.dictation` のみで、`Fn` 解放と同時に解除されていた。
- **コード・権限**：`src/`・`scripts/` にカメラ／画面収録 API は存在せず、`Info.plist` にも `NSCameraUsageDescription` はない。
- **切り分け**：`killall ControlCenter` 実行後も再現し、**Apple 標準のボイスメモでも同じ現象が再現** したため OS 側の挙動と確定。

※ 詳細は [README.md](../../README.md#5-applications-から起動メニューバー常駐-app) の既知の OS 側表示挙動にも記載済み。

---

## Q. カーソルがどこにもない時に認識テキストをクリップボードへコピーしたい

**結論**：**案 A（Accessibility API で編集可能な入力欄の有無を自動判定）** を `v0.1.40` で実装済みです（[src/macos.rs](../../src/macos.rs)）。

### 比較した 3 案

| 案 | 方式 | 特徴 |
| :--- | :--- | :--- |
| **案 A（採用・実装済み）** | 前面アプリのフォーカス要素を AX API で確認し、非入力欄なら `Cmd+V` せずクリップボードへ保持（判定不能時は従来どおり `Cmd+V`） | 追加権限なし・自動で切り替わる。`COPY` をメニューバーに約 `1.5` 秒表示 |
| 案 B | メニューバーに「直前のテキストをコピー」と「貼り付け／コピーのみ」切替を追加 | 誤判定ゼロだが手動操作が必要 |
| 案 C | 案 A ＋ 案 B のハイブリッド | 取りこぼし対策の保険付き |

### macOS 27.2.1 での実装上の注意点

- `AXUIElementCreateSystemWide()` への `AXFocusedUIElement` / `AXFocusedApplication` 取得が `-25204`（`CannotComplete`）を返すケースを確認したため、`NSWorkspace.sharedWorkspace.frontmostApplication` の PID から `AXUIElementCreateApplication(pid)` で取得する実装にした。
- 実測ログ例：
  - VS Code（入力欄）：`AXRole = AXTextField`、`AXValue` / `AXSelectedText` が編集可能
  - iTerm2：`AXRole = AXTextArea`、`AXValue` が編集可能
  - Finder（リネーム外）：`AXRole = AXGroup`、編集不可
  - Chrome / Obsidian 等（既定で AX ツリー無効）：`focused_err = -25212`（`kAXErrorNoValue`）かつ `AXEnhancedUserInterface` / `AXManualAccessibility` が `false` を返すため、`v0.1.40` では入力欄内（例：Gemini Web UI）でも「入力欄なし」と誤判定されていた。`v0.1.60` で **`false` の場合は `Unknown` とみなして `Cmd+V`＋復元へフォールバック** するよう修正済み（代わりに Chrome 等で本当に入力欄にカーソルがない時も `Cmd+V` が送られるトレードオフあり）。

---

## Q. どうやってしゃべった内容を直接 Gemini のウェブページに反映した？

**結論**：Gemini の API や Chrome 拡張機能・Web ページの DOM 操作は一切使わず、**「ローカル音声認識 → クリップボードへ一時コピー → macOS の疑似 `Cmd+V` 送信 → 元のクリップボード復元」** という OS レベルの貼り付けで入力欄へ反映しています。

### 処理の流れ（5 ステップ）

1. **ローカル音声認識**：`Fn` キーを離したあと、録音した音声を `tinyasr` でテキスト化する（音声や認識結果の外部サーバー送信なし）。
2. **フォーカス判定（`detect_text_input_focus()`）**：[src/macos.rs](../../src/macos.rs#L493-L537) が前面アプリの PID から `AXFocusedUIElement` を参照し、編集可能な入力欄があるか確認する。
3. **Chrome 等の AX 無効アプリ対策（`v0.1.60`）**：Chrome（Gemini Web UI 等）や Obsidian は既定でアクセシビリティツリーを無効化しているため、入力欄内でも `focused_err = -25212`（`kAXErrorNoValue`）が返る。[src/macos.rs](../../src/macos.rs#L420-L439) の `ax_copy_bool_attr()` で `AXEnhancedUserInterface` / `AXManualAccessibility` を調べ、いずれかが `false` なら `classify_missing_focused_element()`（[src/macos.rs#L478-L491](../../src/macos.rs#L478-L491)）で `Unknown` を返して次の `Cmd+V` 貼り付けへ進む（`v0.1.40` ではここで誤って「入力欄なし」判定になり、貼り付けがスキップされていた）。
4. **一時コピー＆疑似 `Cmd+V` 送信（`paste_text()` / `post_cmd_v()`）**：[src/macos.rs](../../src/macos.rs#L541-L560)・[L320-L343](../../src/macos.rs#L320-L343)
   - `pbpaste`（`LC_CTYPE=UTF-8`）で元のクリップボード内容（プレーンテキスト）を退避
   - `pbcopy`（`LC_CTYPE=UTF-8`）で認識結果を書き込み、`20 ms` 待機
   - `CGEventCreateKeyboardEvent`（`V` キー＋`Command` フラグ）で `key_down` → `10 ms` → `key_up` を `CGEventPost(K_CG_HID_EVENT_TAP, ...)` へ送信
5. **クリップボード復元**：既定 `250 ms`（`--restore-delay-ms`）待機後、退避しておいた元のテキストを `pbcopy` で書き戻す。

### 修正前（`v0.1.40`〜`v0.1.59`）にできなかったこと・原因

- **できなかったこと**：Chrome の Gemini Web 入力欄や Obsidian にカーソルを置いて `Fn` キーで話しても、認識テキストはクリップボードにコピーされるだけで **入力欄へ自動貼り付けされなかった**（手動で `Cmd+V` を押さないと入らない状態）。
- **原因**：`v0.1.40` でカーソルなし時の誤貼り付け防止を追加した際、`AXFocusedUIElement` が `kAXErrorNoValue (-25212)` を返したら無条件で `NotEditable`（「入力欄なし」）と判定していた。Chrome や Obsidian は既定でアクセシビリティツリーを無効化しているため（`AXEnhancedUserInterface` / `AXManualAccessibility` が `false`）、実際に入力欄へカーソルがあっても `-25212` が返っていた。
- **当時のログ例**：

  ```text
  [paste] no editable cursor -> copied to clipboard (app=com.google.Chrome focused_err=-25212)
  ```

- **修正前後の挙動比較**：

  | 場面 | 修正前（`v0.1.40`〜`v0.1.59`） | 修正後（`v0.1.60` 以降） |
  | :--- | :--- | :--- |
  | Chrome（Gemini Web 入力欄） | コピーのみ（自動貼り付け不可） | `Unknown` として `Cmd+V`＋復元（実機 **未確認**） |
  | Obsidian（既定設定） | コピーのみ（自動貼り付け不可） | `Unknown` として `Cmd+V`＋復元（実機 **未確認**） |
  | VS Code / iTerm2（入力欄） | `Cmd+V`＋復元 | 変更なし（`Cmd+V`＋復元） |
  | Finder 一覧・デスクトップ | コピーのみ（`COPY` 表示） | 変更なし（コピーのみ・`COPY` 表示） |
  | Chrome 等で本当に入力欄なし | コピーのみ（`COPY` 表示） | `Cmd+V`＋復元（トレードオフ） |

### この方式の特徴と制約

- **どのアプリでも共通で動く**：Gemini 専用ではなく、Chrome の他のサイト・VS Code・iTerm2・Obsidian など、カーソルのある入力欄へそのまま貼り付けられる。
- **必要な権限**：macOS の「プライバシーとセキュリティ」→「アクセシビリティ」（`CGEventPost` の送信に必須）。
- **注意点**：
  - `pbpaste` / `pbcopy` を使っているため、貼り付け前に画像やリッチテキストがクリップボードに入っていた場合は復元されない。
  - Chrome のように AX ツリーを既定で無効化しているアプリでは、本当に入力欄にカーソルがない時にも `Cmd+V` が送信されるトレードオフがある（詳細は [カーソルなし時のコピー FAQ](#q-カーソルがどこにもない時に認識テキストをクリップボードへコピーしたい)）。
  - `v0.1.60` 修正後の実機 Gemini Web 入力欄での貼り付け動作は **未確認**。

---

## Q. 出力ログが膨大にならないように対策したい

現状のログファイル（`~/Library/Logs/tinyasr-dictation.log`）は `append_app_log()`（[src/main.rs](../../src/main.rs#L521-L533)）が上限なしで追記し続けています（1 日 100 発話で約 20〜30 KB / 日・年間約 10 MB 目安）。提案中の 3 案（未実装）：

| 案 | 方式 | 最大サイズ | 特徴 |
| :--- | :--- | :--- | :--- |
| **案 A（おすすめ）** | **サイズ上限ローテーション（1 世代保持）** | **約 2 MB**（例：`1 MB` × 2） | 書き込み前にサイズ確認し、上限超えで `.log` → `.log.1` へ `rename`。外部依存ゼロで常駐中も肥大化しない |
| 案 B | 起動時トリミング | 起動ごとに上限内 | 常駐しっぱなしだと上限を超える |
| 案 C | macOS 標準 `os_log` / `newsyslog` | OS 管理 | テキストログをサッと開けなくなる／システム設定が必要 |

### あわせて検討できる小改善（任意）

1. **発言本文のプライバシー保護**：既定では本文を出さず `chars=32` のように文字数のみ出力し、デバッグ時だけ環境変数（例：`TINYASR_LOG_TEXT=1`）で本文を出す。
2. **メニューバーに「ログをクリア」を追加**：ワンクリックで `.log` / `.log.1` を空にする。
3. **1 発話の行数を減らす**：`[rec] start (Fn down)` を通常時は省略する。

---

## Q. `scripts/package-app.sh` の `codesign` コマンドの役割は何？

**結論**：`.app` バンドル全体に固定の開発者証明書と識別子（`com.tinyasr.dictation`）で署名し、再ビルド・再インストール後も macOS に「同じアプリ」と認識させて **アクセシビリティ／マイク権限（TCC）が外れるのを防ぐ** ためです。

- `scripts/rebuild.sh` は実行バイナリ単体へ署名、`scripts/package-app.sh` は `Info.plist`・同梱モデル（`Contents/Resources/models/`）を含む `.app` バンドル全体へ署名し直す。
- **各コマンドの役割**（[scripts/package-app.sh](../../scripts/package-app.sh#L95-L110)）
  1. `codesign --force --sign "${IDENTITY}" --identifier "${SIGN_ID}" "${APP_DIR}"`（[L97](../../scripts/package-app.sh#L97)）：既存署名を上書きし、固定 `Apple Development:` 証明書・固定識別子 `com.tinyasr.dictation` で署名（毎回のアドホック署名だと権限がリセットされやすい）
  2. `codesign --verify --verbose=2 "${APP_DIR}"`（[L99](../../scripts/package-app.sh#L99)）：生成した `dist/tinyasr-dictation.app` の署名が破損していないか検証
  3. `codesign -dv "${APP_DIR}"`（[L100](../../scripts/package-app.sh#L100)）：`Identifier=` / `Signature=` / `Authority=` / `TeamIdentifier=` を表示して確認
  4. `codesign --verify --verbose=2 "${INSTALL_DIR}"`（[L109](../../scripts/package-app.sh#L109)）：`ditto` で `/Applications/tinyasr-dictation.app` へコピー後も署名が維持されているか最終確認

※ `Apple Development:` 署名は自分の Mac 上での権限維持・動作確認用です。他人の Mac へ配布して Gatekeeper の警告なしに開かせるには、別途 `Developer ID Application` 証明書と公証（Notarization）が必要です。

---

## Q. 「実行バイナリ単体へ署名」ってどういう意味？なぜ必要？だれが見る？

**結論**：`target/release/tinyasr-dictation` という **1 つの実行ファイル本体だけに、開発者証明書と固定識別子（`com.tinyasr.dictation`）を埋め込む** ことです。主に **macOS のカーネル（`amfid`）と権限管理デーモン（`tccd`）** が起動時・権限利用時に見ます。

### 1. どういう意味？

- `scripts/rebuild.sh`（[L34](../../scripts/rebuild.sh#L34)）の署名対象は `target/release/tinyasr-dictation` 1 ファイルのみ（`Info.plist` や `models/` を含まない単体の Mach-O 実行ファイル）。
- `codesign` はこのファイルの内部に、署名データ（コードハッシュ・識別子 `com.tinyasr.dictation`・証明書情報・同一性判定条件 `Designated Requirement`）を埋め込む。
- 対して `scripts/package-app.sh`（[L97](../../scripts/package-app.sh#L97)）は `.app` フォルダ全体（`Contents/MacOS/` 実行ファイル・`Info.plist`・`Contents/Resources/models/`）をまとめて署名し、`Contents/_CodeSignature/CodeResources` に全ファイルのハッシュを記録する。

### 2. なぜ必要？

1. **Apple Silicon では署名なしだと起動できない**：arm64 の macOS では未署名バイナリの実行が拒否される。Rust のビルド直後にはリンカが仮のアドホック署名（`Signature=adhoc`）を自動付与するが、これには開発者証明書の裏付けがない。
2. **CLI 直接起動でも権限（TCC）を外れにくくするため**：アドホック署名のまま `./target/release/tinyasr-dictation` を再ビルドすると、バイナリのハッシュが変わるたびに「別のアプリ」とみなされやすい。固定の `Apple Development:` 証明書＋`com.tinyasr.dictation` で署名しておけば、再ビルド後も同じ `Designated Requirement` として扱われ、アクセシビリティ権限やマイク権限を引き継げる。

※ `scripts/package-app.sh` は内部で `scripts/rebuild.sh` を呼ぶ（[L37](../../scripts/package-app.sh#L37)）ため、`.app` 運用では後段のバンドル署名で上書きされる。

### 3. だれが見る？

| 見る相手 | 確認するタイミング | 確認内容 |
| :--- | :--- | :--- |
| **macOS カーネル / `amfid`** | 実行ファイルの起動時 | 署名が存在し改ざんされていないか（壊れていると即終了） |
| **macOS `tccd`（権限管理）** | `CGEventTap` / `CGEventPost`・マイク利用時 | 許可済みリストのアプリと同じ身元（`Identifier` / `Designated Requirement`）か |
| **`codesign` / 開発者** | ビルド直後（[L37-L38](../../scripts/rebuild.sh#L37-L38)）や不具合調査時 | 署名の整合性・`Identifier=` / `Authority=` / `TeamIdentifier=` の確認 |
| **Gatekeeper / `syspolicyd`** | 他人の Mac で `.app` を開く時のみ | `Developer ID Application` 署名＋公証の有無（`Apple Development:` は自分の Mac 専用） |

### 4. `rebuild.sh` と `package-app.sh` の署名比較

| 項目 | `scripts/rebuild.sh`（バイナリ単体） | `scripts/package-app.sh`（`.app` バンドル） |
| :--- | :--- | :--- |
| 対象 | `target/release/tinyasr-dictation` | `dist/tinyasr-dictation.app` |
| 主な用途 | CLI 直接起動での開発・確認 | `/Applications` 常駐アプリとしての利用 |
| 同梱リソースの保護 | 対象外（実行ファイルのみ） | `Info.plist`・`models/` もまとめて検証 |

---

## Q. メニューバーで言語を切り替えるとデーモンは再起動される？

**結論**：**いいえ、再起動されません。** 同じプロセス（同じ PID・`CGEventTap`・録音スレッド・メニューバー）のまま、認識ワーカー内のモデルだけをメモリ上で差し替えます（[src/main.rs](../../src/main.rs#L324-L373)）。

- **同じ `.tzf` モデル内の切替**（`zh-Hans` ⇔ `zh-Hant`、どちらも `zh.tzf`）
  - ファイルの再読み込みは行わず、言語コード変数 `lang`・メニュー表示・保存済み設定だけを更新する（**`0 ms`**）。
- **別モデルへの切替**（`zh.tzf` ⇔ `ja.tzf` ⇔ `en-es-it-pt.tzf`）
  - 認識ワーカーが `load_asr_models()` を呼び出して `models` を置き換える（古いモデルは上書き時に自動解放）。
  - 読み込み中のみメニューバーが回転アイコン＋`...`（`STATE_LOADING`）になる。目安は `150〜160 ms` 前後（`silero_vad.onnx`・存在時は `tinypar.tpar` もあわせて読み込み直す）。
  - 読み込みに失敗した場合は元のモデルを維持して待機状態（`STATE_IDLE`）へ戻る。
- **安全性・永続化**
  - 録音中（`is_recording == true`）に押された切替イベントは無視して録音を保護する。
  - 選択言語 ID は `~/Library/Application Support/tinyasr-dictation/last-lang` に保存され、次回起動時に自動復元される（CLI で `--model` / `--lang` を明示した場合は引数を優先）。
