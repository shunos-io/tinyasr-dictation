# 文法スニペット: `use std::fmt;`（表示フォーマットの基本）

**`std::fmt`** は、値を文字列に整形（フォーマット）するための標準ライブラリです。`println!` や `format!` の裏側で動いており、主に **自作の型へ `fmt::Display`（ユーザー向け表示 `{}`）を実装するとき** に `use std::fmt;` と書きます。

すべてのコードは **▶ 再生ボタン**（Rust Playground）でそのまま編集・実行できます。

| よく使う要素 | 役割 |
| --- | --- |
| `fmt::Display` | `{}` で表示するためのトレイト（ユーザー向け・`to_string()` も自動で使える） |
| `fmt::Formatter<'_>` | 書き込み先バッファや桁揃えなどの書式情報をまとめた型 |
| `fmt::Result` | 書き込みが成功したかを表す戻り値型（`Result<(), fmt::Error>` の別名） |
| `write!(f, "...")` | 文字列を作らず `f` へ直接書き込むマクロ |

> [!TIP]
> なぜ `use std::fmt::Display;` ではなく `use std::fmt;` と書くことが多いの？  
> `Display`・`Formatter`・`Result` をまとめて `fmt::Display` / `fmt::Formatter` / `fmt::Result` と短く呼べるためです。特に `fmt::Result` は標準の `Result<T, E>` と名前が被らないので、Rust の慣例として `use std::fmt;` がよく使われます。

---

## 1. `fmt::Display` を実装すると何が使えるようになる？

`fmt::Display` を 1 回実装するだけで、`println!("{x}")`・`format!("{x}")`・`x.to_string()` がすべて使えるようになります。

```rust
use std::fmt;

struct LangTag {
    code: &'static str,
    label: &'static str,
}

// Display を実装すると {} / format! / .to_string() が全部使えるようになる
impl fmt::Display for LangTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} [{}]", self.label, self.code)
    }
}

fn main() {
    let ja = LangTag {
        code: "ja",
        label: "日本語",
    };

    println!("選択中: {ja}");
    let msg = format!("起動言語 = {ja}");
    println!("{msg}");
    let s: String = ja.to_string(); // Display があれば自動で使える
    println!("String: {s}");
}
```

出力結果：`選択中: 日本語 [ja]` → `起動言語 = 日本語 [ja]` → `String: 日本語 [ja]`

---

## 2. 数値フォーマット（ゼロ埋め・小数点桁数）

`write!` の中では、`println!` と同じ書式指定子（`{:02}` や `{:.1}` など）がそのまま使えます。

```rust
use std::fmt;

struct Elapsed {
    secs: f64,
}

impl fmt::Display for Elapsed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total = self.secs.max(0.0);
        let mins = (total / 60.0) as u64;
        let rem = total - (mins * 60) as f64;
        // {:02} = 2桁ゼロ埋め、{:04.1} = 小数点1桁・全体4桁ゼロ埋め
        write!(f, "{mins:02}:{rem:04.1}")
    }
}

fn main() {
    let e1 = Elapsed { secs: 5.24 };
    let e2 = Elapsed { secs: 73.8 };
    println!("録音時間1: {e1}");
    println!("録音時間2: {e2}");
}
```

出力結果：`録音時間1: 00:05.2` → `録音時間2: 01:13.8`

---

## 3. 実用例：独自エラー型に `fmt::Display` を実装する

独自エラー型（`enum AppError`）に `#[derive(Debug)]` と `fmt::Display` を用意すると、`std::error::Error` は 1 行で実装できます（[第10章の課題 2](./10-exercises.md) でそのまま応用できます）。

```rust
use std::fmt;

#[derive(Debug)]
enum AppError {
    ModelMissing(String),
    InvalidThreads(String),
}

// ユーザーに読ませるエラー文を定義する
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::ModelMissing(name) => write!(f, "モデルが見つかりません: {name}"),
            AppError::InvalidThreads(v) => write!(f, "スレッド数が不正です: {v}"),
        }
    }
}

// Display と Debug があれば Error トレイトは 1 行で実装できる
impl std::error::Error for AppError {}

fn parse_threads(input: &str) -> Result<usize, AppError> {
    input
        .parse::<usize>()
        .map_err(|_| AppError::InvalidThreads(input.to_string()))
}

fn main() {
    let err1 = AppError::ModelMissing("ja.tzf".to_string());
    println!("{err1}");

    if let Err(err2) = parse_threads("abc") {
        println!("{err2}");
    }
}
```

出力結果：`モデルが見つかりません: ja.tzf` → `スレッド数が不正です: abc`

> [!NOTE]
> 現在の `tinyasr-dictation` の `src/` ではまだ `use std::fmt;` を直接使っていません（エラーは `String` ベース）。[第10章の課題 2](./10-exercises.md) で `enum AppError` へ置き換えるときに登場します。

前章: [derive(Debug) と定番 derive](./11-derive-and-debug.md) / 目次: [README.md](./README.md)
