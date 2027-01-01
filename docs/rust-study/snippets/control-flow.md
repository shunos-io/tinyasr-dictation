# 文法スニペット: 条件分岐（`if` / `match`）

すべてのコードは **▶ 再生ボタン**（Rust Playground）でそのまま実行・編集できます。

---

## 1. `if` / `else if` / `else`

Rust の `if` は **条件に括弧 `()` が不要** で、さらに **式として値を返せる** のが特徴です。

```rust
fn main() {
    let duration_ms = 320;

    if duration_ms < 250 {
        println!("too short (skipped)");
    } else if duration_ms < 1000 {
        println!("short utterance");
    } else {
        println!("normal utterance");
    }

    // if は式なので、そのまま変数へ代入できる
    let label = if duration_ms >= 250 { "accept" } else { "skip" };
    println!("result = {label}");
}
```

### このコードがやっていること

| 行・コード | 内容 |
| --- | --- |
| `let duration_ms = 320;` | 録音時間（ミリ秒）の例として `320` を入れる |
| `if duration_ms < 250 { ... }` | `250ms` 未満なら「短すぎてスキップ」と表示 |
| `else if duration_ms < 1000 { ... }` | `250ms` 以上 `1000ms` 未満なら「短い発話」と表示（`320` はここに一致） |
| `else { ... }` | 上のどちらにも当てはまらない場合（`1000ms` 以上）に表示 |
| `let label = if duration_ms >= 250 { "accept" } else { "skip" };` | `if` の結果（`"accept"` または `"skip"`）をそのまま `label` に代入 |
| `println!("result = {label}");` | 代入された `result = accept` を表示 |

実行結果：`short utterance` → `result = accept`

- `if` の条件式は必ず `bool` 型である必要があります（数値の `0` / `1` はそのまま条件にできません）。
- `let label = if ... { ... } else { ... };` のように代入するときは、すべての枝の型を揃えます。

---

## 2. `match`（網羅性チェック付き分岐）

`enum` や値の種類で分岐するときは `match` を使います。`break` は不要で、全パターンの書き漏れをコンパイル時に検出します。

```rust
enum AudioKind {
    F32,
    I16,
    U16,
}

fn describe(kind: AudioKind) -> &'static str {
    match kind {
        AudioKind::F32 => "32-bit float",
        AudioKind::I16 => "16-bit signed int",
        // `_` は「それ以外すべて」を表すワイルドカード
        _ => "other format",
    }
}

fn classify_code(code: i32) -> &'static str {
    match code {
        0 => "ok",
        1 | 2 => "retryable", // `|` で複数値をまとめられる
        _ => "error",
    }
}

fn main() {
    println!("audio = {}", describe(AudioKind::F32));
    println!("code  = {}", classify_code(2));
}
```

### このコードがやっていること

| コード | 内容 |
| --- | --- |
| `enum AudioKind { F32, I16, U16 }` | 音声フォーマットの種類を 3 パターン定義する |
| `fn describe(kind: AudioKind) -> &'static str` | フォーマットの種類を受け取り、説明用の文字列を返す関数 |
| `fn classify_code(code: i32) -> &'static str` | 数値コードを受け取り、`0`・`1 または 2`・それ以外に分けて文字列を返す関数 |
| `println!("audio = {}", ...)` / `classify_code(2)` | それぞれの戻り値を画面に表示する |

実行結果：`audio = 32-bit float` → `code  = retryable`

- **書き漏れ防止**：`AudioKind` にバリアントを追加して `match` に書き忘れると、コンパイルエラーで気づけます。
- **`other => ...` と `_ => ...`**：値をエラーメッセージ等に使いたいときは `other` と名前を付け、不要なら `_` を使います。

---

## `tinyasr-dictation` での実例

- サンプル形式（`F32` / `I16` / `U16`）の分岐：[src/audio.rs#L118-L148](../../../src/audio.rs#L118-L148)（解説：[第3章](../03-audio-and-generics.md)）
- キーイベント（`FnDown` / `FnUp`）の分岐：[src/main.rs#L379-L434](../../../src/main.rs#L379-L434)（解説：[第4章](../04-concurrency-and-drop.md)）

戻る：[第0章](../00-hello-world.md) / 次：[struct・enum](./struct-enum.md)
