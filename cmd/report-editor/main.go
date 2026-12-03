package main

import (
	"embed"
	"encoding/base64"
	"encoding/json"
	"fmt"
	"io"
	"io/fs"
	"mime"
	"net"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"sync"
	"time"

	"report-editor/internal/docx"
	"report-editor/internal/html"
	"report-editor/internal/model"
	"report-editor/internal/pdf"
)

//go:embed web/*
var webFS embed.FS

type server struct {
	mu    sync.Mutex
	doc   *model.Doc
	path  string // last .report JSON path
	dirty bool
	addr  string
}

func main() {
	s := &server{doc: model.NewDocument()}
	if len(os.Args) > 1 && !strings.HasPrefix(os.Args[1], "-") {
		if err := s.loadDoc(os.Args[1]); err != nil {
			fmt.Fprintln(os.Stderr, "open:", err)
		}
	}
	mux := http.NewServeMux()
	mux.HandleFunc("/api/doc", s.handleDoc)
	mux.HandleFunc("/api/save", s.handleSave)
	mux.HandleFunc("/api/open", s.handleOpen)
	mux.HandleFunc("/api/export/docx", s.handleExportDocx)
	mux.HandleFunc("/api/export/pdf", s.handleExportPDF)
	mux.HandleFunc("/api/export/html", s.handleExportHTML)
	mux.HandleFunc("/api/preview", s.handlePreview)
	mux.HandleFunc("/api/labels", s.handleLabels)
	mux.HandleFunc("/api/math", s.handleMath)
	mux.HandleFunc("/api/image", s.handleImage)
	mux.HandleFunc("/api/import/docx", s.handleImportDocx)
	mux.HandleFunc("/api/dialog/open", s.handleDialogOpen)
	mux.HandleFunc("/api/dialog/save", s.handleDialogSave)
	mux.Handle("/", s.staticHandler())

	// A stable port keeps localStorage (the autosaved draft) across launches;
	// if it is taken, fall back to a random free port.
	ln, err := net.Listen("tcp", "127.0.0.1:47821")
	if err != nil {
		ln, err = net.Listen("tcp", "127.0.0.1:0")
		if err != nil {
			panic(err)
		}
	}
	s.addr = ln.Addr().String()
	url := "http://" + s.addr + "/"
	fmt.Println(url)

	go func() {
		if err := http.Serve(ln, mux); err != nil {
			fmt.Fprintln(os.Stderr, "server:", err)
		}
	}()

	if runtime.GOOS == "windows" {
		runNative(url)
		return
	}
	// Dev mode: open the default browser and serve until killed.
	go func() {
		time.Sleep(150 * time.Millisecond)
		openBrowser(url)
	}()
	select {}
}

func openBrowser(url string) {
	var cmd *exec.Cmd
	switch runtime.GOOS {
	case "darwin":
		cmd = exec.Command("open", url)
	case "windows":
		cmd = exec.Command("rundll32", "url.dll,FileProtocolHandler", url)
	default:
		cmd = exec.Command("xdg-open", url)
	}
	_ = cmd.Start()
}

func (s *server) staticHandler() http.Handler {
	sub, err := fs.Sub(webFS, "web")
	if err != nil {
		panic(err)
	}
	fileServer := http.FileServer(http.FS(sub))
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if mt := mime.TypeByExtension(filepath.Ext(r.URL.Path)); mt != "" {
			w.Header().Set("Content-Type", mt)
		}
		fileServer.ServeHTTP(w, r)
	})
}

func writeJSON(w http.ResponseWriter, v interface{}) {
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(v)
}

func writeErr(w http.ResponseWriter, err error) {
	w.WriteHeader(http.StatusBadRequest)
	writeJSON(w, map[string]string{"error": err.Error()})
}

func (s *server) handleDoc(w http.ResponseWriter, r *http.Request) {
	switch r.Method {
	case http.MethodGet:
		s.mu.Lock()
		defer s.mu.Unlock()
		writeJSON(w, map[string]interface{}{"doc": s.doc, "path": s.path})
	case http.MethodPost:
		var doc model.Doc
		if err := json.NewDecoder(r.Body).Decode(&doc); err != nil {
			writeErr(w, err)
			return
		}
		s.mu.Lock()
		s.doc = &doc
		s.dirty = true
		s.mu.Unlock()
		writeJSON(w, map[string]bool{"ok": true})
	default:
		w.WriteHeader(http.StatusMethodNotAllowed)
	}
}

func (s *server) handlePreview(w http.ResponseWriter, r *http.Request) {
	var doc model.Doc
	if err := json.NewDecoder(r.Body).Decode(&doc); err != nil {
		writeErr(w, err)
		return
	}
	forPrint := r.URL.Query().Get("print") == "1"
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	io.WriteString(w, html.Render(&doc, forPrint))
}

