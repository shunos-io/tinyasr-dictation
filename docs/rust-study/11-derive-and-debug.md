# 文法スニペット: `#[derive(Debug)]` と定番 `derive`

**`#[derive(Debug)]`** は、自作の `struct` や `enum` を **`{:?}` でデバッグ表示できるようにするコードをコンパイラに自動生成させる指定** です。すべてのコードは **▶ 再生ボタン**（Rust Playground）でそのまま編集・実行できます。

| 要素 | 意味 |
| --- | --- |
| `#[...]` | **アトリビュート**（直後の型や関数に対するコンパイラへの指示） |
| `derive(...)` | よく使うトレイト（機能の決まりごと）の実装を手書きせず **自動生成** する仕組み |
| `Debug` | 開発者向けの文字列表現を作るトレイト（`{:?}` / `{:#?}` / `dbg!` が使えるようになる） |

Rust では自作の型は既定では表示機能を持たないため、`#[derive(Debug)]` を消して実行すると `doesn't implement Debug` というコンパイルエラーになります。

---

## 1. `{:?}`・`{:#?}`・`dbg!` の違い

```rust
#[derive(Debug)]
struct Config {
    lang: String,
    threads: usize,
    paste: bool,
}

fn main() {
    let cfg = Config {
        lang: "ja".to_string(),
        threads: 4,
        paste: true,
    };

    // 1 行でデバッグ表示
    println!("{cfg:?}");
    // 改行・インデント付きで見やすく表示
    println!("{cfg:#?}");
    // 式の中身と行番号を stderr に出す（値をそのまま返す）
    let t = dbg!(cfg.threads);
    println!("lang={}, threads={t}, paste={}", cfg.lang, cfg.paste);
}
```

- **`{cfg:?}`**：1 行のコンパクトな出力（`Config { lang: "ja", threads: 4, paste: true }`）
- **`{cfg:#?}`**：改行・インデント付きの整形出力（フィールドが多い構造体に便利）
- **`dbg!(...)`**：ファイル名・行番号・式・値を表示しつつ **元の値をそのまま返す** マクロ

> [!TIP]
> 本番でテストや確認をするときは、Playground 上で先頭の `#[derive(Debug)]` 行を削除して ▶ 再生ボタンを押してみてください。`Debug` がないと `{cfg:?}` がエラーになることを体感できます。

---

## 2. `Debug`（`{:?}`）と `Display`（`{}`）の違い

- **`Debug`（`{:?}`）**：開発者向け。`#[derive(Debug)]` だけで自動生成できる。
- **`Display`（`{}`）**：ユーザー向け。決まった表示形式がないため、必要なときだけ手で `impl fmt::Display` を書く。

```rust
use std::fmt;

#[derive(Debug)]
struct LangTag {
    code: &'static str,
    label: &'static str,
}

// ユーザー向けの表示（{}）は手で Display を実装する
impl fmt::Display for LangTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.label, self.code)
    }
}

fn main() {
    let tag = LangTag {
        code: "ja",
        label: "日本語",
    };

    println!("Debug   : {tag:?}"); // 開発者向け（derive で自動生成）
    println!("Display : {tag}");   // ユーザー向け（手動で実装）
}
```

---

## 3. よく一緒に書く定番セット（`Clone` / `Copy` / `PartialEq` / `Eq`）

`#[derive(...)]` には複数のトレイトをカンマ区切りで並べられます。

| トレイト | 自動生成されること |
| --- | --- |
| `Debug` | `{:?}` / `{:#?}` / `dbg!` で開発者向け表示 |
| `Clone` | `.clone()` で値を明示的に複製 |
| `Copy` | 代入や関数引数渡しで所有権を移さず自動コピー（`String` を含まない軽量型のみ可） |
| `PartialEq` / `Eq` | `==` / `!=` で中身を比較 |

```rust
// src/macos.rs と同じ定番セット
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HotkeyEvent {
    FnDown,
    FnUp,
}

fn main() {
    let a = HotkeyEvent::FnDown;
    let b = a; // Copy があるので所有権を奪わずコピーされる

    println!("a = {a:?}, b = {b:?}");     // Debug
    println!("same? {}", a == b);         // PartialEq / Eq
    println!("diff? {}", a == HotkeyEvent::FnUp);
}
```

---

## `tinyasr-dictation` での実例

参照: [src/macos.rs (L8-L12)](../../src/macos.rs#L8-L12)

参照: [src/macos.rs (L43-L54)](../../src/macos.rs#L43-L54)

- `HotkeyEvent`（[src/macos.rs#L8-L12](../../src/macos.rs#L8-L12)）：フィールドがない軽量 `enum` なので `Copy` も付けて値渡しを簡単にしている。
- `PasteOutcome`・`TextInputFocus`（[src/macos.rs#L43-L54](../../src/macos.rs#L43-L54)）：`String` を含むため `Copy` は付けず、`#[derive(Debug, Clone, PartialEq, Eq)]` にしている。

> [!NOTE]
> `struct` / `enum` のフィールドの中に **`Debug` に対応していない型** や **`Copy` に対応していない型（例：`String`、`Vec<T>`）** が 1 つでもあると、対応する `derive` はコンパイルエラーになります。

前章: [第10章: 手を動かすリファクタリング・機能追加課題](./10-exercises.md) / 目次: [README.md](./README.md)
