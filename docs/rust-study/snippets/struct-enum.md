# 文法スニペット: `struct`・`enum`

すべてのコードは **▶ 再生ボタン**（Rust Playground）でそのまま実行・編集できます。

---

## 1. `struct`（関連データをまとめる）と `impl`

`struct` でデータの入れ物を定義し、`impl` ブロックにメソッド（振る舞い）を紐付けます。

```rust
#[derive(Debug)]
struct RecorderConfig {
    lang: String,
    threads: usize,
    no_paste: bool,
}

impl RecorderConfig {
    fn new(lang: &str, threads: usize) -> Self {
        Self {
            lang: lang.to_string(),
            threads, // 変数名とフィールド名が同じなら省略可能
            no_paste: false,
        }
    }

    fn summary(&self) -> String {
        format!("lang={}, threads={}, paste={}", self.lang, self.threads, !self.no_paste)
    }
}

fn main() {
    let cfg = RecorderConfig::new("en", 4);
    println!("{}", cfg.summary());
    println!("{cfg:?}"); // #[derive(Debug)] で中身をそのまま確認できる
}
```

- **`Self`** は「この `impl` 対象の型自身（ここでは `RecorderConfig`）」の別名です。
- **`&self`** は「自分自身を読み取り専用で借りる」ことを表します（書き換えるなら `&mut self`）。

---

## 2. `enum`（取り得る状態を列挙する）

Rust の `enum` は、ただの名前だけでなく **バリアントごとに異なるデータ** を持たせられます。

```rust
enum AudioCmd {
    Start,
    Stop { reason: String },
    Shutdown,
}

fn handle(cmd: AudioCmd) {
    match cmd {
        AudioCmd::Start => println!("recording started"),
        AudioCmd::Stop { reason } => println!("stopped: {reason}"),
        AudioCmd::Shutdown => println!("worker shutting down"),
    }
}

fn main() {
    handle(AudioCmd::Start);
    handle(AudioCmd::Stop {
        reason: "Fn released".to_string(),
    });
    handle(AudioCmd::Shutdown);
}
```

- `Stop { reason }` のように構造体風のフィールドを持たせられるため、「その状態のときだけ必要なデータ」を型で表現できます。

---

## `tinyasr-dictation` での実例

- `struct Config`：[src/main.rs#L16-L28](../../../src/main.rs#L16-L28)（解説：[第2章](../02-cli-and-errors.md)）
- `enum AudioCmd`：[src/audio.rs#L9-L13](../../../src/audio.rs#L9-L13)（解説：[第4章](../04-concurrency-and-drop.md)）
- `struct AudioRecorder` + `impl`：[src/audio.rs#L17-L47](../../../src/audio.rs#L17-L47)（解説：[第4章](../04-concurrency-and-drop.md)）

前：[条件分岐（if / match）](./control-flow.md) / 次：[impl（メソッド・Drop）](./impl-and-methods.md)
