package docx

import (
	"fmt"
	"strings"

	"report-editor/internal/mathx"
	"report-editor/internal/model"
)

func runXML(r model.Run, bold bool) string {
	if r.Math != "" {
		return mathx.OMML(mathx.Parse(r.Math))
	}
	if r.Text == "" {
		return ""
	}
	var sb strings.Builder
	sb.WriteString(`<w:r><w:rPr><w:rFonts w:hint="eastAsia"/>`)
	if bold || r.Bold {
		sb.WriteString(`<w:b/>`)
	}
	if r.Italic {
		sb.WriteString(`<w:i/>`)
	}
	if r.Sub {
		sb.WriteString(`<w:vertAlign w:val="subscript"/>`)
	}
	if r.Sup {
		sb.WriteString(`<w:vertAlign w:val="superscript"/>`)
	}
	sb.WriteString(`</w:rPr><w:t xml:space="preserve">` + escapeXML(r.Text) + `</w:t></w:r>`)
	return sb.String()
}

func runsXML(rt model.RichText, bold bool) string {
	var sb strings.Builder
	for _, r := range rt {
		sb.WriteString(runXML(r, bold))
	}
	return sb.String()
}

// coverXML reproduces the analysed cover: centered 28pt bold title (two lines),
// blank space, then right-aligned meta block at ~5.5cm from the left margin.
func coverXML(d *model.Doc) string {
	var sb strings.Builder
	// Top spacer matching the original (a few empty 12pt paragraphs).
	for i := 0; i < 5; i++ {
		sb.WriteString(`<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/></w:pPr></w:p>`)
	}
	sb.WriteString(`<w:p><w:pPr><w:pStyle w:val="a3"/></w:pPr><w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">` + escapeXML(d.Title) + `</w:t></w:r></w:p>`)
	if d.Subtitle != "" {
		sb.WriteString(`<w:p><w:pPr><w:pStyle w:val="a3"/></w:pPr><w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">` + escapeXML(d.Subtitle) + `</w:t></w:r></w:p>`)
	}
	// Blank lines between title and meta.
	for i := 0; i < 9; i++ {
		sb.WriteString(`<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/></w:pPr></w:p>`)
	}
	meta := []struct{ label, value string }{
		{"実験日", d.Meta.ExperimentDate},
		{"提出日", d.Meta.SubmitDate},
		{"氏名", d.Meta.Name},
		{"学籍番号", d.Meta.StudentID},
	}
	for _, m := range meta {
		if m.value == "" {
			continue
		}
		sb.WriteString(`<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/><w:ind w:left="3720" w:firstLine="840"/></w:pPr>`)
		sb.WriteString(labelRun(m.label))
		sb.WriteString(`<w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t>：</w:t></w:r>`)
		sb.WriteString(`<w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">` + escapeXML(m.value) + `</w:t></w:r></w:p>`)
	}
	// Section break so the body starts on a new page.
	sb.WriteString(`<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/><w:sectPr>` +
		`<w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1985" w:right="1701" w:bottom="1701" w:left="1701" w:header="851" w:footer="992" w:gutter="0"/>` +
		`<w:cols w:space="425"/><w:docGrid w:type="lines" w:linePitch="360"/></w:sectPr></w:pPr></w:p>`)
	return sb.String()
}

// labelRun justifies a Japanese label to four character cells (実験日 etc.).
func labelRun(label string) string {
	runes := []rune(label)
	for i := 0; i < len(runes); i++ {
		var spacing string
		if i < len(runes)-1 {
			spacing = `<w:spacing w:val="240"/><w:kern w:val="0"/><w:fitText w:val="1200"/>`
		} else {
			spacing = `<w:kern w:val="0"/><w:fitText w:val="1200"/>`
		}
		_ = spacing
	}
	var sb strings.Builder
	// Keep it simple: full-width spaces between characters, like the original.
	sb.WriteString(`<w:r><w:rPr><w:rFonts w:hint="eastAsia"/><w:fitText w:val="1200"/></w:rPr><w:t xml:space="preserve">`)
	for i, r := range runes {
		if i > 0 {
			sb.WriteString(" ")
		}
		sb.WriteRune(r)
	}
	sb.WriteString(`</w:t></w:r>`)
	return sb.String()
}

// headingXML writes a level 1/2 heading matching the analysed formatting.
func headingXML(level int, label string, content model.RichText) string {
	var sb strings.Builder
	if level == 1 {
		sb.WriteString(`<w:p><w:pPr><w:pStyle w:val="1"/></w:pPr>`)
		sb.WriteString(`<w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">` + escapeXML(label) + ` </w:t></w:r>`)
		sb.WriteString(runsXML(content, false))
		sb.WriteString(`</w:p>`)
		return sb.String()
	}
	sb.WriteString(`<w:p><w:pPr><w:spacing w:before="120" w:after="40"/></w:pPr>`)
	sb.WriteString(`<w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">` + escapeXML(label) + ` </w:t></w:r>`)
	sb.WriteString(runsXML(content, false))
	sb.WriteString(`</w:p>`)
	return sb.String()
}

func paragraphXML(content model.RichText) string {
	if content.Empty() {
		return `<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/></w:pPr></w:p>`
	}
	return `<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/><w:ind w:firstLineChars="100" w:firstLine="240"/></w:pPr>` +
		runsXML(content, false) + `</w:p>`
}

// listXML writes a "（1）..." item with hanging indent.
func listXML(label string, content model.RichText) string {
	return `<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/><w:ind w:left="600" w:hangingChars="250" w:hanging="600"/></w:pPr>` +
		`<w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">` + escapeXML(label) + `</w:t></w:r>` +
		runsXML(content, false) + `</w:p>`
}

func bulletXML(content model.RichText) string {
	return `<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/></w:pPr>` +
		`<w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">・</w:t></w:r>` +
		runsXML(content, false) + `</w:p>`
}

func equationParaXML(seq mathx.Seq) string {
	return `<w:p><w:pPr><w:spacing w:beforeLines="50" w:before="180"/><w:ind w:leftChars="250" w:left="600"/></w:pPr>` +
		mathx.OMMLPara(seq) + `</w:p>`
}

var _ = fmt.Sprintf
