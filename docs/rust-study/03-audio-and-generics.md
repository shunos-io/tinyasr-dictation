# 第3章: 音声処理・スライス・クロージャ・単体テスト

`src/audio.rs` は、マイク入力のフォーマット差を吸収して 16kHz mono の `Vec<f32>` に変換するモジュールです。イテレータ・クロージャ・単体テストの読み方が学べます。

> [!NOTE]
> **`16kHz mono` の `Vec<f32>` とは？**
>
> - **`16kHz`（サンプリングレート）**：1 秒間の音を **16,000 個の数値** に分けて記録すること（Mac のマイクは 44.1kHz や 48kHz が多いが、`tinyasr` / `Silero VAD` などの音声認識モデルは 16kHz 前提で学習されているため変換する）。
> - **`mono`（モノラル / 1 チャンネル）**：ステレオ（左右 2 チャンネル）等の入力を平均して **1 本の波形** にまとめること（音声認識では左右の定位は不要なため）。
> - **`Vec<f32>`**：各時点の音の大きさ（振幅）を `-1.0`〜`1.0` の小数に正規化して並べた可変長リスト（例：1 秒分＝要素数 16,000 個）。

---

## 1. `match` によるサンプル形式の分岐

参照: [src/audio.rs (L101-L160)](../../src/audio.rs#L101-L160)

- `let supported = device.default_input_config()?;` 相当の処理で得た `sample_format` を `match`（[src/audio.rs#L118-L147](../../src/audio.rs#L118-L147)）で分岐している。
- `SampleFormat::F32` / `I16` / `U16` の 3 形式に対応し、それ以外は `other => return Err(...)`（[src/audio.rs#L146](../../src/audio.rs#L146)）で安全に弾く（網羅性チェック）。
- `move |data: &[f32], _| append_mono_f32(&buf, data, channels)`（[src/audio.rs#L123](../../src/audio.rs#L123)）：
  - **`move` クロージャ**：`buf`（`Arc::clone` した参照カウント付きポインタ）の所有権をコールバック内へ移動させる。音声スレッドがコールバックを呼び続けるため、借用のままではライフタイムエラーになる。
- `let stream = match ... { ... }.map_err(...)?;`（[src/audio.rs#L118-L148](../../src/audio.rs#L118-L148)）：`match` 式全体が `Result<Stream, _>` を返すため、そのまま `.map_err(...)` をチェーンできる。

### `match` の簡単なサンプル

他言語の `switch` に似ていますが、**① 全パターンの網羅チェック** と **② 式として値を返せる** 点が特徴です。

```rust
enum AudioKind {
    F32,
    I16,
    Other,
}

fn describe(kind: AudioKind) -> &'static str {
    // match は式なので、選ばれた枝の値がそのまま戻り値になる
    match kind {
        AudioKind::F32 => "32-bit float",
        AudioKind::I16 => "16-bit signed int",
        // `_` や `other` を書かないと、全バリアントを扱わない限りコンパイルエラー
        other => {
            let _ = other;
            "unsupported"
        }
    }
}

fn main() {
    let label = describe(AudioKind::F32);
    println!("format = {label}"); // format = 32-bit float
}
```

- **書き忘れ防止**：`AudioKind` に新しい値が増えて `match` の分岐を書き忘れると、実行前（コンパイル時）にエラーで気づけます。
- **`break` 不要**：最初に一致した枝だけが実行されるため、他言語のような `break` の書き忘れ（フォールスルー）が起きません。
- **`src/audio.rs` との対応**：`match sample_format` でも同じく、`F32` / `I16` / `U16` 以外の形式が来た場合に `other => return Err(...)` で安全にエラーへ落としています。

> 関連スニペット：[条件分岐（if / match）](./snippets/control-flow.md)

---

## 2. イテレータと `chunks_exact`

参照: [src/audio.rs (L162-L194)](../../src/audio.rs#L162-L194)

- `let Ok(mut out) = buf.lock() else { return; };`（[src/audio.rs#L163](../../src/audio.rs#L163)）：`let ... else` 構文（ロックが poison された場合にすぐ抜ける）。
- `data.chunks_exact(channels)`（[src/audio.rs#L167](../../src/audio.rs#L167)）：ステレオ（`channels = 2`）なら `[L, R]` ずつ切り出すイテレータ。
- `frame.iter().copied().sum()`（[src/audio.rs#L168](../../src/audio.rs#L168)）：全チャンネルを合計し、`inv` を掛けて平均化 → `.clamp(-1.0, 1.0)` で範囲内に収める。
- **リファクタリングのチャンス**：`append_mono_f32` / `i16` / `u16` は変換式以外がほぼ同じです（第 6 章の課題 1 でジェネリクス化に挑戦できます）。

---

## 3. 線形リサンプリング（`f64` 位置計算 + `f32` 補間）

参照: [src/audio.rs (L196-L220)](../../src/audio.rs#L196-L220)

- ガード節（[src/audio.rs#L197-L202](../../src/audio.rs#L197-L202)）：空入力や `src_rate == 0`、`src_rate == dst_rate` を先に処理してゼロ除算や不要な計算を防ぐ。
- `Vec::with_capacity(out_len)`（[src/audio.rs#L205](../../src/audio.rs#L205)）：出力サイズを先に確保して再アロケーションを避ける。
- 位置 `src_pos` だけ `f64` で計算して累積誤差を抑え、値 `s0 + (s1 - s0) * frac` は `f32` で補間している（[src/audio.rs#L208-L217](../../src/audio.rs#L208-L217)）。

---

## 4. `#[cfg(test)]` による単体テスト

参照: [src/audio.rs (L222-L235)](../../src/audio.rs#L222-L235)

- `#[cfg(test)]` が付いたモジュールは **`cargo test` のときだけコンパイル** される（本番バイナリは太らない）。
- `assert_eq!`（完全一致）と `assert!((a - b).abs() < eps)`（浮動小数点の誤差許容比較）の使い分けに注目（[src/audio.rs#L229-L233](../../src/audio.rs#L229-L233)）。

---

## 確認コマンド

```zsh
cd /path/to/tinyasr-dictation
cargo test
```

前章: [第2章: struct / Option / Result と CLI 引数パース](./02-cli-and-errors.md) / 次章: [第4章: スレッド・mpsc・Arc<Mutex<T>>・Drop](./04-concurrency-and-drop.md)
