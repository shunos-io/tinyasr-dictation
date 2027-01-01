# 第0章: Hello, world! と基本の実行

この章では、`tinyasr-dictation` の本体を読む前に **「まず Rust の最小プログラムを書いて動かす」** 感覚をつかみます。すべてのコードブロックは **▶ 再生ボタン**（Rust Playground）でそのまま実行できます。

---

## 1. まずは `Hello, world!`

```rust
fn main() {
    println!("Hello, world!");
}
```

| 要素 | 意味 |
| --- | --- |
| `fn main()` | プログラムの開始点（エントリーポイント）。必ず `main` 関数から実行が始まる |
| `println!(...)` | 画面に 1 行表示する **マクロ**（末尾の `!` がマクロの目印） |
| `;`（セミコロン） | 文の終わりを表す記号（Rust では基本的に必須） |

> [!TIP]
> `"Hello, world!"` を自分の好きなメッセージに変えて **▶ 再生ボタン** を押してみましょう。

---

## 2. 変数（`let` と `let mut`）と型推論

Rust の変数は **デフォルトで変更不可（イミュータブル）** です。値を後から書き換えたいときだけ `mut` を付けます。

```rust
fn main() {
    // 型を書かなくても、コンパイラが値から型を推論する
    let name = "tinyasr";
    let threads: usize = 4; // 明示的に型注釈することもできる

    let mut count = 0; // mut を付けると書き換え可能
    count += 1;

    println!("app = {name}, threads = {threads}, count = {count}");
}
```

- `let count = 0;` のまま `count += 1;` と書くとコンパイルエラーになります（うっかり書き換えを防止）。
- `{name}` のように波括弧の中へ変数名を入れると、そのまま文字列に埋め込めます。

---

## 3. 関数と戻り値

引数の型と戻り値の型（`-> 型`）を明示します。関数の **最後の式にセミコロンを付けない** と、そのまま戻り値になります。

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b // セミコロンなし = return a + b;
}

fn greet(user: &str) {
    println!("Hello, {user}!");
}

fn main() {
    greet("Rust");
    let sum = add(2, 3);
    println!("2 + 3 = {sum}");
}
```

- 戻り値がない関数（`greet`）では `-> ...` を省略できます。
- `&str` は文字列を所有権を奪わずに参照する型（借用）です。

---

## 4. 自分の Mac で手元実行してみる（任意）

Playground だけでなく手元で動かしたいときは、第1章の [Mac への Rust 導入方法](./01-overview-and-cargo.md#2-mac-への-rust-導入方法) を終えたうえで以下を試せます。

```zsh
cargo new hello-rust
cd hello-rust
cargo run
```

`src/main.rs` に最初から `Hello, world!` が入っており、`cargo run` でビルドと実行が一度に走ります。

---

## 次に読むページ

- 本編へ進む：[第1章: プロジェクト全体像と Cargo.toml](./01-overview-and-cargo.md)
- 文法を逆引きする：[条件分岐（if / match）](./snippets/control-flow.md) / [struct・enum](./snippets/struct-enum.md) / [Option・Result](./snippets/option-result.md)
