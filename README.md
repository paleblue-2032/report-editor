# report-editor

高専の実験レポートを、**決まった書式のまま**すばやく書くための Windows 向けデスクトップアプリ。

既存の完成済みレポート (docx) をそのまま取り込んで書き換えることも、白紙から書くこともできる。書き終わったら **docx** と **PDF** に直接書き出せる。

- タイトル・実験日・提出日・氏名・学籍番号の表紙
- 章 / 小章 / 本文 / 番号付き項目 / 箇条書き
- 図の貼り付けと**幅スライダーでの大きさ調整**、キャプション
- 表の追加（行・列の増減、1 行目ヘッダー）
- 数式（インライン・別行立て）— 入力は TeX 風、プレビューは MathML、docx は OMML
- 自動採番（`1.` / `2.1` / `（1）` / `図1` / `表1`）と任意ラベル（`図6a` など）

## 使う (Windows)

1. `report-editor.exe` を起動する（WebView2 = Edge のランタイムを使用。Windows 10/11 は標準搭載）。
2. 左の「追加」からブロックを作る、または既存の `.docx` を画面にドラッグ＆ドロップして取り込む。
3. 右上の **docx** / **PDF** で保存先を選んで書き出す。
   - PDF は PC にインストール済みの Chrome / Edge を headless で呼び出して生成する。

編集中の内容はブラウザ側の `localStorage` にも下書き保存される。保存したファイルは `.report.json` 形式（中身は JSON）。

## 開発

```bash
# Linux での開発（ブラウザで UI が開く）
./build.sh          # dist/report-editor
./build.sh windows  # dist/report-editor.exe (WebView2)
```

- Go 1.24+ / CGO 不要
- `internal/` — ドキュメントモデル、docx 書き出し、HTML/PDF、数式 (MathML / OMML)
- `cmd/report-editor/web/` — エディタ UI (素の HTML/CSS/JS)
- `go test ./...` — docx 構造・数式・インポートのテスト

NixOS では `nix develop` で Go / Node / Chromium 入りのシェルが使える。

## 書式について

`internal/docx/base/` に、元にしたレポートの `styles.xml` などをそのまま同梱している。段落の書式（明朝 12pt / 行送り 18pt、見出し 16pt 太字、ぶら下げインデント、表紙の均等割りラベル）はこの定義と解析結果に合わせてある。
