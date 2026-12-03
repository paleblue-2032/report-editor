package main

import (
	"encoding/json"
	"net/http"

	"report-editor/internal/model"
)

func (s *server) handleLabels(w http.ResponseWriter, r *http.Request) {
	var doc model.Doc
	if err := json.NewDecoder(r.Body).Decode(&doc); err != nil {
		writeErr(w, err)
		return
	}
	writeJSON(w, map[string]interface{}{"labels": model.Labels(&doc)})
}
