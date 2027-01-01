# 文法スニペット: `impl`（メソッド・関連関数・トレイト実装）

**`impl`** は `implementation`（実装）の略で、**`struct` や `enum` に関数（メソッド）を紐付けるためのブロック** です。  
他言語では `class` の中にデータとメソッドをまとめて書きますが、Rust では **「データ定義（`struct` / `enum`）」と「処理（`impl`）」を分けて書きます**。

すべてのコードは **▶ 再生ボタン**（Rust Playground）でそのまま編集・実行できます。

---

## 1. 関連関数（`new`）とメソッド（`&self` / `&mut self`）

```rust
struct Counter {
    count: u32,
}

impl Counter {
    // 第1引数に self がない = 関連関数（型名::関数名 で呼ぶ）
    fn new() -> Self {
        Self { count: 0 }
    }

    // &self = 自分自身を読み取り専用で借りる
    fn get(&self) -> u32 {
        self.count
    }

    // &mut self = 自分自身を変更可能で借りる
    fn inc(&mut self) {
        self.count += 1;
    }
}

fn main() {
    let mut c = Counter::new();
    c.inc();
    c.inc();
    println!("count = {}", c.get()); // count = 2
}
```

| 書き方 | 呼び出し方 | 役割 |
| --- | --- | --- |
| `fn new() -> Self`（`self` なし） | `Counter::new()` | 関連関数（他言語の static メソッド / コンストラクタ的用途） |
| `fn get(&self)` | `c.get()` | 読み取り専用メソッド（状態を変更しない） |
| `fn inc(&mut self)` | `c.inc()` | 状態を変更するメソッド（呼び出し側にも `let mut c` が必要） |

- **`Self`**（大文字）は「この `impl` の対象の型（ここでは `Counter`）」、**`self`**（小文字）は「そのインスタンス自身」を指します。

---

## 2. `enum` にも `impl` を付けられる

`struct` だけでなく、`enum` にも状態判定などのメソッドを生やせます。

```rust
enum MicState {
    Idle,
    Recording,
}

impl MicState {
    fn is_recording(&self) -> bool {
        matches!(self, MicState::Recording)
    }
}

fn main() {
    let state = MicState::Recording;
    println!("recording? {}", state.is_recording()); // true
}
```

---

## 3. トレイトの実装（`impl トレイト for 型`）

既存の決まりごと（トレイト）を自分の型に実装するときも `impl` を使います。代表的なのが破棄時の後処理を行う **`Drop`** です。

```rust
struct Guard {
    name: String,
}

impl Drop for Guard {
    fn drop(&mut self) {
        println!("cleanup: {}", self.name);
    }
}

fn main() {
    let _g = Guard {
        name: "audio worker".to_string(),
    };
    println!("working...");
    // ここでスコープを抜けると自動で drop() が呼ばれる
}
```

---

## `tinyasr-dictation` での実例

- `impl AudioRecorder`（`spawn` / `start` / `stop`）：[src/audio.rs#L21-L41](../../../src/audio.rs#L21-L41)（解説：[第4章](../04-concurrency-and-drop.md)）
- `impl Drop for AudioRecorder`（終了時の `Shutdown` 送信）：[src/audio.rs#L43-L47](../../../src/audio.rs#L43-L47)（解説：[第4章](../04-concurrency-and-drop.md)）

前：[struct・enum](./struct-enum.md) / 次：[Option・Result・? 演算子](./option-result.md)
