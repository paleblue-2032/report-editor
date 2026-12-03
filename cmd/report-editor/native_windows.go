//go:build windows

package main

import (
	"os"
	"path/filepath"

	webview2 "github.com/jchv/go-webview2"
)

// runNative embeds the local server into a WebView2 window (Edge runtime is
// preinstalled on Windows 10/11).
func runNative(url string) {
	dataPath := ""
	if dir, err := os.UserCacheDir(); err == nil {
		dataPath = filepath.Join(dir, "report-editor", "webview2")
		_ = os.MkdirAll(dataPath, 0o755)
	}
	w := webview2.NewWithOptions(webview2.WebViewOptions{
		Debug:     false,
		AutoFocus: true,
		DataPath:  dataPath,
		WindowOptions: webview2.WindowOptions{
			Title:  "Report Editor",
			Width:  1440,
			Height: 900,
			Center: true,
		},
	})
	if w == nil {
		// WebView2 runtime missing: fall back to the default browser.
		openBrowser(url)
		select {}
	}
	defer w.Destroy()
	w.Navigate(url)
	w.Run()
}
