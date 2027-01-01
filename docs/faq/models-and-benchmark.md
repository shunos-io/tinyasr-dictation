# モデル・ベンチマーク・話者適応 FAQ

[FAQ 目次](./README.md) / [README.md](../../README.md)

## 目次

- [Q. `models/` 配下のそれぞれのファイルの役割は何？](#q-models-配下のそれぞれのファイルの役割は何)
- [Q. `scripts/fetch-models.sh` の各モデルのダウンロード URL はどうなっている？](#q-scriptsfetch-modelssh-の各モデルのダウンロード-url-はどうなっている)
- [Q. `silero_vad.onnx` は実際のこのプロジェクトの中でどの部分で利用されている？](#q-silero_vadonnx-は実際のこのプロジェクトの中でどの部分で利用されている)
- [Q. `tinyasr` のベンチマーク表の見方が分からない](#q-tinyasr-のベンチマーク表の見方が分からない)
- [Q. `tinyasr` の日本語（`ja.tzf`）の性能はいい？](#q-tinyasr-の日本語jatzfの性能はいい)
- [Q. `Cohere Transcribe 2` はどこのモデル？だれが公表したモデル？](#q-cohere-transcribe-2-はどこのモデルだれが公表したモデル)
- [Q. 自分の音声を使ってこのモデルをもっと使いやすくできる？](#q-自分の音声を使ってこのモデルをもっと使いやすくできる)
- [Q. ファインチューニングにはどのくらいの音声データ（何時間）が必要？](#q-ファインチューニングにはどのくらいの音声データ何時間が必要)
- [Q. 台本を読み上げて普段のマイク・スピードで録音する仕組みの提案は？](#q-台本を読み上げて普段のマイクスピードで録音する仕組みの提案は)

---

## Q. `models/` 配下のそれぞれのファイルの役割は何？

すべて Git 管理外（`.gitignore` 対象）で、[scripts/fetch-models.sh](../../scripts/fetch-models.sh) により Hugging Face（`TelegramMessenger/TinyASR`）から取得し、[scripts/package-app.sh](../../scripts/package-app.sh) が `.app` バンドル内の `Contents/Resources/models/` へ同梱します。

| ファイル | サイズ（展開後） | 必須/任意 | 役割 |
| :--- | :---: | :---: | :--- |
| `zh.tzf` | `48 MB` | 既定モデル | 中国語（`zh-Hans` 簡体字 / `zh-Hant` 繁体字）の音声認識モデル本体（INT4 量子化 `.tzf`） |
| `ja.tzf` | `41 MB` | 日本語利用時 | 日本語（`ja` / `ja-Hira` / `ja-Kana`）の音声認識モデル本体 |
| `en-es-it-pt.tzf` | `35 MB` | 英語利用時 | 英語（`en`）・スペイン語（`es`）・イタリア語（`it`）・ポルトガル語（`pt`）の多言語パック（英語単体パックがないためこれを使用） |
| `silero_vad.onnx` | `2.1 MB` | **必須** | **Silero VAD**（発話区間検出、MIT ライセンス）。無音や雑音を除き、声がある区間だけを認識へ渡す |
| `tinypar.tpar` | `790 KB` | 任意 | **段落分割モデル（`tinypar`）**。300 文字超の長文を自動で段落分けする（`--no-para` で無効化可） |

- 音声認識モデル（`.tzf`）は 1 言語パックあたり 1 ファイルをメモリに常駐ロードし、メニューバーで別モデルへ切り替えるときだけ差し替えます（`zh-Hans` ⇔ `zh-Hant` は同一ファイル内のため 0 ms 切替）。
- 参考：自動言語判定用の `tinylid`（約 `4 MiB`・78 言語対応）も `vendor/tinyasr` に組み込まれていますが、本アプリは手動切替構成のため未配置です。

---

## Q. `scripts/fetch-models.sh` の各モデルのダウンロード URL はどうなっている？

[scripts/fetch-models.sh](../../scripts/fetch-models.sh#L7-L29) では、共通ベース URL `https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models` の配下から `.gz` 圧縮ファイルを取得し、`gunzip -f` で展開しています。

| 展開後ファイル | ダウンロード URL |
| :--- | :--- |
| `zh.tzf` | `https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/zh.tzf.gz` |
| `ja.tzf` | `https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/ja.tzf.gz` |
| `en-es-it-pt.tzf` | `https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/en-es-it-pt.tzf.gz` |
| `silero_vad.onnx` | `https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/silero_vad.onnx.gz` |
| `tinypar.tpar` | `https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/tinypar.tpar.gz` |

- 既に展開後ファイルが存在する場合はダウンロードをスキップします（保存先は既定で `models/`、環境変数 `TINYASR_MODELS_DIR` で変更可能）。

---

## Q. `silero_vad.onnx` は実際のこのプロジェクトの中でどの部分で利用されている？

**結論**：`tinyasr-dictation` 本体は直接推論せず、`tinyasr`（[vendor/tinyasr/](../../vendor/tinyasr/)）の **`Models::load_file()` と `Transcription` の内部** で「声か無音かの判定・発話区間の切り分け」に利用されています。

### 実際の呼び出しフロー

1. **パス指定（起動時）**：[src/main.rs](../../src/main.rs#L105) が既定値として `models/silero_vad.onnx` を解決（`--vad` オプションで変更可：[src/main.rs](../../src/main.rs#L123)）。
2. **純 Rust でメモリ展開（起動時・言語モデル切替時）**：[src/main.rs](../../src/main.rs#L469) の `Models::load_file(model_path, vad_path)` → [vendor/tinyasr/src/lib.rs](../../vendor/tinyasr/src/lib.rs#L170-L174) → `Vad::from_onnx()`（[vendor/tinyasr/src/vad.rs](../../vendor/tinyasr/src/vad.rs#L56-L89)）。
   - ※ **ONNX Runtime は使っていません**。`vad.rs` が `.onnx` から重みを直接読み出し、純 Rust の STFT・Conv・LSTM 計算で推論します（Silero VAD v5 / v6 の 16kHz ブランチ対応）。
3. **認識実行のたびに利用（`Fn` を離した時）**：[src/main.rs](../../src/main.rs#L204-L222) の `transcribe_pcm()` が `Transcription::new(models, lang, beam)` → `push(pcm)` → `finish()` → `for piece in tr` を呼ぶと、内部の `heard_to()`（[vendor/tinyasr/src/file.rs](../../vendor/tinyasr/src/file.rs#L149-L168)）が実行されます。
   - 音声を `512` サンプル（`32 ms`）ごとに `self.m.vad.chunk(...)` へ通し、ヒステリシス閾値（`vad_on` / `vad_off`）で `40 ms` フレーム単位の発話フラグ `self.vf` を生成する。
   - **無音スキップ**：声が見つからなければ認識をスキップして `<no speech>` になる（例：短い無音録音を高速に弾く）。
   - **ポーズ・発話終了の切り分け**：[vendor/tinyasr/src/file.rs](../../vendor/tinyasr/src/file.rs#L177-L181)・[L288-L301](../../vendor/tinyasr/src/file.rs#L288-L301) で、無音区間（ポーズ）や発話終了（EOU）を検出して認識チャンクを切り分ける。

※ 一方、[src/audio.rs](../../src/audio.rs) 側は VAD を使っておらず、`Fn` キーを押している間の音声を丸ごと録音して `transcribe_pcm()` へ渡す役割だけです。また `vendor/tinyasr/src/session.rs`（ライブストリーミング用）にも同様の VAD 処理がありますが、本アプリは `file.rs` の `Transcription` API を利用しています。

---

## Q. `tinyasr` のベンチマーク表の見方が分からない

公式ベンチマーク（`https://dkaraush.github.io/tinyasr/benchmark.html`）は以下のルールで読みます。

- **数値は「誤り率（%）」なので、小さいほど高性能**（緑＝誤りが少ない、赤＝誤りが多い、**緑枠＝そのグループ内で 1 位**）。
  - 例：`7.71` は「100 文字中、約 7.7 文字の誤り（置換・抜け・余分な挿入）」。
  - `100` を超える値（例：`Whisper Tiny` の `125.05`）は、正解より余分な文字を大量に出力（ハルシネーション）した状態。
- **右上の `WER` / `CER`**
  - `WER` ＝ 単語誤り率（英語などスペースで区切る言語用）
  - `CER` ＝ 文字誤り率（日本語などスペースがない言語用）。日本語の横には `CER` バッジが付いており、右上が `WER` のままでも **文字誤り率（CER）** で表示される。
- **上段の区分**：`ON-DEVICE MODELS`（端末ローカル向けの軽量モデル）と `OPEN-SOURCE LARGE MODELS`（大型モデル）。
- **空欄のセル**：そのモデルが日本語に対応していないことを示す（例：`Parakeet TDT 0.6B v3`、`GigaAM Multi v2`）。
- **`Average` 行の下の小さい数字**：平均算出に使ったベンチマーク件数（対応言語が少ないモデルは件数が少なくなるため単純比較に注意）。
- **4 つの日本語データセット**
  - `FLEURS` / `JSUT`：比較的きれいな朗読音声
  - `Common Voice 17`：一般話者の投稿音声（マイク・環境にばらつきあり）
  - `ReazonSpeech`：テレビ音声など実世界に近い・多様な音声

---

## Q. `tinyasr` の日本語（`ja.tzf`）の性能はいい？

**結論**：約 `34 MB`（`ja.tzf` 展開後 `41 MB`）という超軽量サイズを考えると、かなり優秀です。

公式ベンチマーク表示値（CER、**小さいほど良い**）の抜粋：

| モデル | サイズ | FLEURS | Common Voice 17 | JSUT | ReazonSpeech |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`Telegram (tinyasr)`** | **~34 MB** | **7.71** | **15.13** | **7.45** | **12.36** |
| `Google (MLKit Basic)` | ~50 MB | 11.87 | 19.79 | 8.28 | 27.91 |
| `Apple (Dictation)` | ~540 MB | 9.52 | 18.44 | 7.64 | 33.55 |
| `Apple (Speech)` | ~182 MB | **6.18** | 14.60 | **6.44** | 22.33 |
| `Moonshine` | ~120 MB | 11.88 | **8.92** | 8.50 | **5.56** |
| `Whisper Small` | 488 MB | 12.57 | 26.82 | 11.96 | 31.24 |
| `Whisper Large v3`（大型） | 3.1 GB | 4.64 | 14.72 | 6.07 | 16.16 |
| `Cohere Transcribe 2`（大型） | 4.0 GB | 2.33 | 10.75 | 5.51 | 7.12 |

- **強い点**：`Google (MLKit Basic)`・`Apple (Dictation)`・`Whisper Small` には 4 データセットすべてで勝利。実世界系の `ReazonSpeech` では `Apple (Speech)` や `Whisper Large v3`（3.1 GB）も上回る。
- **注意点**：オンデバイス内では `Moonshine` が `Common Voice 17` と `ReazonSpeech` で突出して低い（一方 `FLEURS` と `JSUT` は `tinyasr` が優位）。大型の `Cohere Transcribe 2`（4.0 GB）ほどの絶対精度ではない。また日本語の CER には漢字／ひらがな／句読点などの表記揺れも含まれる。

---

## Q. `Cohere Transcribe 2` はどこのモデル？だれが公表したモデル？

**結論**：カナダの AI 企業 **Cohere**（研究部門 **Cohere Labs**）が **2026 年 12 月 7 日** に公開したオープンウェイト音声認識（ASR）モデル群です。

| 項目 | 内容 |
| :--- | :--- |
| 公開元 | Cohere / Cohere Labs（Hugging Face: `CohereLabs`） |
| 公開日 | 2026 年 12 月 7 日（公式ブログ・発表） |
| ライセンス | **Apache 2.0**（商用利用・改変・再配布可） |
| ラインナップ | `cohere-transcribe-2.0`（**2B** / 約 `4.0 GB`）<br>`cohere-transcribe-2.0-nano`（**450M** / 約 `900 MB`） |
| 対応言語 | 14 言語（日本語・英語・中国語・韓国語・スペイン語・フランス語・ドイツ語・イタリア語・ポルトガル語・オランダ語・ポーランド語・ギリシャ語・ベトナム語・アラビア語） |
| 構造・機能 | FastConformer エンコーダ＋軽量 Transformer デコーダ。自動言語判定、単語タイムスタンプ、`Verbatim`（言い淀み保持）／`Clean`（除去）モード、Forced Alignment 対応 |

- **配布先**：Hugging Face の `CohereLabs/cohere-transcribe-2.0`（`-nano` / `-vllm` 版あり）、`transformers` v5.27.0 以降でネイティブ対応。
- **`tinyasr` との違い**：`tinyasr` は約 `34〜41 MB`（約 60M）で CPU のみでも超高速に常駐できる超軽量モデル。`Cohere Transcribe 2`（2B / `4.0 GB`）は日本語精度が一段高い（FLEURS `2.33` / ReazonSpeech `7.12`）一方、`Nano`（450M / `900 MB`）でも `tinyasr` の 20 倍超のサイズがあり、目的とする軽量さ・リソース要件が異なる。

---

## Q. 自分の音声を使ってこのモデルをもっと使いやすくできる？

**結論**：できます。ただし直接の再学習（ファインチューニング）は手間が大きいため、効果が出やすく手軽な順に進めるのがおすすめです。

1. **語彙バイアス（`--context`）と後処理辞書（いちばん手軽）**
   - `tinyasr` はビームサーチ時に指定フレーズの確率を上げる `set_context_phrases` を内蔵している（[vendor/tinyasr/src/context.rs](../../vendor/tinyasr/src/context.rs#L1-L82)）。2〜12 BPE トークンに分割される固有名詞・複合語が対象。
   - 本アプリも CLI オプション `--context` / `--context-file` で対応済み（`.app` 起動時の自動読込は未実装）。
   - よくある誤変換・表記揺れを貼り付け前に置換する後処理辞書も日本語に特に有効。
2. **自分の声でミニ評価セットを作って設定を調整（中級）**
   - 数十発話を録音・文字起こしし、`--beam`（既定 `4`）・`tinypar.tpar` 有無・`--min-ms` や頻出誤変換語を検証する。
3. **自分の音声でファインチューニング（上級）**
   - Hugging Face の `TelegramMessenger/TinyASR` では float32 チェックポイント（`checkpoints/float32/<model_id>/`）とトークナイザーが公開されており、公式の `train/` レシピでファインチューニング → QAT → `.tzf.gz` 書き戻しの構成が案内されている。
   - 本リポジトリの [vendor/tinyasr](../../vendor/UPSTREAM.md) は推論専用 Rust クレートであり、学習には別途 Python・GPU 環境が必要。
   - `ja` パックについて `model.safetensors`（元重み）と `model.dequantized.safetensors`（展開重み）のどちらが提供されているか、`train/` 手順の完全再現性は **未確認**。

---

## Q. ファインチューニングにはどのくらいの音声データ（何時間）が必要？

`tinyasr` での個人話者適応の公式ベンチマークは **未確認** のため、同規模（約 60M パラメータ）の ASR モデルにおける一般的な目安です。

| 音声量（自分の声） | 発話数・文字数の目安 | 期待できること・注意点 |
| :--- | :--- | :--- |
| **10〜30 分** | 約 100〜300 発話（約 3,000〜1 万文字） | 動作確認レベル。過学習しやすく別の言い回しで悪化するリスクあり |
| **1〜3 時間** | 約 600〜2,000 発話（約 1.8〜6 万文字） | **個人適応の現実的な目安**。一般日本語データと混ぜて学習（忘却防止）するのが基本 |
| **5〜10 時間以上** | 数千発話以上 | 声＋専門ドメインまで安定して効かせたい場合の目安 |

- 音声だけでなく **1 発話ごとの正確な正解テキスト** が必要。
- まずは **5〜10 分（50〜100 発話）** を集め、「音声認識そのものが原因か／固有名詞・漢字変換が原因か」を切り分けるのが効率的。

---

## Q. 台本を読み上げて普段のマイク・スピードで録音する仕組みの提案は？

評価セット作り（5〜10 分）と将来の学習データ収集（1〜3 時間）の両方に流用できる構成案（未実装）：

- **録音経路を本番と統一**：ブラウザ録音（AGC・ノイズ抑制が混ざる）ではなく、[src/audio.rs](../../src/audio.rs)（`cpal` ＋ 16kHz mono 線形リサンプリング）を共用する。
- **UI 方式**
  - **案 1（おすすめ）**：CLI 対話レコーダー（`Enter` で録音開始・停止 → その場で `tinyasr` 認識結果・CER・差分表示 → `[r]` 録り直し / `[p]` 再生 / `[e]` 正解修正 / `[s]` スキップ / `[q]` 途中終了・次回再開）。
  - **案 2**：ローカル Web UI（見た目は良いが、本番と前処理条件を揃えるにはバックエンド側で `cpal` 録音する構成が必要）。
- **台本設計（まず 50 文 / 約 5 分）**：日常・口語（15 文）、仕事・技術・英単語混じり（15 文）、数字・日付・時刻（10 文）、少し長め・早口向け（10 文）。
- **保存先・形式（Git 管理外）**：`~/Library/Application Support/tinyasr-dictation/recordings/<session>/` に `wavs/0001.wav`（16kHz mono 16-bit PCM）と `manifest.jsonl`（`id`, `audio_path`, `duration_s`, `lang`, `category`, `prompt`, `hypothesis`, `cer`, `device`, `recorded_at`）。
