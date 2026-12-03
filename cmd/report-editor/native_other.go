//go:build !windows

package main

// runNative is only used on Windows; the dev build serves the UI over HTTP.
func runNative(url string) {}
