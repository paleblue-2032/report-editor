package main

import (
	"encoding/json"
	"net/http"

	"report-editor/internal/mathx"
)

// handleMath renders a TeX snippet to MathML. The editor uses it for live
// equation previews and for the inline chips so editing shows real math.
func (s *server) handleMath(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Tex     string `json:"tex"`
		Display bool   `json:"display"`
	}
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		writeErr(w, err)
		return
	}
	seq := mathx.Parse(req.Tex)
	out := mathx.MathMLInline(seq)
	if req.Display {
		out = mathx.MathML(seq)
	}
	writeJSON(w, map[string]string{"mathml": out})
}
