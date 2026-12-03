package model

import (
	"fmt"
	"strings"
)

// Doc is a whole report document.
type Doc struct {
	Version  int     `json:"version"`
	Title    string  `json:"title"`
	Subtitle string  `json:"subtitle"`
	Meta     Meta    `json:"meta"`
	Blocks   []Block `json:"blocks"`
}

type Meta struct {
	ExperimentDate string `json:"experimentDate"`
	SubmitDate     string `json:"submitDate"`
	Name           string `json:"name"`
	StudentID      string `json:"studentId"`
}

// Run is an inline piece of text. Math runs carry TeX source in Math.
type Run struct {
	Text   string `json:"text,omitempty"`
	Math   string `json:"math,omitempty"`
	Bold   bool   `json:"bold,omitempty"`
	Italic bool   `json:"italic,omitempty"`
	Sub    bool   `json:"sub,omitempty"`
	Sup    bool   `json:"sup,omitempty"`
}

type RichText []Run

const (
	TypeH1       = "h1"
	TypeH2       = "h2"
	TypeP        = "p"
	TypeList     = "list"
	TypeBullet   = "bullet"
	TypeFigure   = "figure"
	TypeTable    = "table"
	TypeEquation = "equation"
	TypePageBreak = "pagebreak"
)

type Block struct {
	ID      string   `json:"id"`
	Type    string   `json:"type"`
	Content RichText `json:"content,omitempty"`

	// list / bullet
	AutoNumber *bool  `json:"autoNumber,omitempty"`
	Marker     string `json:"marker,omitempty"`

	// figure
	Image     string  `json:"image,omitempty"` // data URL
	ImageName string  `json:"imageName,omitempty"`
	WidthCm   float64 `json:"widthCm,omitempty"`
	Caption   string  `json:"caption,omitempty"`

	// figure / table
	Label string `json:"label,omitempty"` // custom label such as "図6a" / "表1"

	// table
	Rows      [][]RichText `json:"rows,omitempty"`
	HasHeader bool         `json:"hasHeader,omitempty"`
}

// Labels computes automatic numbering for headings, list items, figures and
// tables. Custom labels win over automatic ones but do not stop the counter.
func Labels(doc *Doc) map[string]string {
	out := map[string]string{}
	h1, h2, li, fig, tbl := 0, 0, 0, 0, 0
	for _, b := range doc.Blocks {
		switch b.Type {
		case TypeH1:
			h1++
			h2 = 0
			li = 0
			out[b.ID] = fmt.Sprintf("%d.", h1)
		case TypeH2:
			h2++
			out[b.ID] = fmt.Sprintf("%d.%d", h1, h2)
		case TypeList:
			if b.AutoNumber != nil && !*b.AutoNumber {
				out[b.ID] = b.Marker
			} else {
				li++
				out[b.ID] = fmt.Sprintf("（%d）", li)
			}
		case TypeBullet:
			out[b.ID] = "・"
		case TypeFigure:
			fig++
			if b.Label != "" {
				out[b.ID] = b.Label
			} else {
				out[b.ID] = fmt.Sprintf("図%d", fig)
			}
		case TypeTable:
			tbl++
			if b.Label != "" {
				out[b.ID] = b.Label
			} else {
				out[b.ID] = fmt.Sprintf("表%d", tbl)
			}
		}
	}
	return out
}

// Plain returns the plain text of rich text, with math rendered as $tex$.
func (r RichText) Plain() string {
	var sb strings.Builder
	for _, run := range r {
		if run.Math != "" {
			sb.WriteString("$")
			sb.WriteString(run.Math)
			sb.WriteString("$")
			continue
		}
		sb.WriteString(run.Text)
	}
	return sb.String()
}

// CaptionText returns the full caption line including its figure/table label.
func CaptionText(label, caption string) string {
	label = strings.TrimSpace(label)
	caption = strings.TrimSpace(caption)
	switch {
	case label != "" && caption != "":
		return label + "\u3000" + caption
	case label != "":
		return label
	default:
		return caption
	}
}

// MathSource returns the TeX source for an equation block: the first math run
// if present, otherwise the plain text (so users can paste TeX directly).
func (r RichText) MathSource() string {
	for _, run := range r {
		if run.Math != "" {
			return run.Math
		}
	}
	return r.Plain()
}

func (r RichText) Empty() bool {
	for _, run := range r {
		if strings.TrimSpace(run.Text) != "" || run.Math != "" {
			return false
		}
	}
	return true
}
