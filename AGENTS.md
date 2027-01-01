# tinyasr-dictation プロジェクトルール (AGENTS.md)

このファイルは `tinyasr-dictation` リポジトリで作業する AI エージェント向けの共通ルールです。

---

## 1. 最重要ルール：変更とセットでリリースログを更新する

- 機能追加・バグ修正・仕様変更・設定項目変更を行った場合は、必ず同じターンで [RELEASE_NOTES.md](./RELEASE_NOTES.md) に変更内容を追記すること（新しい日付を先頭、`## YYYY-MM-DD (vX.Y.Z)`）。
- ユーザーから見える使い方・権限・制約が変わった場合は、同じターンで [README.md](./README.md) も更新する。

---

## 2. プロジェクト構成

`tinyasr`（公式 Rust 実装・本リポジトリ内の `vendor/tinyasr` に同梱）を使った macOS 向け Push-to-Talk 音声入力デーモンです。

- `Cargo.toml` — クレート設定（`cpal` ＋ `vendor/tinyasr`）
- `vendor/tinyasr/` — 公式 `dkaraush/tinyasr`（Apache-2.0）の同梱ソース（由来は `vendor/UPSTREAM.md`）
- `models/` — ローカルモデル配置先（Git 管理外、`scripts/fetch-models.sh` で取得可能）
- `src/main.rs` — CLI 引数・モデル常駐ロード・状態制御・認識ワーカー
- `src/audio.rs` — 専用スレッドでのマイク録音（`cpal`）と 16kHz mono 線形リサンプリング
- `src/macos.rs` — listen-only `CGEventTap` による `Fn` キー（`kVK_Function = 63`）監視、`AXIsProcessTrusted` 確認、`pbcopy`/`pbpaste` + `Cmd+V` 自動貼り付け
- `scripts/rebuild.sh` — release ビルド＋固定 `Apple Development` 証明書／`com.tinyasr.dictation` 識別子でのコード署名（TCC 権限維持用）
- `README.md` — セットアップ・権限設定・使い方・制限事項
- `RELEASE_NOTES.md` — リリース・変更履歴

---

## 3. ビルド・検証ルール（変更後必須）

Rust コードを変更した後は、`cargo build --release` 単体で終わらせず、固定署名を維持するため **必ず `./scripts/rebuild.sh` を実行**し、加えて `cargo test` を通すこと。

```zsh
cd /path/to/tinyasr-dictation
cargo test && ./scripts/rebuild.sh
```

Markdown ファイル（`*.md` / `docs/**/*.md`、`vendor/` は除外）を作成・編集した後は、[.markdownlint.json](./.markdownlint.json) のルールに沿って lint チェックを通すこと（見出し・リスト前後の空行など自動修正できる項目は `--fix` 可）。

```zsh
cd /path/to/tinyasr-dictation
npx -y markdownlint-cli2 "*.md" "docs/**/*.md"
```

---

## 4. 安全性・設計ガイドライン

- `CGEventTap` は入力ロックを防ぐため `listenOnly` を基本とし、`kCGEventTapDisabledByTimeout` / `kCGEventTapDisabledByUserInput` 受信時の自動再有効化を維持する。
- 矢印キー・Delete 等でも `SecondaryFn` フラグが立つため、`keycode == 63`（`kVK_Function`）のチェックを外さない。
- 未実施の実機確認（アクセシビリティ許可後の `Fn` 入力・貼り付け動作、M1 2020 実機計測等）は「確認済み」と書かず、「未確認」と明記する。
- 回答は日本語の GitHub 形式 Markdown で簡潔にまとめ、参照・編集したファイルには `file://` リンクを付与する。

---

## 5. 個人情報・機密チェック（Commit / Push 前必須）

本リポジトリは Public 公開されているため、コミット・プッシュ前に以下を必ず確認すること。

- **含めてはいけないもの**：
  - ローカルのホームディレクトリ絶対パス（`/Users/<ユーザー名>`。例示には `/path/to/tinyasr-dictation` を使う）
  - 実メールアドレス（`git config --local user.email` は `users.noreply.github.com` を使う）、本名、Apple Team ID、証明書ハッシュ
  - プライベート IP / Tailscale IP（`192.168.x.x` / `10.x.x.x` / `100.64.0.0/10`）、端末のシリアル番号・UDID、API キー・トークン
  - ビルド成果物・モデル・ログ（`target/`・`dist/`・`models/`・`.pages-build/`）
- **コミット前のチェックコマンド**：

  ```zsh
  # 1. ステージ済みの追加行に個人情報パターンが混入していないか確認
  git diff --cached -U0 | grep -E '^\+[^+]' | grep -nE '/Users/[A-Za-z0-9._-]+|@gmail\.com|@icloud\.com|TeamIdentifier=[A-Z0-9]{10}|192\.168\.[0-9]+\.[0-9]+|100\.(6[4-9]|[7-9][0-9]|1[0-1][0-9]|12[0-7])\.[0-9]+\.[0-9]+|(ghp_|github_pat_|sk-)[A-Za-z0-9_]+' || echo "OK: no sensitive patterns found"

  # 2. コミット作成者メールが noreply になっているか確認
  git config --local user.name && git config --local user.email
  ```

- 検出された場合はコミットせずマスクまたは汎用表現へ置換すること（誤ってプッシュした履歴があれば、force-push 等の対応前にユーザーへ報告する）。
