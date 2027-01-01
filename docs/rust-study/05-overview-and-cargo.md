# 第5章: プロジェクト全体像と Cargo.toml

まずは Rust と Cargo の関係・Mac への導入方法を確認してから、プロジェクトの「設計図」である `Cargo.toml` と 3 つの `.rs` ファイルがどう繋がっているかを見ていきます。

---

## 1. Rust と Cargo の関係

Rust の開発環境は、主に 3 つのツールが役割分担して動きます。

```mermaid
flowchart LR
    Rustup["rustup (バージョン管理)"] -->|導入・更新| Cargo["cargo (ビルド / 依存管理 / テスト)"]
    Toml["Cargo.toml / Cargo.lock"] --> Cargo
    Crates["crates.io / vendor/tinyasr"] --> Cargo
    Cargo -->|呼び出し| Rustc["rustc (Rust コンパイラ)"]
    Rustc --> Bin["実行バイナリ (target/release/tinyasr-dictation)"]
```

| ツール / ファイル | 役割 | 他言語でのイメージ |
| --- | --- | --- |
| **`rustc`** | `.rs` ソースコードをネイティブ実行ファイルへ変換するコンパイラ本体（通常は直接叩かない） | `clang` / `swiftc` |
| **`cargo`** | プロジェクト作成・依存ライブラリ（クレート）取得・ビルド・テスト・実行をまとめる司令塔 | `npm` / `uv` / SwiftPM |
| **`rustup`** | `rustc`・`cargo`・`clippy`・`rustfmt` などのバージョン導入・切り替えツール | `nvm` / `pyenv` |
| **`Cargo.toml`** | プロジェクト設定・依存クレートの宣言ファイル | `package.json` / `pyproject.toml` / `Package.swift` |
| **`Cargo.lock`** | 実際に解決された依存バージョンの固定ファイル（再現ビルド用） | `package-lock.json` / `uv.lock` |

### よく使う `cargo` コマンド

| コマンド | 内容 |
| --- | --- |
| `cargo check` | バイナリ生成を省いて高速に型・コンパイルエラーだけ確認 |
| `cargo build` / `cargo build --release` | デバッグ用 / 最適化済みの実行ファイルを `target/` 配下に生成 |
| `cargo test` | `#[cfg(test)]` 内の単体テストを実行 |
| `cargo run -- <引数>` | ビルドしてからそのまま実行（`--` 以降はアプリ側の引数） |

> [!TIP]
> 本プロジェクトではコード署名（TCC 権限維持）も必要なため、ソース変更後のビルドは `cargo build --release` 単体ではなく [scripts/rebuild.sh](../../scripts/rebuild.sh) を使います。

---

## 2. Mac への Rust 導入方法

Apple Silicon / Intel どちらの Mac でも、公式推奨の **`rustup`** を使うのがもっとも確実です。

1. **Xcode Command Line Tools を入れる**（リンク処理や macOS フレームワーク連携に必要）

   ```zsh
   xcode-select --install
   ```

   既にインストール済みの場合はその旨のメッセージが出るので次へ進みます。

