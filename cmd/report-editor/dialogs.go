package main

import (
	"encoding/json"
	"net/http"
)

// The browser UI uses the File System Access API when available and falls back
// to these handlers, which surface native dialogs on the Go side.

func (s *server) handleDialogOpen(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Kind string `json:"kind"` // report | docx | image
	}
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		writeErr(w, err)
		return
	}
	path, err := openFileDialog(req.Kind)
	if err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, map[string]string{"path": path})
}

func (s *server) handleDialogSave(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Kind     string `json:"kind"` // report | docx | pdf | html
		Suggested string `json:"suggested"`
	}
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		writeErr(w, err)
		return
	}
	path, err := saveFileDialog(req.Kind, req.Suggested)
	if err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, map[string]string{"path": path})
}
