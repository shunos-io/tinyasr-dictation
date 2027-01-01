# 文法スニペット: `use std::thread;`（スレッド起動と待機）

**`std::thread`** は、OS のスレッドを使って **複数の処理を同時並行に動かす** ための標準ライブラリです。すべてのコードは **▶ 再生ボタン**（Rust Playground）でそのまま編集・実行できます。

| よく使う関数・型 | 役割 |
| --- | --- |
| `thread::spawn(\|\| { ... })` | 新しいスレッドを起動して、戻り値として `JoinHandle<T>` を返す |
| `thread::spawn(move \|\| { ... })` | 外の変数の **所有権を新スレッドへ移動** してから実行する |
| `handle.join()` | スレッドの終了を待ち、中の処理の戻り値（`Result<T, _>`）を受け取る |
| `thread::sleep(Duration::...)` | 現在のスレッドを指定時間だけ一時停止する |

---

## 1. 基本：`thread::spawn` ＋ `move` ＋ `join()`

```rust
use std::thread;

fn main() {
    let text = String::from("こんにちは");

    // move を付けると、text の所有権が別スレッドへ移る
    let handle = thread::spawn(move || {
        println!("[worker] received: {text}");
        text.chars().count() // 戻り値をメインスレッドへ返せる
    });

    println!("[main] waiting for worker...");
    // join() でスレッド終了を待ち、Result で戻り値を受け取る
    let char_count = handle.join().unwrap();
    println!("[main] char_count = {char_count}");
}
```

- `move` がないと「メインスレッドが終わって `text` が先に消えるかもしれない」ためコンパイルエラーになります。
- `join()` を呼ばないまま `main()` が終わると、別スレッドの完了を待たずプロセス全体が終了します。

---

## 2. 並列実行と `thread::sleep`

2 つの `200ms` 待ち処理を別スレッドで同時に走らせると、合計時間は約 `400ms` ではなく **約 `200ms`** で終わります。

```rust
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    let start = Instant::now();

    let job_a = thread::spawn(|| {
        thread::sleep(Duration::from_millis(200));
        "job A done"
    });
    let job_b = thread::spawn(|| {
        thread::sleep(Duration::from_millis(200));
        "job B done"
    });

    // 並列に動くため、合計時間は約 400ms ではなく約 200ms になる
    println!("{}", job_a.join().unwrap());
    println!("{}", job_b.join().unwrap());
    println!("elapsed: ~{} ms", start.elapsed().as_millis());
}
```

---

## 3. 常駐ワーカー：`thread::spawn` ＋ `mpsc` チャネル

アプリでよく使う形です。1 回きりの計算ではなく、**届いたイベントをずっと待ち受け続ける専用スレッド** を作れます。

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<&'static str>();

    // 常駐ワーカースレッド（tinyasr-dictation の認識ワーカーと同じ形）
    let worker = thread::spawn(move || {
        while let Ok(msg) = rx.recv() {
            println!("[worker] processing: {msg}");
        }
        println!("[worker] channel closed, exit");
    });

    tx.send("FnDown").unwrap();
    tx.send("FnUp").unwrap();
    drop(tx); // 送信端を閉じると rx.recv() が Err になりループ終了

    worker.join().unwrap();
}
```

---

## `tinyasr-dictation` での実例

| ファイル・行 | 使いどころ |
| --- | --- |
| [src/audio.rs#L24](../../src/audio.rs#L24) | マイク録音専用スレッドを `thread::spawn(move \|\| run_audio_thread(rx))` で起動 |
| [src/main.rs#L318](../../src/main.rs#L318) | 認識ワーカースレッド（推論・言語切替・貼り付けを担当し、UI スレッドを止めない） |
| [src/menubar.rs#L391-L392](../../src/menubar.rs#L391-L392) | `COPY` 表示を `1.5` 秒後に待機表示へ戻すタイマースレッド |
| [src/macos.rs#L335](../../src/macos.rs#L335)・[L508](../../src/macos.rs#L508)・[L510](../../src/macos.rs#L510) | `Cmd+V` キー押下〜解放の `10ms`、書き込み後 `20ms`、クリップボード復元待ちの `thread::sleep` |

関連：[第8章: スレッド・mpsc・Arc<Mutex<T>>・Drop](./08-concurrency-and-drop.md) / [tx リモコン構造体パターン](./14-worker-handle-pattern.md)

前章: [tx リモコン構造体パターン](./14-worker-handle-pattern.md) / 目次: [README.md](./README.md)
