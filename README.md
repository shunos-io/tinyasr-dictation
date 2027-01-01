# tinyasr-dictation (Phase 1 MVP)

Apple Silicon Mac 向けの **純 Rust Push-to-Talk 音声入力デーモン** です。  
`Fn`（地球儀）キーを押し続けている間だけ録音し、離した瞬間に `tinyasr`（公式 Rust 実装）でローカル認識してカーソル位置へ `Cmd+V` で貼り付けます。

- `tinyasr` クレート本体は [vendor/tinyasr/](./vendor/tinyasr/) に同梱済み（由来・ライセンスは [vendor/UPSTREAM.md](./vendor/UPSTREAM.md)）で、**他ディレクトリに依存しない独立構成** です。
- モデルファイル（Git 管理外）は `models/` に配置します。未取得の場合は `./scripts/fetch-models.sh` で公式 Hugging Face（`TelegramMessenger/TinyASR`）から取得できます。
- この実装を題材に Rust を少しずつ学ぶ教材は [docs/rust-study/README.md](./docs/rust-study/README.md) にまとめています（各章から該当ソース行へリンク済み）。
- 開発・利用中に出た質問・調査結果・提案は [docs/faq/README.md](./docs/faq/README.md) にカテゴリ別でまとめています。
- **GitHub Pages（Web 公開版）**: [https://shunos-io.github.io/tinyasr-dictation/](https://shunos-io.github.io/tinyasr-dictation/)（`main` ブランチへの Push で `docs/rust-study/` を自動ビルド・公開。Web 版ではソースリンクを GitHub の該当行 URL へ自動変換）

---

## 1. ビルド・固定署名

モデルファイルが `models/` にない場合は先に取得します（環境変数 `TINYASR_MODELS_DIR` で配置先変更も可能）：

```zsh
cd /path/to/tinyasr-dictation
./scripts/fetch-models.sh
```

TCC 権限（アクセシビリティ / マイク）が再ビルドごとに外れるのを防ぐため、`scripts/rebuild.sh` で `Apple Development` 証明書＋固定識別子（`com.tinyasr.dictation`）の署名を行います。

```zsh
cd /path/to/tinyasr-dictation
./scripts/rebuild.sh
```

---

## 2. 初回設定（macOS）

1. **Fn（地球儀）キーの競合回避**
   - `システム設定` → `キーボード` → **「🌐 キーを押して…」を「何もしない」** に変更（絵文字ピッカーや OS 音声入力の同時起動を防ぎます）。
2. **アクセシビリティ権限の付与**
   - **重要**：左メニュー直下の「アクセシビリティ」（視覚・動作サポート設定）ではなく、**「プライバシーとセキュリティ」の中の「アクセシビリティ」** です。
   - **何のための権限か**：① 他アプリ使用中の `Fn` キー押下・解放検知（`CGEventTap`）、② 認識テキストの `Cmd+V` 自動貼り付け（`CGEventPost`）。
   - **一発で開くコマンド**：

     ```zsh
     open "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
     open -R ./target/release/tinyasr-dictation
     ```

   - 開いた「アクセシビリティ」画面へ Finder で選択された `tinyasr-dictation` をドラッグ＆ドロップ（または左下の **`+`** から追加）してスイッチを **ON** にします。
   - 確認コマンド：

     ```zsh
     ./target/release/tinyasr-dictation --check-permissions
     ```

     `accessibility_trusted=true` と表示されれば OK です（※ ターミナル経由で起動して `false` のままになる場合は、使用中のターミナルアプリ側も ON にしてください）。
3. **マイク権限の付与**
   - 初回の `Fn` 押下時に表示されるマイク許可ダイアログを許可（ターミナル経由で起動する場合はターミナルアプリ側のマイク許可が必要）。
   - マイク設定画面を直接開くコマンド：

     ```zsh
     open "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"
     ```

---

## 3. 使い方

```zsh
cd /path/to/tinyasr-dictation
# 既定: zh-Hans / beam=4 / threads=4 / Cmd+V 貼り付け ON
./target/release/tinyasr-dictation

# 繁体字で使う場合
./target/release/tinyasr-dictation --lang zh-Hant

# 貼り付けせずターミナルに文字だけ出す（動作確認・デバッグ用）
./target/release/tinyasr-dictation --no-paste

# 固有名詞・専門用語のコンテキストバイアス（複数指定またはファイル読込）
./target/release/tinyasr-dictation --context "巴斯克维尔庄园"
./target/release/tinyasr-dictation --context-file hotwords.txt
```

- **`Fn` を押している間だけ録音**（待機中はマイクストリームを閉じるためオレンジ色のマイクランプは消灯）。
- **`Fn` を離すと認識して `Cmd+V` 自動貼り付け**（`Ctrl + C` で終了）。

### 主なオプション

| オプション | 既定値 | 内容 |
| --- | --- | --- |
| `--model <path>` | `models/zh.tzf` | 認識モデル `.tzf` |
| `--vad <path>` | `models/silero_vad.onnx` | Silero VAD（必須） |
| `--para <path>` / `--no-para` | `models/tinypar.tpar`（存在時） | 段落整形モデル（任意） |
| `--lang <code>` | `zh-Hans` | 認識言語コード（起動時にモデル内存在チェック） |
| `--threads <N>` | `4` | 推論スレッド数 |
| `--beam <N>` | `4` | ビーム幅（`1` で最高速 greedy） |
| `--min-ms <N>` | `250` | 短すぎる誤タップを無視する最小録音時間（ms） |
| `--restore-delay-ms <N>` | `250` | `Cmd+V` 送信後に元のクリップボードを復元するまでの待ち時間（ms） |
| `--context <phrase>` | なし | ホットワード指定（複数可） |
| `--context-file <path>` | なし | 1行1フレーズのホットワードファイル（`#` 行無視） |
| `--no-paste` | OFF | 貼り付け・クリップボード操作を行わず標準出力のみ表示 |
| `--check-permissions` | OFF | アクセシビリティ権限状態を表示して終了 |

---

## 4. 既知の制限（Phase 1 MVP）

- **クリップボード退避・復元はプレーンテキストのみ**：`pbpaste` / `pbcopy` を使用しているため、貼り付け前に画像やリッチテキストがクリップボードに入っていた場合は復元されません（`--no-paste` 時は未変更）。Phase 2 で `NSPasteboard` の全タイプ退避へ改善予定。
- **GUI・メニューバー常駐・音声フィードバックは未実装**：ターミナルでログを見ながら動作確認する構成です。
- **M1 2020 実機での性能・実 `Fn` キー押しテストは未確認**：権限付与後の実機テスト結果を [RELEASE_NOTES.md](./RELEASE_NOTES.md) に反映していきます。

---

## 5. Applications から起動（メニューバー常駐 `.app`）

右上のメニューバーアイコン付き `.app` バンドル（`LSUIElement = true`・モデル同梱・固定署名・`NSMicrophoneUsageDescription` 付き）を作成して `/Applications/tinyasr-dictation.app` に配置できます。

```zsh
cd /path/to/tinyasr-dictation
./scripts/package-app.sh --install
```

- **メニューバー表示**：待機中（マイクアイコン＋言語タグ `中` / `繁` / `日` / `EN`）・録音中（塗りマイク＋`REC`）・認識中（波形＋`...`）・モデル切替中（回転アイコン＋`...`）・**入力欄なし時のコピー完了（クリップボード＋`COPY` 約 1.5 秒）**・権限不足（警告アイコン）。
- **カーソルなし時の動作**：前面アプリに編集可能な入力欄がない場合（デスクトップ・Finder 一覧・閲覧のみページ等）は `Cmd+V` を送らず、認識結果をクリップボードに残します（判定不能時、および Chrome / Obsidian など `AXEnhancedUserInterface` / `AXManualAccessibility` が `false` でフォーカス要素を取得できないアプリは従来どおり `Cmd+V` を送信）。
- **クリックメニュー**：状態確認、**言語手動切替（中国語（簡体字）／中国語（繁体字）／日本語／英語、チェックマーク付き・選択記憶）**、**ログを開く（`Cmd+L`）**、**アクセシビリティ設定を開く**、**終了（`Cmd+Q`）**。
- **同梱モデル**（`scripts/fetch-models.sh` で取得）：`zh.tzf`（`zh-Hans` / `zh-Hant`）、`ja.tzf`（`ja` / `ja-Hira` / `ja-Kana`）、`en-es-it-pt.tzf`（`en` / `es` / `it` / `pt`）、`silero_vad.onnx`、`tinypar.tpar`。
- **初回権限設定**：`システム設定` → `プライバシーとセキュリティ` → `アクセシビリティ`（macOS 27 では「デバイスの制御とデータへのアクセス」）へ `/Applications/tinyasr-dictation.app` を追加して **ON** にします（マイク権限は初回 `Fn` 押下時に許可）。
- **ログ確認**（非ターミナル起動時は自動でファイル追記）：

  ```zsh
  tail -f ~/Library/Logs/tinyasr-dictation.log
  ```

> [!NOTE]
> **既知の OS 側表示挙動（macOS 27.2.1 / `26B131`）**：`Fn` を離してマイク入力を終了する際、macOS の `ControlCenter` がオレンジ色インジケータ（マイク表示）をフェードアウトさせる瞬間に、一瞬だけ同じオレンジピルがカメラアイコンへ切り替わって消えることがあります（Apple 標準のボイスメモでも同様に再現、`killall ControlCenter` 後も再現）。本アプリにはカメラ権限（`NSCameraUsageDescription`）およびカメラ API の使用は一切なく、`ControlCenter` の記録もマイク（`mic:com.tinyasr.dictation`）のみです。

※ `v0.1.37`–`v0.1.60` 変更後の実機 `Fn` 入力・カーソル有無判定（VS Code / Chrome Gemini Web 入力欄 / Obsidian / Finder 等）・`COPY` 表示・手動言語切替・英語（`en-es-it-pt.tzf`）の実機認識精度・`Cmd+V` 自動貼り付け・M1 2020 実機計測は **未確認** です。

---

## 6. GitHub Pages の更新手順（運用メモ）

公開 URL: [https://shunos-io.github.io/tinyasr-dictation/](https://shunos-io.github.io/tinyasr-dictation/)

- **自動更新**：`main` ブランチへ以下のいずれかを変更して Push すると、[.github/workflows/pages.yml](./.github/workflows/pages.yml) が `mdBook 0.4.43` で自動ビルド・公開します（GitHub Actions の `workflow_dispatch` で手動実行も可能）。
  - `docs/rust-study/**` / `scripts/prepare-pages.py` / `.github/workflows/pages.yml` / `Cargo.toml` / `src/**`
- **主要ファイルの役割**：
  - [scripts/prepare-pages.py](./scripts/prepare-pages.py) — `../../` リンクの GitHub URL 変換、`参照:` 行への折りたたみ実ソース埋め込み、`<!-- FLOW_DEMO -->` 注入、`assets/` コピー、`SUMMARY.md`・`book.toml`・`mermaid-init.js` 生成
  - [docs/rust-study/assets/](./docs/rust-study/assets/) — 動作シミュレーション（`flow-demo.*`）、折りたたみコードブロック（`code-embed.*`）、フォント・余白調整（`custom.css`）、Utterances コメント欄（`comments.js`）、段落横 `+` 質問ボタン（`inline-questions.*`）
- **よく使う確認コマンド**：

  ```zsh
  # 変換結果の事前確認（生成された .pages-build/ は確認後に削除）
  python3 scripts/prepare-pages.py && rm -rf .pages-build

  # GitHub Actions の最新デプロイ状況を確認
  gh run list --repo shunos-io/tinyasr-dictation --limit 3

  # Pages から投稿された未対応の質問・コメントを確認（Utterances / study-question ラベル）
  gh issue list --repo shunos-io/tinyasr-dictation --label study-question --state open
  ```

- **新しい章・スニペットを増やすとき**：`docs/rust-study/` 直下に `.md` を追加し、[scripts/prepare-pages.py](./scripts/prepare-pages.py) の `INTRO_CHAPTERS` / `MAIN_CHAPTERS` / `SNIPPET_PAGES` 配列にも追記します。
