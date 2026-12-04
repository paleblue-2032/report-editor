# report-editor

実験レポートを、決まった書式のまま素早く書くためのデスクトップアプリ（Rust + egui）。
**すべての作業がアプリ内で完結**する。ブラウザも外部ツールも使わない。

- 既存の完成レポート（.docx）をそのまま取り込んで書き換えられる
- 表紙（タイトル・実験日・提出日・氏名・学籍番号）は元レポートと同じ体裁
- 章 / 小章 / 本文 / 番号付き / 箇条書き / 図 / 表 / 改ページ
- 図は画像選択 + 幅スライダー（cm 指定）、キャプション、`図6a` などの任意ラベル
- 表は行・列の増減、ヘッダー行、セル編集
- 数式は TeX 風入力（`\frac{}{}`, `x^{2}`, `\sqrt{}` ...）。パレット付き
- 取り込んだ数式（OMML）は分数・上下付き・括弧の構造を保ったまま保持し、
  未編集なら docx にそのまま書き戻す（PDF では TeX に変換して組む）
- 元レポートの空行も「空行」ブロックとして保持し、PDF の余白を再現
- 右ペインに **A4 ページプレビュー**（Typst でレイアウトをそのまま描画）
- **docx** 書き出し（Word で開ける。元レポートの styles.xml を同梱）
- **PDF** 書き出し（Typst をアプリ内で実行。Chrome 等は不要）

## 起動

Windows: [Releases](https://github.com/paleblue-2032/report-editor/releases) の
`report-editor-windows.zip` を展開し、`report-editor.exe` を実行する（`fonts/` も同梱）。
手元でビルドする場合は `dist/report-editor.exe`（`dist/fonts/` を同じ場所に置く）。

Linux / NixOS:

```bash
cargo run --release        # または nix develop -c cargo run --release
```

Windows 版は `nix build .#windows` でクロスビルドできる。
`v*` タグを push すると GitHub Actions が Windows 版をビルドし、
exe とフォントの zip を GitHub Releases に添付する。

## 操作

| 場所 | 内容 |
| --- | --- |
| 左ペイン | アウトライン、ブロック追加、書式、表紙のメタ情報 |
| 中央 | タイトルとブロック編集。ブロック右上の ↑↓✕ で並べ替え・削除 |
| 右ペイン | A4 プレビュー（◀▶ でページ送り） |
| 上部 | 新規 / 開く / 保存 / docx / PDF |

ショートカット: `Ctrl+S` 保存 / `Ctrl+N` 新規 / `Ctrl+O` 開く /
`Ctrl+E` docx 書き出し / `Ctrl+P` PDF 書き出し。

- 本文中に `$...$` と書くと数式になります。
- 「開く」は `.report.json`（保存形式）と `.docx` の両方を読めます。
- 図は「画像を選択」で読み込み、幅スライダーで大きさを変えます。
- 数式ブロックは TeX 風の式をそのまま入力できます。

## 書式について

`assets/styles.xml` ほかは、元にしたレポートの docx から取り出したものをそのまま同梱している。
明朝 12pt / 行送り 18pt、見出し 14pt 太字、`（1）` のぶら下げ、表紙の均等割りラベルなどは
この定義と解析結果に合わせてある。

PDF は Typst で組むため、Word の組版と完全一致はしないが、余白（上 35mm / 左右 30mm）・
本文 12pt / 行送り 18pt・見出し 14pt・表紙タイトルの字間 -0.5pt・数式の上下余白は揃えてある。

## フォント

元レポートに合わせ、本文は Times New Roman + MS 明朝 で組む。
どちらも無い環境では、同梱の Libertinus Serif / BIZ UD Mincho（MS 明朝とメトリクス互換）
で代替する。UI には BIZ UD Gothic（SIL OFL, `assets/fonts/`）を使う。

## 開発

```bash
cargo test     # モデル / 数式パーサ / docx / 取り込み
cargo clippy
```

- `src/model` — ドキュメントモデルと TeX 風数式パーサ（Typst / OMML 出力）
- `src/typst_out` — レポート → Typst ソース生成とコンパイル（SVG/PDF）
- `src/docx` — docx の書き出し・取り込み
- `src/ui` — egui の各ペイン、数式エディタ、ダイアログ

## ライセンス

アプリ本体は MIT。同梱フォントは SIL Open Font License 1.1（`assets/fonts/OFL.txt`）。
