# 第2章: `struct` / `Option` / `Result` と CLI 引数パース

Rust では「値がないかもしれない」を **`Option<T>`**、「失敗するかもしれない」を **`Result<T, E>`** で型レベルに表現します。`src/main.rs` はこれらの基本が詰まっています。

---

## 1. 設定をまとめる `struct Config`

参照: [src/main.rs (L16-L28)](../../src/main.rs#L16-L28)

- `para: Option<PathBuf>`（[src/main.rs#L19](../../src/main.rs#L19)）：段落整形モデルを使うときは `Some(path)`、使わないときは `None`。`null` が存在しないため、使う前に必ず有無の分岐が必要になる。
- `context_phrases: Vec<String>`（[src/main.rs#L27](../../src/main.rs#L27)）：可変長配列（所有権を持つ文字列のリスト）。

### `struct Config` の簡単なサンプル

関連する設定値を 1 つの型にまとめるのが `struct` です（そのまま **▶ 再生ボタン** で実行できます）。

```rust
use std::path::PathBuf;

#[derive(Debug)]
struct Config {
    lang: String,
    para: Option<PathBuf>,
    threads: usize,
    context_phrases: Vec<String>,
}

fn main() {
    let lang = "en".to_string();

    // 変数名とフィールド名が同じなら `lang,` と省略できる
    let cfg = Config {
        lang,
        para: Some(PathBuf::from("models/tinypar.tpar")),
        threads: 4,
        context_phrases: vec!["tinyasr".to_string(), "Rust".to_string()],
    };

    println!("lang = {}, threads = {}", cfg.lang, cfg.threads);
    println!("hotwords = {:?}", cfg.context_phrases);

    // Option は null がないため、Some / None を分岐してから取り出す
    if let Some(path) = &cfg.para {
        println!("para = {}", path.display());
    } else {
        println!("para = (disabled)");
    }
}
```

- **`#[derive(Debug)]`**：`println!("{cfg:?}")` のように中身をデバッグ表示できるようにする指定。
- **`Option<PathBuf>`**：`para: None` に書き換えて実行すると、`else` 側の `para = (disabled)` が表示されます。
- **`vec![...]`**：可変長配列 `Vec<String>` を手軽に作るマクロ（後から `.push(...)` で追加可能）。

> 関連スニペット：[struct・enum](./snippets/struct-enum.md) / [Option・Result・? 演算子](./snippets/option-result.md)

---

## 2. `env!` マクロとパス解決

参照: [src/main.rs (L30-L47)](../../src/main.rs#L30-L47)

- `env!("CARGO_MANIFEST_DIR")`（[src/main.rs#L31](../../src/main.rs#L31)）：**コンパイル時** に `Cargo.toml` のあるディレクトリパスを埋め込むマクロ。
- `env::var("TINYASR_MODELS_DIR")`（[src/main.rs#L35](../../src/main.rs#L35)）：環境変数が指定されていれば優先探索する。
- `[cwd_local, manifest_rel.clone()]`（[src/main.rs#L41](../../src/main.rs#L41)）：配列を順に走査し、`candidate.exists()` なら早期 `return`。
- `manifest_rel.clone()` を書いている理由：ループ配列にムーブ（所有権移動）すると、最後のフォールバック `return manifest_rel;` で使えなくなるため。

---

## 3. 手書き CLI パースと `Result` / `?`

参照: [src/main.rs (L49-L130)](../../src/main.rs#L49-L130)

- `env::args().skip(1)`（[src/main.rs#L50](../../src/main.rs#L50)）：先頭は実行ファイル名なので `.skip(1)` で読み飛ばす。
- `let mut para: Option<PathBuf> = Some(...).filter(|p| p.exists());`（[src/main.rs#L53](../../src/main.rs#L53)）：`Option::filter` で「存在しないなら `None`」を 1 行で表現。
- `args.next().ok_or("--model requires a path")?`（[src/main.rs#L64](../../src/main.rs#L64)）：
  - `Option` → `Result` に変換（`.ok_or(...)`）し、`?` でエラーなら即 `return Err(...)`。
- `map_err(|_| format!(...))?`（[src/main.rs#L72](../../src/main.rs#L72)）：標準の `ParseIntError` を分かりやすい `String` エラーメッセージに変換。
- 末尾の `Ok(Config { ... })`（[src/main.rs#L117-L129](../../src/main.rs#L117-L129)）：Rust では **セミコロンなしの最後の式** が戻り値になる（また変数名とフィールド名が同じときは省略記法 `model,` が使える）。

> 関連スニペット：[Option・Result・? 演算子](./snippets/option-result.md)

---

## 4. 文字列連結と借用（`&[Word]` / `&str`）

参照: [src/main.rs (L132-L161)](../../src/main.rs#L132-L161)

- `format_words(words: &[Word]) -> String`（[src/main.rs#L132](../../src/main.rs#L132)）：
  - `Vec<Word>` ではなく **スライス `&[Word]`** で受け取ると、配列・`Vec`・部分配列どれでも所有権を奪わず渡せる。
  - `words.iter().enumerate()`（[src/main.rs#L134](../../src/main.rs#L134)）で `(インデックス, 要素への参照)` を取得。
- `transcribe_pcm`（[src/main.rs#L143-L161](../../src/main.rs#L143-L161)）：
  - `context_phrases: &[&str]` と `pcm: &[f32]` もすべて借用（コピーゼロで渡せる）。
  - `for piece in tr`（[src/main.rs#L157](../../src/main.rs#L157)）：`Transcription` が `Iterator` を実装しているため `for` ループでそのまま回せる。

---

## 5. `main` の戻り値 `Result<(), Box<dyn std::error::Error>>`

参照: [src/main.rs (L163-L181)](../../src/main.rs#L163-L181)

- `Box<dyn std::error::Error>` を返すと、`std::io::Error` や `String`（`.into()` 経由）など異なるエラー型を同じ `main` 内で `?` で扱える。
- `parse_args().map_err(|e| std::io::Error::new(...))?`（[src/main.rs#L164](../../src/main.rs#L164)）で `InvalidInput` として返している。

---

## 確認コマンド

```zsh
cd /path/to/tinyasr-dictation
./target/release/tinyasr-dictation --help
./target/release/tinyasr-dictation --check-permissions
```

前章: [第1章: プロジェクト全体像と Cargo.toml](./01-overview-and-cargo.md) / 次章: [第3章: 音声処理・スライス・クロージャ・単体テスト](./03-audio-and-generics.md)
