package mathx

import (
	"fmt"
	"strings"
)

// OMML renders the expression as Office Math Markup (for docx).
func OMML(seq Seq) string {
	return `<m:oMath>` + ommlSeq(seq) + `</m:oMath>`
}

// OMMLPara renders a display equation paragraph body.
func OMMLPara(seq Seq) string {
	return `<m:oMathPara><m:oMath>` + ommlSeq(seq) + `</m:oMath></m:oMathPara>`
}

const mPr = `<w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr>`

func ommlRun(text string, props string) string {
	if text == "" {
		return ""
	}
	return `<m:r>` + mPr + props + `<m:t xml:space="preserve">` + escapeXML(text) + `</m:t></m:r>`
}

func ctrl() string {
	return `<m:ctrlPr>` + mPr + `</m:ctrlPr>`
}

func ommlSeq(seq Seq) string {
	var sb strings.Builder
	for _, n := range seq {
		sb.WriteString(ommlNode(n))
	}
	return sb.String()
}

func ommlNode(n Node) string {
	switch v := n.(type) {
	case Text:
		var props string
		if v.Upright {
			props = `<m:rPr><m:sty m:val="p"/></m:rPr>`
		}
		if v.Italic {
			// default OMML runs are italic for variables; keep as is.
			props = ""
		}
		if v.Bold {
			props += `<m:rPr><m:sty m:val="b"/></m:rPr>`
		}
		return ommlRun(v.S, props)
	case Seq:
		return ommlSeq(v)
	case Frac:
		return `<m:f>` + `<m:fPr>` + ctrl() + `</m:fPr>` +
			`<m:num>` + ommlSeq(v.Num) + `</m:num>` +
			`<m:den>` + ommlSeq(v.Den) + `</m:den></m:f>`
	case Sqrt:
		if len(v.Index) > 0 {
			return `<m:rad><m:radPr><m:degHide m:val="0"/>` + ctrl() + `</m:radPr>` +
				`<m:deg>` + ommlSeq(v.Index) + `</m:deg>` +
				`<m:e>` + ommlSeq(v.Body) + `</m:e></m:rad>`
		}
		return `<m:rad><m:radPr><m:degHide m:val="1"/>` + ctrl() + `</m:radPr>` +
			`<m:deg/><m:e>` + ommlSeq(v.Body) + `</m:e></m:rad>`
	case Script:
		base := `<m:e>` + ommlSeq(v.Base) + `</m:e>`
		switch {
		case len(v.Sup) > 0 && len(v.Sub) > 0:
			return `<m:sSubSup><m:sSubSupPr>` + ctrl() + `</m:sSubSupPr>` + base +
				`<m:sub>` + ommlSeq(v.Sub) + `</m:sub>` +
				`<m:sup>` + ommlSeq(v.Sup) + `</m:sup></m:sSubSup>`
		case len(v.Sup) > 0:
			return `<m:sSup><m:sSupPr>` + ctrl() + `</m:sSupPr>` + base +
				`<m:sup>` + ommlSeq(v.Sup) + `</m:sup></m:sSup>`
		default:
			return `<m:sSub><m:sSubPr>` + ctrl() + `</m:sSubPr>` + base +
				`<m:sub>` + ommlSeq(v.Sub) + `</m:sub></m:sSub>`
		}
	case Nary:
		chr := map[string]string{"∑": "∑", "∏": "∏", "∫": "∫", "∮": "∮"}[v.Op]
		if chr == "" {
			// lim and other named operators.
			if len(v.Over) > 0 {
				return `<m:limUpp><m:e>` + ommlRun(v.Op, `<m:rPr><m:sty m:val="p"/></m:rPr>`) + `</m:e>` +
					`<m:lim>` + ommlSeq(v.Over) + `</m:lim></m:limUpp>`
			}
			return ommlRun(v.Op, `<m:rPr><m:sty m:val="p"/></m:rPr>`)
		}
		hasSub := len(v.Under) > 0
		hasSup := len(v.Over) > 0
		var pr strings.Builder
		pr.WriteString(`<m:naryPr>`)
		pr.WriteString(`<m:chr m:val="` + chr + `"/>`)
		if !hasSub {
			pr.WriteString(`<m:subHide m:val="1"/>`)
		}
		if !hasSup {
			pr.WriteString(`<m:supHide m:val="1"/>`)
		}
		pr.WriteString(ctrl())
		pr.WriteString(`</m:naryPr>`)
		return `<m:nary>` + pr.String() +
			`<m:sub>` + ommlSeq(v.Under) + `</m:sub>` +
			`<m:sup>` + ommlSeq(v.Over) + `</m:sup>` +
			`<m:e/>` +
			`</m:nary>`
	case Delim:
		pr := `<m:dPr>`
		if v.Open != "(" {
			pr += `<m:begChr m:val="` + escapeXML(v.Open) + `"/>`
		}
		if v.Close != ")" {
			pr += `<m:endChr m:val="` + escapeXML(v.Close) + `"/>`
		}
		pr += ctrl() + `</m:dPr>`
		return `<m:d>` + pr + `<m:e>` + ommlSeq(v.Body) + `</m:e></m:d>`
	case Accent:
		chr := map[string]string{"vec": "⃗", "bar": "¯", "hat": "ˆ", "dot": "˙", "ddot": "¨", "tilde": "~"}[v.Kind]
		return `<m:acc><m:accPr><m:chr m:val="` + chr + `"/>` + ctrl() + `</m:accPr>` +
			`<m:e>` + ommlSeq(v.Body) + `</m:e></m:acc>`
	case LineBreak:
		return `<m:r><m:br/></m:r>`
	}
	return ""
}

// PrettyText converts OMML-ish text to readable TeX for the equation layer.
// It is a loose helper used in tests/debug.
func PrettyText(seq Seq) string {
	var sb strings.Builder
	var walk func(Seq)
	walk = func(s Seq) {
		for _, n := range s {
			switch v := n.(type) {
			case Text:
				sb.WriteString(v.S)
			case Seq:
				walk(v)
			case Frac:
				sb.WriteString("\\frac{")
				walk(v.Num)
				sb.WriteString("}{")
				walk(v.Den)
				sb.WriteString("}")
			case Sqrt:
				sb.WriteString("\\sqrt{")
				walk(v.Body)
				sb.WriteString("}")
			case Script:
				walk(v.Base)
				if len(v.Sub) > 0 {
					sb.WriteString("_{")
					walk(v.Sub)
					sb.WriteString("}")
				}
				if len(v.Sup) > 0 {
					sb.WriteString("^{")
					walk(v.Sup)
					sb.WriteString("}")
				}
			case Nary:
				sb.WriteString(fmt.Sprintf("\\op{%s}", v.Op))
			}
		}
	}
	walk(seq)
	return sb.String()
}