2. **`rustup` で Rust をインストールする**

   ```zsh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

   確認プロンプトでは既定の `1) Proceed with standard installation`（そのまま Enter）を選ぶと、`rustc`・`cargo`・`rustfmt`・`clippy` などが一式入ります。

3. **PATH を反映する**（新しいターミナルを開くか、今のシェルで以下を実行）

   ```zsh
   source "$HOME/.cargo/env"
   ```

4. **インストール確認**

   ```zsh
   rustc --version
   cargo --version
   ```

   本プロジェクトは `edition = "2024"` を使用しているため、**Rust 1.85 以上** が必要です（`rustup` で導入される最新安定版なら満たしています）。更新したいときは `rustup update` を実行します。

> [!NOTE]
> `brew install rust`（Homebrew）でも入りますが、公式ドキュメントでは `rustup` が推奨されています。ツールチェーンの更新や `rustfmt` / `clippy` / クロスコンパイル用ターゲット追加が `rustup` だけで完結するためです。

---

## 3. `Cargo.toml` を読む

参照: [Cargo.toml (L1-L14)](../../Cargo.toml#L1-L14)

| セクション / 項目 | 行 | 役割 |
| --- | --- | --- |
| `edition = "2024"` | [Cargo.toml#L4](../../Cargo.toml#L4) | Rust の文法・標準ライブラリ規約の世代（新しい `unsafe extern "C"` 記法などが有効） |
| `cpal = "0.15"` | [Cargo.toml#L7](../../Cargo.toml#L7) | crates.io から取得するクロスプラットフォーム音声 I/O クレート |
| `tinyasr = { path = "..." }` | [Cargo.toml#L8](../../Cargo.toml#L8) | 本リポジトリ内に同梱したローカルクレート（`vendor/tinyasr`）を依存として直接参照する書き方 |
| `[profile.release]` | [Cargo.toml#L10-L14](../../Cargo.toml#L10-L14) | 最適化レベル `opt-level = 3`、`lto = "thin"`（リンク時最適化）、`codegen-units = 1`（最適化優先）、`panic = "abort"`（パニック時即終了・バイナリ軽量化） |

---

## 4. モジュール宣言（`mod` と `use`）

- **`mod`** — 別の `.rs` ファイルをコンパイル対象に組み込む宣言（例：`mod audio;` → `src/audio.rs` を読み込む）。
- **`use`** — 組み込み済みのモジュールや外部クレートの要素を、このファイル内で短い名前で呼べるようにする指定（Python/JS の `import` に近いが、ファイル読み込み自体は `mod` の役割）。

> [!NOTE]
> **クレート（crate）とは** — Rust におけるコンパイル・配布の最小単位（Python / JS のパッケージに近い概念）です。実行ファイルを作る**バイナリクレート**（この `tinyasr-dictation` 自身）と、他から利用する**ライブラリクレート**（`cpal`・`tinyasr` など）があります。公式レジストリ [crates.io](https://crates.io/) 等から取得するものが「外部クレート」で、`use crate::...` の `crate` は「今ビルドしているこのクレート自身」を指します。

参照: [src/main.rs (L1-L22)](../../src/main.rs#L1-L22)

| コード | 行 | 役割 |
| --- | --- | --- |
| `mod audio;` | [L1](../../src/main.rs#L1) | `src/audio.rs` をコンパイル対象に取り込む |
| `mod macos;` | [L2](../../src/main.rs#L2) | `src/macos.rs` をコンパイル対象に取り込む |
| `mod menubar;` | [L3](../../src/main.rs#L3) | `src/menubar.rs` をコンパイル対象に取り込む |
| `use crate::audio::AudioRecorder;` | [L15](../../src/main.rs#L15) | `crate::` はこのクレートのルートを指す |
| `use crate::macos::{...};` | [L16-L18](../../src/main.rs#L16-L18) | `pub` を付けた要素だけ呼べる（既定は非公開） |
| `use crate::menubar::{...};` | [L19-L22](../../src/main.rs#L19-L22) | メニューバー状態定数と言語切替項目型を参照 |

### 確認ポイント

- [src/audio.rs#L17](../../src/audio.rs#L17) の `pub struct AudioRecorder` は公開、[src/audio.rs#L9](../../src/audio.rs#L9) の `enum AudioCmd` はモジュール内限定（非公開）。
- 公開範囲を最小限にすることで、`main.rs` 側からは「`start()` と `stop()` だけ呼べればよい」という安全な境界が作れている。

---

## 5. ファイルの責務分担

| ファイル | 役割 |
| --- | --- |
| [src/main.rs](../../src/main.rs) | CLI 引数パース、権限確認、モデルロード、ワーカー調整 |
| [src/audio.rs](../../src/audio.rs) | マイク録音（専用スレッド）、モノラル変換、16kHz リサンプリング、単体テスト |
| [src/macos.rs](../../src/macos.rs) | `Fn` キー監視（`CGEventTap`）、アクセシビリティ確認、`Cmd+V` 自動貼り付け |
| [scripts/rebuild.sh](../../scripts/rebuild.sh) | release ビルドと固定コード署名（TCC 権限維持） |

---

## 確認コマンド

```zsh
cd /path/to/tinyasr-dictation
cargo check
cargo test
```

次章: [第6章: struct / Option / Result と CLI 引数パース](./06-cli-and-errors.md)
