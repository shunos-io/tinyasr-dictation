# 文法スニペット: `Option`・`Result`・`?` 演算子

Rust には `null` や例外（`try/catch`）がなく、**「ないかもしれない」を `Option<T>`**、**「失敗するかもしれない」を `Result<T, E>`** で扱います。すべてのコードは **▶ 再生ボタン**（Rust Playground）でそのまま実行・編集できます。

---

## 1. `Option<T>`（`Some` / `None`）

```rust
fn find_model(enable: bool) -> Option<&'static str> {
    if enable {
        Some("models/tinypar.tpar")
    } else {
        None
    }
}

fn main() {
    let para = find_model(true);

    if let Some(path) = para {
        println!("using: {path}");
    } else {
        println!("disabled");
    }

    // 値が None のときの既定値を指定する
    let name = find_model(false).unwrap_or("(none)");
    println!("fallback: {name}");
}
```

- `if let Some(path) = para` は「`Some` のときだけ取り出す」シンプルな書き方です。
- `.unwrap()` は `None` のときにプログラムごとクラッシュ（panic）するので、学習中もなるべく `if let` / `match` / `unwrap_or` に慣れると安全です。

---

## 2. `Result<T, E>` と `?` 演算子

```rust
fn parse_threads(input: &str) -> Result<usize, String> {
    // parse() の失敗を分かりやすい String エラーへ変換し、`?` で即 return Err
    let n: usize = input
        .parse()
        .map_err(|_| format!("invalid number: {input}"))?;
    Ok(n.max(1))
}

fn parse_first(items: &[&str]) -> Result<usize, String> {
    // Option -> Result に変換して `?` で抜ける定番パターン
    let raw = items.first().ok_or("missing argument")?;
    parse_threads(raw)
}

fn main() {
    println!("{:?}", parse_first(&["4"]));
    println!("{:?}", parse_first(&["abc"]));
    println!("{:?}", parse_first(&[]));
}
```

- **`?` 演算子**：`Ok(v)` なら `v` を取り出して続きへ進み、`Err(e)` ならその場ですぐ呼び出し元へ `return Err(e)` します。
- **`.ok_or("...")`**：`Option` を `Result` に変換したいときに使います。
- **`.map_err(...)`**：エラー型を別の型や分かりやすいメッセージへ変換したいときに使います。

---

## `tinyasr-dictation` での実例

- `para: Option<PathBuf>` と `parse_args()` の `?` / `.ok_or()` / `.map_err()`：[src/main.rs#L102-L191](../../../src/main.rs#L102-L191)（解説：[第2章](../02-cli-and-errors.md)）
- `main()` の戻り値 `Result<(), Box<dyn std::error::Error>>`：[src/main.rs#L224-L285](../../../src/main.rs#L224-L285)（解説：[第2章](../02-cli-and-errors.md)）

前：[impl（メソッド・Drop）](./impl-and-methods.md) / 戻る：[第0章](../00-hello-world.md)
