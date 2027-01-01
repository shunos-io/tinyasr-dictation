# 第1章: プロジェクト全体像と Cargo.toml

まずは Rust プロジェクトの「設計図」である `Cargo.toml` と、3 つの `.rs` ファイルがどう繋がっているかを確認します。

---

## 1. `Cargo.toml` を読む

参照: [Cargo.toml (L1-L14)](../../Cargo.toml#L1-L14)

| セクション / 項目 | 行 | 役割 |
| --- | --- | --- |
| `edition = "2024"` | [Cargo.toml#L4](../../Cargo.toml#L4) | Rust の文法・標準ライブラリ規約の世代（新しい `unsafe extern "C"` 記法などが有効） |
| `cpal = "0.15"` | [Cargo.toml#L7](../../Cargo.toml#L7) | crates.io から取得するクロスプラットフォーム音声 I/O クレート |
| `tinyasr = { path = "..." }` | [Cargo.toml#L8](../../Cargo.toml#L8) | 本リポジトリ内に同梱したローカルクレート（`vendor/tinyasr`）を依存として直接参照する書き方 |
| `[profile.release]` | [Cargo.toml#L10-L14](../../Cargo.toml#L10-L14) | 最適化レベル `opt-level = 3`、`lto = "thin"`（リンク時最適化）、`codegen-units = 1`（最適化優先）、`panic = "abort"`（パニック時即終了・バイナリ軽量化） |

---

## 2. モジュール宣言（`mod` と `use`）

参照: [src/main.rs (L1-L14)](../../src/main.rs#L1-L14)

- `mod audio;`（[src/main.rs#L1](../../src/main.rs#L1)）→ 同じ `src/` 配下の `src/audio.rs` をコンパイル対象に取り込む。
- `mod macos;`（[src/main.rs#L2](../../src/main.rs#L2)）→ 同じ `src/` 配下の `src/macos.rs` を取り込む。
- `use crate::audio::AudioRecorder;`（[src/main.rs#L13](../../src/main.rs#L13)）→ `crate::` は「このプロジェクト（クレート）のルート」を意味する。
- `use crate::macos::{...};`（[src/main.rs#L14](../../src/main.rs#L14)）→ `pub` を付けた関数・型だけ外部モジュールから呼べる（デフォルトは非公開）。

### 確認ポイント
- [src/audio.rs#L17](../../src/audio.rs#L17) の `pub struct AudioRecorder` は公開、[src/audio.rs#L9](../../src/audio.rs#L9) の `enum AudioCmd` はモジュール内限定（非公開）。
- 公開範囲を最小限にすることで、`main.rs` 側からは「`start()` と `stop()` だけ呼べればよい」という安全な境界が作れている。

---

## 3. ファイルの責務分担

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

次章: [第2章: struct / Option / Result と CLI 引数パース](./02-cli-and-errors.md)
