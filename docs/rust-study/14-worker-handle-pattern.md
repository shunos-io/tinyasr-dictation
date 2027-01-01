# 文法・設計パターン: `tx: Sender<AudioCmd>` だけ持つリモコン構造体

`pub struct AudioRecorder { tx: Sender<AudioCmd> }` は、**「専用スレッドへ注文票を送るだけのリモコン（ハンドル）」** という Rust の定番設計（アクター風パターン）です。すべてのコードは **▶ 再生ボタン**（Rust Playground）でそのまま編集・実行できます。

```mermaid
flowchart LR
    Main["呼び出し側 (AudioRecorder)"] -- "tx.send(AudioCmd)" --> Worker["専用スレッド (rx.recv())"]
    Worker -- "reply.send(Result)" --> Main
```

## なぜ中身を直接持たず `tx` だけ持つの？

1. **`cpal::Stream` は別スレッドへ移動できない**：マイクストリームを専用スレッドの中に閉じ込めておけば、スレッドをまたがず安全に扱える。
2. **`Mutex` を外に公開しない**：状態の書き換えが専用スレッド 1 本だけに集約されるため、デッドロックや状態不整合が起きにくい。
3. **API がシンプルになる**：呼び出し側は `recorder.start()` と `recorder.stop()` を呼ぶだけで、裏側のスレッド構造を意識しなくてよい。

| 要素 | たとえ | 役割 |
| --- | --- | --- |
| `enum AudioCmd` | 注文票 | 専用スレッドにやらせたい操作の一覧 |
| `Sender<AudioCmd>`（`tx`） | 投函口 | 注文票を送る側（`AudioRecorder` が保持） |
| `Receiver<AudioCmd>`（`rx`） | 受信箱 | 注文票を受け取って 1 件ずつ処理する側（専用スレッド内） |

---

## 1. 基本形：`tx` だけ持つリモコン（`CounterHandle`）

`spawn()` で専用スレッドを立ち上げて `rx` を渡し、呼び出し側には `tx` だけを入れた構造体を返します。

```rust
use std::sync::mpsc::{self, Sender};
use std::thread;

// 専用スレッドへ送る「注文票」
enum Cmd {
    Start,
    Add(i32),
    Quit,
}

// 呼び出し側が持つ「リモコン」本体（データ自体は持たず送信口 tx だけ）
struct CounterHandle {
    tx: Sender<Cmd>,
}

impl CounterHandle {
    fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<Cmd>();
        thread::spawn(move || {
            let mut count = 0; // この変数は専用スレッドの中だけに閉じ込める
            while let Ok(cmd) = rx.recv() {
                match cmd {
                    Cmd::Start => println!("[worker] started"),
                    Cmd::Add(n) => {
                        count += n;
                        println!("[worker] count = {count}");
                    }
                    Cmd::Quit => {
                        println!("[worker] bye");
                        break;
                    }
                }
            }
        });
        Self { tx }
    }

    fn start(&self) {
        let _ = self.tx.send(Cmd::Start);
    }

    fn add(&self, n: i32) {
        let _ = self.tx.send(Cmd::Add(n));
    }

    fn quit(&self) {
        let _ = self.tx.send(Cmd::Quit);
    }
}

fn main() {
    let handle = CounterHandle::spawn();
    handle.start();
    handle.add(3);
    handle.add(7);
    handle.quit();
    thread::sleep(std::time::Duration::from_millis(20));
}
```

---

## 2. 返事を受け取る「ワンショット返信チャネル」

`AudioRecorder::stop()` のように結果が欲しいときは、**その場限りの返信用チャネル（`reply_tx` / `reply_rx`）を作って注文票に同封**します。

```rust
use std::sync::mpsc::{self, Sender};
use std::thread;

enum AudioCmd {
    Start,
    // 返事を入れてもらう「返信用封筒（reply）」を同封する
    Stop { reply: Sender<Result<Vec<f32>, String>> },
}

struct MiniRecorder {
    tx: Sender<AudioCmd>,
}

impl MiniRecorder {
    fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<AudioCmd>();
        thread::spawn(move || {
            let mut recording = false;
            while let Ok(cmd) = rx.recv() {
                match cmd {
                    AudioCmd::Start => recording = true,
                    AudioCmd::Stop { reply } => {
                        let res = if recording {
                            recording = false;
                            Ok(vec![0.1, 0.2, 0.3])
                        } else {
                            Err("not recording".to_string())
                        };
                        let _ = reply.send(res); // 呼び出し元へ返信
                    }
                }
            }
        });
        Self { tx }
    }

    fn start(&self) {
        let _ = self.tx.send(AudioCmd::Start);
    }

    fn stop(&self) -> Result<Vec<f32>, String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(AudioCmd::Stop { reply: reply_tx })
            .map_err(|_| "worker stopped".to_string())?;
        // 返事が届くまでここで待つ
        reply_rx
            .recv()
            .map_err(|_| "reply dropped".to_string())?
    }
}

fn main() {
    let rec = MiniRecorder::spawn();
    println!("stop before start: {:?}", rec.stop());
    rec.start();
    println!("stop after start : {:?}", rec.stop());
}
```

---

## 3. `impl Drop` で後片付けを自動化する（`Shutdown` ＋ `join`）

リモコンがスコープを抜けて破棄されるときに自動で `Shutdown` を送れば、終了処理の呼び忘れを防げます。`JoinHandle` も持たせると終了完了まで待てます（[第10章の課題 4](./10-exercises.md) の応用）。

```rust
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

enum Cmd {
    Ping,
    Shutdown,
}

struct WorkerHandle {
    tx: Sender<Cmd>,
    join: Option<JoinHandle<()>>,
}

impl WorkerHandle {
    fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<Cmd>();
        let join = thread::spawn(move || {
            while let Ok(cmd) = rx.recv() {
                match cmd {
                    Cmd::Ping => println!("[worker] pong"),
                    Cmd::Shutdown => {
                        println!("[worker] shutdown cleanly");
                        break;
                    }
                }
            }
        });
        Self { tx, join: Some(join) }
    }

    fn ping(&self) {
        let _ = self.tx.send(Cmd::Ping);
    }
}

// スコープを抜けた瞬間に自動で終了命令を送って待つ
impl Drop for WorkerHandle {
    fn drop(&mut self) {
        let _ = self.tx.send(Cmd::Shutdown);
        if let Some(handle) = self.join.take() {
            let _ = handle.join();
        }
    }
}

fn main() {
    let w = WorkerHandle::spawn();
    w.ping();
    println!("[main] leaving scope...");
}
```

---

## `tinyasr-dictation` での実例

参照: [src/audio.rs (L9-L47)](../../src/audio.rs#L9-L47)

- 現在の `AudioRecorder` は `tx: Sender<AudioCmd>` だけを持ち、`Drop` 時に `AudioCmd::Shutdown` を送っています（`JoinHandle` は保持していないため、待たずに終了する簡易版）。
- 詳しいスレッド設計全体は [第8章: スレッド・mpsc・Arc<Mutex<T>>・Drop](./08-concurrency-and-drop.md) もあわせて参照してください。

前章: [&'static str と 'static](./13-static-lifetime.md) / 目次: [README.md](./README.md)
