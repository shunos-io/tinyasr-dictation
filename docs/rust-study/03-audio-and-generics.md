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

参照: [src/audio.rs (L101-L162)](../../src/audio.rs#L101-L162)

- `let supported = device.default_input_config()?;` 相当の処理で得た `sample_format` を `match`（[src/audio.rs#L119-L150](../../src/audio.rs#L119-L150)）で分岐している。
- `SampleFormat::F32` / `I16` / `U16` の 3 形式に対応し、それ以外は `other => return Err(...)`（[src/audio.rs#L149](../../src/audio.rs#L149)）で安全に弾く（網羅性チェック）。
- `move |data: &[f32], _| append_mono(&buf, data, channels, |s| s)`（[src/audio.rs#L124](../../src/audio.rs#L124)）：
  - **`move` クロージャ**：`buf`（`Arc::clone` した参照カウント付きポインタ）の所有権をコールバック内へ移動させる。音声スレッドがコールバックを呼び続けるため、借用のままではライフタイムエラーになる。
- `let stream = match ... { ... }.map_err(...)?;`（[src/audio.rs#L119-L151](../../src/audio.rs#L119-L151)）：`match` 式全体が `Result<Stream, _>` を返すため、そのまま `.map_err(...)` をチェーンできる。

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

## 2. イテレータと `chunks_exact`・ジェネリクス共通化

参照: [src/audio.rs (L164-L178)](../../src/audio.rs#L164-L178)

- `let Ok(mut out) = buf.lock() else { return; };`（[src/audio.rs#L170](../../src/audio.rs#L170)）：`let ... else` 構文（ロックが poison された場合にすぐ抜ける）。
- `data.chunks_exact(channels)`（[src/audio.rs#L174](../../src/audio.rs#L174)）：ステレオ（`channels = 2`）なら `[L, R]` ずつ切り出すイテレータ。
- `frame.iter().map(|&s| to_f32(s)).sum()`（[src/audio.rs#L175](../../src/audio.rs#L175)）：クロージャ `to_f32` で `f32` / `i16` / `u16` を正規化して合計し、`inv` を掛けて平均化 → `.clamp(-1.0, 1.0)` で範囲内に収める。
- ジェネリクス `<T: Copy>` + `impl Fn(T) -> f32` により 3 つの重複関数を 1 つに統合済み（単相化により実行時オーバーヘッドなし）。

---

## 3. 線形リサンプリング（`f64` 位置計算 + `f32` 補間）

参照: [src/audio.rs (L181-L205)](../../src/audio.rs#L181-L205)

- ガード節（[src/audio.rs#L182-L187](../../src/audio.rs#L182-L187)）：空入力や `src_rate == 0`、`src_rate == dst_rate` を先に処理してゼロ除算や不要な計算を防ぐ。
- `Vec::with_capacity(out_len)`（[src/audio.rs#L190](../../src/audio.rs#L190)）：出力サイズを先に確保して再アロケーションを避ける。
- 位置 `src_pos` だけ `f64` で計算して累積誤差を抑え、値 `s0 + (s1 - s0) * frac` は `f32` で補間している（[src/audio.rs#L192-L202](../../src/audio.rs#L192-L202)）。

---

## 4. `#[cfg(test)]` による単体テスト

参照: [src/audio.rs (L207-L240)](../../src/audio.rs#L207-L240)

- `#[cfg(test)]` が付いたモジュールは **`cargo test` のときだけコンパイル** される（本番バイナリは太らない）。
- `assert_eq!`（完全一致）と `assert!((a - b).abs() < eps)`（浮動小数点の誤差許容比較）の使い分けに注目（[src/audio.rs#L216-L220](../../src/audio.rs#L216-L220)）。
- `append_mono_averages_stereo_and_clamps`（[src/audio.rs#L224-L239](../../src/audio.rs#L224-L239)）でステレオ `i16` / `f32` / `u16` の平均化とクランプを検証。

---

## 確認コマンド

```zsh
cd /path/to/tinyasr-dictation
cargo test
```

前章: [第2章: struct / Option / Result と CLI 引数パース](./02-cli-and-errors.md) / 次章: [第4章: スレッド・mpsc・Arc<Mutex<T>>・Drop](./04-concurrency-and-drop.md)