func (s *server) handleExportDocx(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Doc  *model.Doc `json:"doc"`
		Path string     `json:"path"`
	}
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		writeErr(w, err)
		return
	}
	res, err := docx.Export(req.Doc)
	if err != nil {
		writeErr(w, err)
		return
	}
	if err := os.WriteFile(req.Path, res.Data, 0o644); err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, map[string]string{"path": req.Path})
}

func (s *server) handleExportHTML(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Doc  *model.Doc `json:"doc"`
		Path string     `json:"path"`
	}
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		writeErr(w, err)
		return
	}
	if err := os.WriteFile(req.Path, []byte(html.Render(req.Doc, true)), 0o644); err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, map[string]string{"path": req.Path})
}

func (s *server) handleExportPDF(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Doc  *model.Doc `json:"doc"`
		Path string     `json:"path"`
	}
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		writeErr(w, err)
		return
	}
	browser, err := pdf.Find()
	if err != nil {
		writeErr(w, err)
		return
	}
	dir := os.TempDir()
	tmpHTML := filepath.Join(dir, fmt.Sprintf("report-editor-%d.html", time.Now().UnixNano()))
	if err := os.WriteFile(tmpHTML, []byte(html.Render(req.Doc, true)), 0o644); err != nil {
		writeErr(w, err)
		return
	}
	defer os.Remove(tmpHTML)
	if err := pdf.PrintHTMLToPDF(r.Context(), browser, tmpHTML, req.Path); err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, map[string]string{"path": req.Path, "browser": browser.Name})
}

func (s *server) handleSave(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Path string     `json:"path"`
		Doc  *model.Doc `json:"doc"`
	}
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		writeErr(w, err)
		return
	}
	data, err := json.MarshalIndent(req.Doc, "", "  ")
	if err != nil {
		writeErr(w, err)
		return
	}
	if err := os.WriteFile(req.Path, data, 0o644); err != nil {
		writeErr(w, err)
		return
	}
	s.mu.Lock()
	s.path = req.Path
	s.doc = req.Doc
	s.dirty = false
	s.mu.Unlock()
	writeJSON(w, map[string]string{"path": req.Path})
}

func (s *server) handleOpen(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Path string `json:"path"`
	}
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		writeErr(w, err)
		return
	}
	data, err := os.ReadFile(req.Path)
	if err != nil {
		writeErr(w, err)
		return
	}
	var doc *model.Doc
	if strings.EqualFold(filepath.Ext(req.Path), ".docx") {
		doc, err = importDocx(data)
		if err != nil {
			writeErr(w, err)
			return
		}
	} else {
		doc = &model.Doc{}
		if err := json.Unmarshal(data, doc); err != nil {
			writeErr(w, err)
			return
		}
	}
	s.mu.Lock()
	s.doc = doc
	s.path = req.Path
	s.dirty = false
	s.mu.Unlock()
	writeJSON(w, map[string]interface{}{"doc": doc, "path": req.Path})
}

func (s *server) loadDoc(path string) error {
	data, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	if strings.EqualFold(filepath.Ext(path), ".docx") {
		doc, err := importDocx(data)
		if err != nil {
			return err
		}
		s.doc = doc
		return nil
	}
	var doc model.Doc
	if err := json.Unmarshal(data, &doc); err != nil {
		return err
	}
	s.doc = &doc
	s.path = path
	return nil
}

const maxImageBytes = 64 << 20

func (s *server) handleImage(w http.ResponseWriter, r *http.Request) {
	if err := r.ParseMultipartForm(maxImageBytes); err != nil {
		writeErr(w, err)
		return
	}
	file, header, err := r.FormFile("image")
	if err != nil {
		writeErr(w, err)
		return
	}
	defer file.Close()
	data, err := io.ReadAll(io.LimitReader(file, maxImageBytes))
	if err != nil {
		writeErr(w, err)
		return
	}
	mimeType := mime.TypeByExtension(filepath.Ext(header.Filename))
	if mimeType == "" {
		mimeType = http.DetectContentType(data)
	}
	writeJSON(w, map[string]string{
		"name":    header.Filename,
		"dataUrl": "data:" + mimeType + ";base64," + base64.StdEncoding.EncodeToString(data),
	})
}

func (s *server) handleImportDocx(w http.ResponseWriter, r *http.Request) {
	if err := r.ParseMultipartForm(maxImageBytes); err != nil {
		writeErr(w, err)
		return
	}
	file, _, err := r.FormFile("docx")
	if err != nil {
		writeErr(w, err)
		return
	}
	defer file.Close()
	data, err := io.ReadAll(io.LimitReader(file, maxImageBytes))
	if err != nil {
		writeErr(w, err)
		return
	}
	doc, err := importDocx(data)
	if err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, map[string]interface{}{"doc": doc})
}
