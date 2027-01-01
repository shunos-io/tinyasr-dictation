# FAQ（質問・調査・提案まとめ）

`tinyasr-dictation` の開発・利用中に出た質問・調査結果・設計提案をカテゴリ別にまとめています。

## 目次（カテゴリ・質問一覧）

### [モデル・ベンチマーク・話者適応](./models-and-benchmark.md)

- [Q. `models/` 配下のそれぞれのファイルの役割は何？](./models-and-benchmark.md#q-models-配下のそれぞれのファイルの役割は何)
- [Q. `scripts/fetch-models.sh` の各モデルのダウンロード URL はどうなっている？](./models-and-benchmark.md#q-scriptsfetch-modelssh-の各モデルのダウンロード-url-はどうなっている)
- [Q. `silero_vad.onnx` は実際のこのプロジェクトの中でどの部分で利用されている？](./models-and-benchmark.md#q-silero_vadonnx-は実際のこのプロジェクトの中でどの部分で利用されている)
- [Q. `tinyasr` のベンチマーク表の見方が分からない](./models-and-benchmark.md#q-tinyasr-のベンチマーク表の見方が分からない)
- [Q. `tinyasr` の日本語（`ja.tzf`）の性能はいい？](./models-and-benchmark.md#q-tinyasr-の日本語jatzfの性能はいい)
- [Q. `Cohere Transcribe 2` はどこのモデル？だれが公表したモデル？](./models-and-benchmark.md#q-cohere-transcribe-2-はどこのモデルだれが公表したモデル)
- [Q. 自分の音声を使ってこのモデルをもっと使いやすくできる？](./models-and-benchmark.md#q-自分の音声を使ってこのモデルをもっと使いやすくできる)
- [Q. ファインチューニングにはどのくらいの音声データ（何時間）が必要？](./models-and-benchmark.md#q-ファインチューニングにはどのくらいの音声データ何時間が必要)
- [Q. 台本を読み上げて普段のマイク・スピードで録音する仕組みの提案は？](./models-and-benchmark.md#q-台本を読み上げて普段のマイクスピードで録音する仕組みの提案は)

### [macOS 設定・トラブルシューティング・運用](./macos-and-troubleshooting.md)

- [Q. スピーチ機能（macOS 標準の音声入力など）を Off にしたい](./macos-and-troubleshooting.md#q-スピーチ機能macos-標準の音声入力などを-off-にしたい)
- [Q. `Fn` を押すと「文字起こしできませんでした。クリックして音声を再送信…」が出る。Gemini の機能？Off にしたい](./macos-and-troubleshooting.md#q-fn-を押すと文字起こしできませんでしたクリックして音声を再送信が出るgemini-の機能off-にしたい)
- [Q. 入力が終わって `Fn` を離した際にカメラのマークが一瞬表示される。なぜ？](./macos-and-troubleshooting.md#q-入力が終わって-fn-を離した際にカメラのマークが一瞬表示されるなぜ)
- [Q. カーソルがどこにもない時に認識テキストをクリップボードへコピーしたい](./macos-and-troubleshooting.md#q-カーソルがどこにもない時に認識テキストをクリップボードへコピーしたい)
- [Q. どうやってしゃべった内容を直接 Gemini のウェブページに反映した？](./macos-and-troubleshooting.md#q-どうやってしゃべった内容を直接-gemini-のウェブページに反映した)
- [Q. 出力ログが膨大にならないように対策したい](./macos-and-troubleshooting.md#q-出力ログが膨大にならないように対策したい)
- [Q. `scripts/package-app.sh` の `codesign` コマンドの役割は何？](./macos-and-troubleshooting.md#q-scriptspackage-appsh-の-codesign-コマンドの役割は何)
- [Q. 「実行バイナリ単体へ署名」ってどういう意味？なぜ必要？だれが見る？](./macos-and-troubleshooting.md#q-実行バイナリ単体へ署名ってどういう意味なぜ必要だれが見る)
- [Q. メニューバーで言語を切り替えるとデーモンは再起動される？](./macos-and-troubleshooting.md#q-メニューバーで言語を切り替えるとデーモンは再起動される)

### [Rust・コードベース・公開運用](./rust-and-codebase.md)

- [Q. ソースコードの中に無駄なコードはある？](./rust-and-codebase.md#q-ソースコードの中に無駄なコードはある)
- [Q. `src/audio.rs` の `append_mono_*` 共通化とはどういうこと？](./rust-and-codebase.md#q-srcaudiors-の-append_mono_-共通化とはどういうこと)
- [Q. `dist/` ディレクトリと `target/` ディレクトリの違いは？](./rust-and-codebase.md#q-dist-ディレクトリと-target-ディレクトリの違いは)
- [Q. `vendor/` ディレクトリの役割は何？](./rust-and-codebase.md#q-vendor-ディレクトリの役割は何)
- [Q. GitHub Pages の更新手順や学習資料はどこにある？](./rust-and-codebase.md#q-github-pages-の更新手順や学習資料はどこにある)

## 追記ルール

新しい Q&A を追加する場合は、該当カテゴリファイルの末尾に以下の形式で追記し、[AGENTS.md](../../AGENTS.md) のルールに沿って lint・個人情報チェックを通します。

```markdown
## Q. 質問文

**結論**：1〜2 行の結論。

- 補足・手順・根拠（ローカルファイルへは相対パスリンクを使用）
```

> [!IMPORTANT]
> 本リポジトリは Public 公開されているため、ホームディレクトリ絶対パス（`/Users/<名前>`）・メールアドレス・端末名・Team ID・個人音声ログの内容は含めないでください。

戻る: [README.md](../../README.md)
