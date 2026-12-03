//go:build windows

package main

import (
	"fmt"
	"os/exec"
	"strings"
	"syscall"
	"unsafe"
)

var (
	user32           = syscall.NewLazyDLL("comdlg32.dll")
	procGetOpenFile  = user32.NewProc("GetOpenFileNameW")
	procGetSaveFile  = user32.NewProc("GetSaveFileNameW")
	kernel32         = syscall.NewLazyDLL("kernel32.dll")
	procCommDlgExtendedError = user32.NewProc("CommDlgExtendedError")
)

type openFileName struct {
	lStructSize       uint32
	hwndOwner         uintptr
	hInstance         uintptr
	lpstrFilter       *uint16
	lpstrCustomFilter *uint16
	nMaxCustFilter    uint32
	nFilterIndex      uint32
	lpstrFile         *uint16
	nMaxFile          uint32
	lpstrFileTitle    *uint16
	nMaxFileTitle     uint32
	lpstrInitialDir   *uint16
	lpstrTitle        *uint16
	flags             uint32
	nFileOffset       uint16
	nFileExtension    uint16
	lpstrDefExt       *uint16
	lCustData         uintptr
	lpfnHook          uintptr
	lpTemplateName    *uint16
	pvReserved        uintptr
	dwReserved        uint32
	flagsEx           uint32
}

const (
	ofnOverwritePrompt = 0x00000002
	ofnNoChangeDir     = 0x00000008
	ofnPathMustExist   = 0x00000800
	ofnFileMustExist   = 0x00001000
	ofnExplorer        = 0x00080000
)

func filter(kind string) (string, string) {
	switch kind {
	case "report":
		return "レポート (*.report.json;*.docx)\x00*.report.json;*.docx\x00JSON (*.json)\x00*.json\x00Word 文書 (*.docx)\x00*.docx\x00\x00", "report.json"
	case "docx":
		return "Word 文書 (*.docx)\x00*.docx\x00\x00", "docx"
	case "pdf":
		return "PDF (*.pdf)\x00*.pdf\x00\x00", "pdf"
	case "html":
		return "HTML (*.html)\x00*.html\x00\x00", "html"
	case "image":
		return "画像 (*.png;*.jpg;*.jpeg;*.gif)\x00*.png;*.jpg;*.jpeg;*.gif\x00\x00", ""
	}
	return "すべてのファイル (*.*)\x00*.*\x00\x00", ""
}

func openFileDialog(kind string) (string, error) {
	f, _ := filter(kind)
	filt, _ := syscall.UTF16PtrFromString(f)
	title, _ := syscall.UTF16PtrFromString("開く")
	buf := make([]uint16, 4096)
	ofn := openFileName{
		lStructSize: uint32(unsafe.Sizeof(openFileName{})),
		lpstrFilter: filt,
		lpstrFile:   &buf[0],
		nMaxFile:    uint32(len(buf)),
		lpstrTitle:  title,
		flags:       ofnExplorer | ofnFileMustExist | ofnPathMustExist | ofnNoChangeDir,
	}
	ret, _, _ := procGetOpenFile.Call(uintptr(unsafe.Pointer(&ofn)))
	if ret == 0 {
		return "", fmt.Errorf("キャンセルされました")
	}
	return syscall.UTF16ToString(buf), nil
}

func saveFileDialog(kind, suggested string) (string, error) {
	f, defExt := filter(kind)
	filt, _ := syscall.UTF16PtrFromString(f)
	title, _ := syscall.UTF16PtrFromString("保存")
	ext, _ := syscall.UTF16PtrFromString(defExt)
	buf := make([]uint16, 4096)
	if suggested != "" {
		u, _ := syscall.UTF16FromString(suggested)
		copy(buf, u)
	}
	ofn := openFileName{
		lStructSize: uint32(unsafe.Sizeof(openFileName{})),
		lpstrFilter: filt,
		lpstrFile:   &buf[0],
		nMaxFile:    uint32(len(buf)),
		lpstrTitle:  title,
		lpstrDefExt: ext,
		flags:       ofnExplorer | ofnOverwritePrompt | ofnPathMustExist | ofnNoChangeDir,
	}
	ret, _, _ := procGetSaveFile.Call(uintptr(unsafe.Pointer(&ofn)))
	if ret == 0 {
		return "", fmt.Errorf("キャンセルされました")
	}
	return syscall.UTF16ToString(buf), nil
}

// openWithExplorer reveals a file in Explorer.
func openPath(path string) error {
	return exec.Command("rundll32", "url.dll,FileProtocolHandler", path).Start()
}

var _ = kernel32
var _ = strings.TrimSpace
