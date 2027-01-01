# 文法スニペット: `&'static str` と `'static` ライフタイム

**`&'static str`** は、**「プログラムが起動してから終了するまで、ずっと消えずに存在し続ける文字列への参照」** を表します。すべてのコードは **▶ 再生ボタン**（Rust Playground）でそのまま編集・実行できます。

| 書き方 | 意味 |
| --- | --- |
| `&` | 参照（所有権を奪わず、値のある場所を借りる） |
| `'static` | **ライフタイム**（参照の有効期間）の特別な名前。「プログラム終了までずっと有効」を意味する |
| `str` | 文字列スライス本体（UTF-8 のバイト列） |

`"ja"` や `"日本語"` のような **ソースコードに直接書いた文字列リテラル** は、コンパイル時に実行ファイル（バイナリ）の中へ埋め込まれます。プログラム終了まで消えないため、型は自動で **`&'static str`** になります。

---

## 1. `&'static str` の基本（関数から返しても・`struct` に入れても安全）

普通の参照（`&str`）を `struct` に入れるときは難しいライフタイム記号（`<'a>`）が必要になりますが、**`'static` なら記号なし** でそのまま書けます。

```rust
struct LangTag {
    code: &'static str,
    label: &'static str,
}

// 文字列リテラルはプログラム終了まで生き続けるので、そのまま返せる
fn get_default_lang() -> &'static str {
    "ja"
}

fn main() {
    let tag = LangTag {
        code: get_default_lang(),
        label: "日本語",
    };

    println!("{} ({})", tag.label, tag.code);
}
```

出力結果：`日本語 (ja)`

---

## 2. `&'static str` と `String` の使い分け

実行時に組み立てた文字列（`format!`・ファイル読込・ユーザー入力・音声認識結果など）は、あとで破棄されるため **`&'static str` にはできません**。その場合は所有権を持つ **`String`** を使います。

| 型 | いつ使うか | ヒープ確保 |
| --- | --- | --- |
| `&'static str` | ソースコードに固定で書く文言・言語コード・ラベルなど | **なし**（高速・軽量） |
| `String` | 実行時に変化する文字列（CLI 引数・認識テキスト・ファイル内容） | **あり**（自由に作成・変更可） |

```rust
struct Message {
    // 固定文言は &'static str（メモリ確保ゼロ）
    kind: &'static str,
    // 実行時に組み立てる文字列は String（所有権を持つ）
    body: String,
}

fn make_message(lang: &str) -> Message {
    // 下の書き方はコンパイルエラーになる（format! で作った値は関数終了時に消えるため）
    // let bad: &'static str = format!("lang={lang}").as_str();

    Message {
        kind: "INFO",
        body: format!("selected language = {lang}"),
    }
}

fn main() {
    let msg = make_message("en");
    println!("[{}] {}", msg.kind, msg.body);
}
```

出力結果：`[INFO] selected language = en`

> [!TIP]
> Playground で `let bad: &'static str = ...` のコメントを外して ▶ 再生ボタンを押すと、「一時的な値がドロップされるので借りられない」というコンパイルエラーを体感できます。

---

## 3. 実用例：固定テーブルを `const` 配列で持つ

設定一覧やプリセットのように **中身が実行中に変わらない一覧データ** は、`&'static str` の `struct` を `const` 配列にしておくと、コピーやメモリ確保なしで使い回せます。

```rust
// src/main.rs の LANG_PRESETS と同じ考え方
struct LangPreset {
    id: &'static str,
    title: &'static str,
    short_tag: &'static str,
}

const LANG_PRESETS: &[LangPreset] = &[
    LangPreset { id: "zh-Hans", title: "中国語（簡体字）", short_tag: "中" },
    LangPreset { id: "zh-Hant", title: "中国語（繁体字）", short_tag: "繁" },
    LangPreset { id: "ja", title: "日本語", short_tag: "日" },
    LangPreset { id: "en", title: "英語", short_tag: "EN" },
];

fn main() {
    for p in LANG_PRESETS {
        println!("[{}] {} ({})", p.short_tag, p.title, p.id);
    }
}
```

---

## `tinyasr-dictation` での実例

参照: [src/main.rs (L24-L61)](../../src/main.rs#L24-L61)

- `LangPreset` の全フィールドが `&'static str`（固定の言語 ID・表示名・短いタグ・モデルファイル名）。
- `src/menubar.rs` の `LangMenuItem` も同じ考え方で、`title` と `short_tag` に `&'static str` を使っています。

> [!NOTE]
> `F: FnMut(HotkeyEvent) + 'static`（[src/macos.rs#L241](../../src/macos.rs#L241)）のような **`+ 'static`** は、「このクロージャの中に、途中で消えてしまう短い借用を含めないで」という制約です（`'static` 文字列しか使えない、という意味ではありません）。

前章: [use std::fmt; の基本](./12-std-fmt.md) / 目次: [README.md](./README.md)
