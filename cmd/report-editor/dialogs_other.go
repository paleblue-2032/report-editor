//go:build !windows

package main

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
)

// On Linux/macOS the app runs as a local web server in the browser, so file
// dialogs are handled with zenity/kdialog when present, otherwise the UI falls
// back to entering paths manually.
func openFileDialog(kind string) (string, error) {
	if _, err := exec.LookPath("zenity"); err == nil {
		args := []string{"--file-selection", "--title=開く"}
		switch kind {
		case "report":
			args = append(args, "--file-filter=レポート (*.json;*.docx)|*.json *.docx", "--file-filter=Word (*.docx)|*.docx", "--file-filter=JSON (*.json)|*.json")
		case "docx":
			args = append(args, "--file-filter=Word (*.docx)|*.docx")
		case "image":
			args = append(args, "--file-filter=画像|*.png *.jpg *.jpeg *.gif")
		}
		out, err := exec.Command("zenity", args...).Output()
		if err == nil {
			return trimNL(string(out)), nil
		}
	}
	return "", fmt.Errorf("ダイアログを利用できません（%s）", runtime.GOOS)
}

func saveFileDialog(kind, suggested string) (string, error) {
	if _, err := exec.LookPath("zenity"); err == nil {
		args := []string{"--file-selection", "--save", "--title=保存", "--filename=" + suggested}
		out, err := exec.Command("zenity", args...).Output()
		if err == nil {
			return trimNL(string(out)), nil
		}
	}
	// Fallback for development: write to ~/Documents so the flow stays usable.
	home, err := os.UserHomeDir()
	if err != nil {
		return "", fmt.Errorf("ダイアログを利用できません（%s）", runtime.GOOS)
	}
	dir := filepath.Join(home, "Documents")
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return "", err
	}
	name := suggested
	if name == "" {
		name = "report"
	}
	return filepath.Join(dir, name), nil
}

func trimNL(s string) string {
	for len(s) > 0 && (s[len(s)-1] == '\n' || s[len(s)-1] == '\r') {
		s = s[:len(s)-1]
	}
	return s
}
