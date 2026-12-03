//go:build windows

package main

import (
	webview2 "github.com/jchv/go-webview2"
)

// runNative embeds the local server into a WebView2 window (Edge runtime is
// preinstalled on Windows 10/11).
func runNative(url string) {
	w := webview2.NewWithOptions(webview2.WebViewOptions{
		Debug:     false,
		AutoFocus: true,
		WindowOptions: webview2.WindowOptions{
			Title:  "Report Editor",
			Width:  1440,
			Height: 900,
			Center: true,
		},
	})
	if w == nil {
		openBrowser(url)
		return
	}
	defer w.Destroy()
	w.Navigate(url)
	w.Run()
}
