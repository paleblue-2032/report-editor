package html

import (
	"fmt"
	"strings"

	"report-editor/internal/mathx"
	"report-editor/internal/model"
)

// Render produces the full HTML document used both for the in-app preview and
// for PDF printing. In screen mode each page becomes a white A4 sheet and a
// small script scales it to the container so the preview stays readable.
func Render(doc *model.Doc, forPrint bool) string {
	labels := model.Labels(doc)
	var sb strings.Builder
	sb.WriteString(`<!doctype html><html lang="ja"><head><meta charset="utf-8">`)
	sb.WriteString(`<title>` + escape(doc.Title) + `</title>`)
	sb.WriteString(`<style>` + printCSS + `</style>`)
	sb.WriteString(`</head><body class="`)
	if forPrint {
		sb.WriteString("print")
	} else {
		sb.WriteString("screen")
	}
	sb.WriteString(`">`)

	sb.WriteString(`<section class="page cover">`)
	sb.WriteString(`<h1 class="title">` + escape(doc.Title) + `</h1>`)
	if doc.Subtitle != "" {
		sb.WriteString(`<p class="subtitle">` + escape(doc.Subtitle) + `</p>`)
	}
	sb.WriteString(`<div class="meta">`)
	meta := []struct{ label, value string }{
		{"実験日", doc.Meta.ExperimentDate},
		{"提出日", doc.Meta.SubmitDate},
		{"氏名", doc.Meta.Name},
		{"学籍番号", doc.Meta.StudentID},
	}
	for _, m := range meta {
		if m.value == "" {
			continue
		}
		sb.WriteString(`<div class="meta-row"><span class="meta-label">` + spaced(m.label) + `：</span><span>` + escape(m.value) + `</span></div>`)
	}
	sb.WriteString(`</div></section>`)

	sb.WriteString(`<section class="page body">`)
	for _, b := range doc.Blocks {
		switch b.Type {
		case model.TypeH1:
			sb.WriteString(`<h2 class="h1"><span class="num">` + escape(labels[b.ID]) + `</span> ` + inline(b.Content) + `</h2>`)
		case model.TypeH2:
			sb.WriteString(`<h3 class="h2"><span class="num">` + escape(labels[b.ID]) + `</span> ` + inline(b.Content) + `</h3>`)
		case model.TypeP:
			sb.WriteString(`<p>` + inline(b.Content) + `</p>`)
		case model.TypeList:
			sb.WriteString(`<div class="list"><span class="marker">` + escape(labels[b.ID]) + `</span><span class="list-body">` + inline(b.Content) + `</span></div>`)
		case model.TypeBullet:
			sb.WriteString(`<div class="bullet"><span class="marker">・</span><span class="list-body">` + inline(b.Content) + `</span></div>`)
		case model.TypeEquation:
			sb.WriteString(`<div class="equation">` + mathx.MathML(mathx.Parse(b.Content.MathSource())) + `</div>`)
		case model.TypeFigure:
			sb.WriteString(`<figure>`)
			if b.Image != "" {
				width := b.WidthCm
				if width <= 0 {
					width = 15
				}
				sb.WriteString(fmt.Sprintf(`<img src="%s" style="width:%.2fcm">`, b.Image, width))
			}
			caption := model.CaptionText(captionLabel(b.Label, labels[b.ID]), b.Caption)
			sb.WriteString(`<figcaption>` + escape(caption) + `</figcaption></figure>`)
		case model.TypeTable:
			caption := model.CaptionText(captionLabel(b.Label, labels[b.ID]), b.Caption)
			if caption != "" {
				sb.WriteString(`<div class="table-caption">` + escape(caption) + `</div>`)
			}
			sb.WriteString(`<table class="grid">`)
			for ri, row := range b.Rows {
				sb.WriteString(`<tr>`)
				for _, cell := range row {
					tag := "td"
					cls := ""
					if b.HasHeader && ri == 0 {
						tag = "th"
						cls = ` class="head"`
					}
					sb.WriteString(`<` + tag + cls + `>` + inline(cell) + `</` + tag + `>`)
				}
				sb.WriteString(`</tr>`)
			}
			sb.WriteString(`</table>`)
		case model.TypePageBreak:
			sb.WriteString(`<div class="pagebreak"></div>`)
		}
	}
	sb.WriteString(`</section>`)
	if !forPrint {
		sb.WriteString(screenFitScript)
	}
	sb.WriteString(`</body></html>`)
	return sb.String()
}

func captionLabel(explicit, auto string) string {
	if strings.TrimSpace(explicit) != "" {
		return explicit
	}
	return auto
}

func inline(rt model.RichText) string {
	var sb strings.Builder
	for _, r := range rt {
		if r.Math != "" {
			sb.WriteString(`<span class="m">` + mathx.MathMLInline(mathx.Parse(r.Math)) + `</span>`)
			continue
		}
		text := escape(r.Text)
		text = strings.ReplaceAll(text, "\n", "<br>")
		if r.Bold {
			text = `<strong>` + text + `</strong>`
		}
		if r.Italic {
			text = `<em>` + text + `</em>`
		}
		if r.Sub {
			text = `<sub>` + text + `</sub>`
		}
		if r.Sup {
			text = `<sup>` + text + `</sup>`
		}
		sb.WriteString(text)
	}
	return sb.String()
}

func escape(s string) string {
	r := strings.NewReplacer("&", "&amp;", "<", "&lt;", ">", "&gt;", `"`, "&quot;")
	return r.Replace(s)
}

// spaced inserts a thin gap between characters, matching the 均等割り label look.
func spaced(s string) string {
	runes := []rune(s)
	if len(runes) <= 1 {
		return s
	}
	var parts []string
	for _, r := range runes {
		parts = append(parts, string(r))
	}
	return strings.Join(parts, " ")
}
