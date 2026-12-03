#!/usr/bin/env bash
# 高専レポートエディタのビルドスクリプト。
#   ./build.sh          → Linux 用 (開発・動作確認)
#   ./build.sh windows  → Windows 用 exe (WebView2)
# どちらも CGO 不要なので NixOS / macOS からクロスビルドできる。
set -euo pipefail

cd "$(dirname "$0")"
mkdir -p dist

case "${1:-linux}" in
  linux)
    CGO_ENABLED=0 go build -trimpath -o dist/report-editor ./cmd/report-editor
    echo "built dist/report-editor"
    ;;
  windows)
    CGO_ENABLED=0 GOOS=windows GOARCH=amd64 \
      go build -trimpath -ldflags "-H=windowsgui -s -w" \
      -o dist/report-editor.exe ./cmd/report-editor
    echo "built dist/report-editor.exe"
    ;;
  *)
    echo "usage: $0 [linux|windows]" >&2
    exit 2
    ;;
esac
