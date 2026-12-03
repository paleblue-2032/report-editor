package mathx

import (
	"strings"
)

// MathML renders the parsed expression as MathML for browsers and PDF printing.
func MathML(seq Seq) string {
	var sb strings.Builder
	sb.WriteString(`<math xmlns="http://www.w3.org/1998/Math/MathML" display="block"><mrow>`)
	writeMathMLSeq(&sb, seq)
	sb.WriteString(`</mrow></math>`)
	return sb.String()
}

// MathMLInline renders the expression for inline embedding.
func MathMLInline(seq Seq) string {
	var sb strings.Builder
	sb.WriteString(`<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow>`)
	writeMathMLSeq(&sb, seq)
	sb.WriteString(`</mrow></math>`)
	return sb.String()
}

func writeMathMLSeq(sb *strings.Builder, seq Seq) {
	for _, n := range seq {
		writeMathMLNode(sb, n)
	}
}

func writeMathMLNode(sb *strings.Builder, n Node) {
	switch v := n.(type) {
	case Text:
		s := escapeXML(v.S)
		trim := strings.TrimSpace(v.S)
		switch {
		case s == "":
			return
		case strings.ContainsRune("∑∏∫∮", firstRune(v.S)):
			sb.WriteString("<mo>" + s + "</mo>")
		case isDigitLike(trim):
			sb.WriteString("<mn>" + s + "</mn>")
		case isOperatorLike(trim):
			sb.WriteString("<mo>" + s + "</mo>")
		case v.Upright:
			sb.WriteString(`<mi mathvariant="normal">` + s + `</mi>`)
		case v.Bold:
			sb.WriteString(`<mi mathvariant="bold">` + s + `</mi>`)
		default:
			sb.WriteString("<mi>" + s + "</mi>")
		}
	case Seq:
		sb.WriteString("<mrow>")
		writeMathMLSeq(sb, v)
		sb.WriteString("</mrow>")
	case Frac:
		sb.WriteString("<mfrac><mrow>")
		writeMathMLSeq(sb, v.Num)
		sb.WriteString("</mrow><mrow>")
		writeMathMLSeq(sb, v.Den)
		sb.WriteString("</mrow></mfrac>")
	case Sqrt:
		if len(v.Index) > 0 {
			sb.WriteString("<mroot><mrow>")
			writeMathMLSeq(sb, v.Body)
			sb.WriteString("</mrow><mrow>")
			writeMathMLSeq(sb, v.Index)
			sb.WriteString("</mrow></mroot>")
		} else {
			sb.WriteString("<msqrt><mrow>")
			writeMathMLSeq(sb, v.Body)
			sb.WriteString("</mrow></msqrt>")
		}
	case Script:
		base := "<mrow>"
		var b strings.Builder
		b.WriteString(base)
		writeMathMLSeq(&b, v.Base)
		b.WriteString("</mrow>")
		switch {
		case len(v.Sup) > 0 && len(v.Sub) > 0:
			sb.WriteString("<msubsup>" + b.String() + "<mrow>")
			writeMathMLSeq(sb, v.Sub)
			sb.WriteString("</mrow><mrow>")
			writeMathMLSeq(sb, v.Sup)
			sb.WriteString("</mrow></msubsup>")
		case len(v.Sup) > 0:
			sb.WriteString("<msup>" + b.String() + "<mrow>")
			writeMathMLSeq(sb, v.Sup)
			sb.WriteString("</mrow></msup>")
		default:
			sb.WriteString("<msub>" + b.String() + "<mrow>")
			writeMathMLSeq(sb, v.Sub)
			sb.WriteString("</mrow></msub>")
		}
	case Nary:
		sb.WriteString(`<mrow class="nary">`)
		if len(v.Under) > 0 || len(v.Over) > 0 {
			if v.HasLimit {
				// limits stacked above/below
				sb.WriteString("<munderover><mo>" + escapeXML(v.Op) + "</mo><mrow>")
				if len(v.Under) > 0 {
					writeMathMLSeq(sb, v.Under)
				}
				sb.WriteString("</mrow><mrow>")
				if len(v.Over) > 0 {
					writeMathMLSeq(sb, v.Over)
				}
				sb.WriteString("</mrow></munderover>")
			} else {
				sb.WriteString("<msubsup><mo>" + escapeXML(v.Op) + "</mo><mrow>")
				if len(v.Under) > 0 {
					writeMathMLSeq(sb, v.Under)
				}
				sb.WriteString("</mrow><mrow>")
				if len(v.Over) > 0 {
					writeMathMLSeq(sb, v.Over)
				}
				sb.WriteString("</mrow></msubsup>")
			}
		} else {
			sb.WriteString("<mo>" + escapeXML(v.Op) + "</mo>")
		}
		sb.WriteString("</mrow>")
	case Delim:
		sb.WriteString(`<mrow><mo fence="true">` + escapeXML(v.Open) + `</mo>`)
		writeMathMLSeq(sb, v.Body)
		sb.WriteString(`<mo fence="true">` + escapeXML(v.Close) + `</mo></mrow>`)
	case Accent:
		acc := map[string]string{"vec": "→", "bar": "¯", "hat": "^", "dot": "˙", "ddot": "¨", "tilde": "~"}[v.Kind]
		sb.WriteString("<mover><mrow>")
		writeMathMLSeq(sb, v.Body)
		sb.WriteString(`</mrow><mo>` + escapeXML(acc) + `</mo></mover>`)
	case LineBreak:
		sb.WriteString("<mspace linebreak=\"newline\"/>")
	}
}

func firstRune(s string) rune {
	for _, r := range s {
		return r
	}
	return 0
}

func isDigitLike(s string) bool {
	if s == "" {
		return false
	}
	for _, r := range s {
		if !(r >= '0' && r <= '9') && r != '.' {
			return false
		}
	}
	return true
}

func isOperatorLike(s string) bool {
	if s == "" {
		return false
	}
	for _, r := range s {
		if !strings.ContainsRune("+-−=×÷⋅±∓≤≥≠≈≡∞→←⇒∂∇∘°′…⋅%|()[]{}<>/", r) {
			return false
		}
	}
	return true
}

func escapeXML(s string) string {
	r := strings.NewReplacer("&", "&amp;", "<", "&lt;", ">", "&gt;", `"`, "&quot;")
	return r.Replace(s)
}
