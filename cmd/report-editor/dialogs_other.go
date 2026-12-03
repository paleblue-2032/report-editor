//go:build !windows

package main

import (
	"fmt"
	"os/exec"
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
			args = append(args, "--file-filter=レポート (*.json)|*.json")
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
	return "", fmt.Errorf("ダイアログを利用できません（%s）", runtime.GOOS)
}

func trimNL(s string) string {
	for len(s) > 0 && (s[len(s)-1] == '\n' || s[len(s)-1] == '\r') {
		s = s[:len(s)-1]
	}
	return s
}
