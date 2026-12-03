package pdf

import (
	"context"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"time"
)

// Browser describes a Chromium-based executable that can print HTML to PDF.
type Browser struct {
	Path string
	Name string
}

// Find locates Chrome or Edge on the current system.
func Find() (Browser, error) {
	var candidates []Browser
	if runtime.GOOS == "windows" {
		programFiles := os.Getenv("ProgramFiles")
		programFilesX86 := os.Getenv("ProgramFiles(x86)")
		localAppData := os.Getenv("LOCALAPPDATA")
		candidates = []Browser{
			{filepath.Join(programFiles, `Google\Chrome\Application\chrome.exe`), "Chrome"},
			{filepath.Join(programFilesX86, `Google\Chrome\Application\chrome.exe`), "Chrome"},
			{filepath.Join(localAppData, `Google\Chrome\Application\chrome.exe`), "Chrome"},
			{filepath.Join(programFiles, `Microsoft\Edge\Application\msedge.exe`), "Edge"},
			{filepath.Join(programFilesX86, `Microsoft\Edge\Application\msedge.exe`), "Edge"},
		}
	} else {
		for _, name := range []string{"google-chrome-stable", "google-chrome", "chromium", "chromium-browser", "microsoft-edge-stable", "microsoft-edge", "brave-browser"} {
			if path, err := exec.LookPath(name); err == nil {
				candidates = append(candidates, Browser{path, name})
			}
		}
	}
	for _, c := range candidates {
		if _, err := os.Stat(c.Path); err == nil {
			return c, nil
		}
	}
	return Browser{}, fmt.Errorf("Chrome / Edge が見つかりません")
}

// PrintHTMLToPDF renders an HTML file to a PDF file using headless Chromium.
func PrintHTMLToPDF(ctx context.Context, b Browser, htmlPath, pdfPath string) error {
	absPDF, err := filepath.Abs(pdfPath)
	if err != nil {
		return err
	}
	_ = os.Remove(absPDF)
	args := []string{
		"--headless=new",
		"--disable-gpu",
		"--no-sandbox",
		"--no-pdf-header-footer",
		"--print-to-pdf-no-header",
		"--run-all-compositor-stages-before-draw",
		"--virtual-time-budget=10000",
		"--print-to-pdf=" + absPDF,
		"file:///" + strings.TrimPrefix(filepath.ToSlash(htmlPath), "/"),
	}
	if runtime.GOOS == "windows" {
		// Windows file URLs need three slashes after normalisation.
		args[len(args)-1] = "file:///" + strings.TrimPrefix(filepath.ToSlash(htmlPath), "/")
	} else {
		args[len(args)-1] = "file://" + filepath.ToSlash(htmlPath)
	}
	cctx, cancel := context.WithTimeout(ctx, 90*time.Second)
	defer cancel()
	cmd := exec.CommandContext(cctx, b.Path, args...)
	out, err := cmd.CombinedOutput()
	if err != nil {
		return fmt.Errorf("PDF 生成に失敗: %v\n%s", err, string(out))
	}
	info, err := os.Stat(absPDF)
	if err != nil || info.Size() == 0 {
		return fmt.Errorf("PDF が生成されませんでした: %s", string(out))
	}
	return nil
}

// PrintURLToPDF renders an already-navigated page. Kept for the dev server mode.
func PrintURLToPDF(ctx context.Context, b Browser, url, pdfPath string) error {
	absPDF, err := filepath.Abs(pdfPath)
	if err != nil {
		return err
	}
	_ = os.Remove(absPDF)
	args := []string{
		"--headless=new",
		"--disable-gpu",
		"--no-sandbox",
		"--no-pdf-header-footer",
		"--virtual-time-budget=10000",
		"--print-to-pdf=" + absPDF,
		url,
	}
	cctx, cancel := context.WithTimeout(ctx, 90*time.Second)
	defer cancel()
	out, err := exec.CommandContext(cctx, b.Path, args...).CombinedOutput()
	if err != nil {
		return fmt.Errorf("PDF 生成に失敗: %v\n%s", err, string(out))
	}
	info, err := os.Stat(absPDF)
	if err != nil || info.Size() == 0 {
		return fmt.Errorf("PDF が生成されませんでした: %s", string(out))
	}
	return nil
}
