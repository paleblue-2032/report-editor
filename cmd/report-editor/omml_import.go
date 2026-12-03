package main

import (
	"regexp"
	"strings"
)

// ommlToTeX converts an Office Math fragment into the TeX-like subset the
// editor understands. It covers what the reports actually use: fractions,
// sub/superscripts, delimiters, radicals, n-ary operators and plain runs.
func ommlToTeX(src string) string {
	nodes := parseOMNodes(src)
	return strings.TrimSpace(renderOM(nodes))
}

type omNode struct {
	name     string
	children []omNode
	text     string
}

type omParser struct {
	src string
	pos int
}

func parseOMNodes(src string) []omNode {
	p := &omParser{src: src}
	return p.parseChildren("")
}

func (p *omParser) parseChildren(stop string) []omNode {
	var out []omNode
	for p.pos < len(p.src) {
		if stop != "" && strings.HasPrefix(p.src[p.pos:], "</m:"+stop+">") {
			p.pos += len("</m:" + stop + ">")
			return out
		}
		if !strings.HasPrefix(p.src[p.pos:], "<") {
			next := strings.IndexByte(p.src[p.pos:], '<')
			if next < 0 {
				break
			}
			p.pos += next
			continue
		}
		if strings.HasPrefix(p.src[p.pos:], "</") {
			end := strings.IndexByte(p.src[p.pos:], '>')
			if end < 0 {
				break
			}
			p.pos += end + 1
			continue
		}
		end := strings.IndexByte(p.src[p.pos:], '>')
		if end < 0 {
			break
		}
		raw := p.src[p.pos+1 : p.pos+end]
		p.pos += end + 1
		selfClosing := strings.HasSuffix(raw, "/")
		raw = strings.TrimSuffix(raw, "/")
		name := raw
		if i := strings.IndexAny(name, " \t\n"); i >= 0 {
			name = name[:i]
		}
		if !strings.HasPrefix(name, "m:") {
			// Elements from other namespaces (w:rPr, w:lastRenderedPageBreak...)
			// must be skipped as a whole; their close tags differ.
			if !selfClosing {
				p.skipElement(name)
			}
			continue
		}
		name = strings.TrimPrefix(name, "m:")
		node := omNode{name: name}
		switch name {
		case "t":
			textEnd := strings.Index(p.src[p.pos:], "</m:t>")
			if textEnd >= 0 {
				node.text = xmlUnescape(p.src[p.pos : p.pos+textEnd])
				p.pos += textEnd + len("</m:t>")
			}
			out = append(out, node)
			continue
		case "br":
			node.name = "br"
			out = append(out, node)
			continue
		}
		if selfClosing {
			out = append(out, node)
			continue
		}
		node.children = p.parseChildren(name)
		out = append(out, node)
	}
	return out
}

// skipElement consumes the rest of an element whose start tag was just read.
func (p *omParser) skipElement(name string) {
	open := "<" + name
	closeTag := "</" + name + ">"
	depth := 1
	for p.pos < len(p.src) {
		nextOpen := strings.Index(p.src[p.pos:], open)
		nextClose := strings.Index(p.src[p.pos:], closeTag)
		if nextClose < 0 {
			return
		}
		if nextOpen >= 0 && nextOpen < nextClose {
			end := strings.IndexByte(p.src[p.pos+nextOpen:], '>')
			if end < 0 {
				return
			}
			tagText := p.src[p.pos+nextOpen : p.pos+nextOpen+end+1]
			if !strings.HasSuffix(tagText, "/>") {
				depth++
			}
			p.pos += nextOpen + end + 1
			continue
		}
		depth--
		p.pos += nextClose + len(closeTag)
		if depth == 0 {
			return
		}
	}
}

func isPropertyTag(name string) bool {
	switch name {
	case "rPr", "ctrlPr", "fPr", "dPr", "radPr", "naryPr", "sSubPr", "sSupPr",
		"sSubSupPr", "accPr", "funcPr", "limLowPr", "limUppPr", "barPr", "groupChrPr",
		"eqArrPr", "mPr", "oMathParaPr", "borderBoxPr", "boxPr", "phantPr",
		"degHide", "subHide", "supHide", "chr", "begChr", "endChr", "type",
		"sty", "lit", "nor", "aln", "grow", "pos", "vertJc":
		return true
	}
	return false
}

func renderOM(nodes []omNode) string {
	var sb strings.Builder
	for _, n := range nodes {
		sb.WriteString(renderOMNode(n))
	}
	return sb.String()
}

func renderOMNode(n omNode) string {
	switch n.name {
	case "oMath", "oMathPara", "e", "num", "den", "sub", "sup", "deg", "lim", "fName", "groupChr":
		return renderOM(n.children)
	case "r":
		return renderOM(n.children)
	case "t":
		return escapeTeX(n.text)
	case "br":
		return `\\ `
	case "f":
		num := renderOM(childrenNamed(n, "num"))
		den := renderOM(childrenNamed(n, "den"))
		return `\frac{` + num + `}{` + den + `}`
	case "sSub":
		base := renderOM(childrenNamed(n, "e"))
		sub := renderOM(childrenNamed(n, "sub"))
		return base + `_{` + sub + `}`
	case "sSup":
		base := renderOM(childrenNamed(n, "e"))
		sup := renderOM(childrenNamed(n, "sup"))
		return base + `^{` + sup + `}`
	case "sSubSup":
		base := renderOM(childrenNamed(n, "e"))
		sub := renderOM(childrenNamed(n, "sub"))
		sup := renderOM(childrenNamed(n, "sup"))
		return base + `_{` + sub + `}^{` + sup + `}`
	case "d":
		begin, end := "(", ")"
		if pr := firstChild(n, "dPr"); pr != nil {
			if v := charValue(*pr, "begChr"); v != "" {
				begin = delimTex(v)
			}
			if v := charValue(*pr, "endChr"); v != "" {
				end = delimTex(v)
			}
		}
		body := renderOM(childrenNamed(n, "e"))
		return `\left` + begin + ` ` + body + ` \right` + end
	case "rad":
		body := renderOM(childrenNamed(n, "e"))
		deg := renderOM(childrenNamed(n, "deg"))
		if strings.TrimSpace(deg) != "" {
			return `\sqrt[` + deg + `]{` + body + `}`
		}
		return `\sqrt{` + body + `}`
	case "nary":
		chr := naryCharFromSource(n)
		sub := renderOM(childrenNamed(n, "sub"))
		sup := renderOM(childrenNamed(n, "sup"))
		if chr != "" {
			out := chr
			if strings.TrimSpace(sub) != "" {
				out += `_{` + sub + `}`
			}
			if strings.TrimSpace(sup) != "" {
				out += `^{` + sup + `}`
			}
			return out
		}
		return ""
	case "acc":
		body := renderOM(childrenNamed(n, "e"))
		return body
	}
	if isPropertyTag(n.name) {
		return ""
	}
	return renderOM(n.children)
}

func childrenNamed(n omNode, name string) []omNode {
	for _, c := range n.children {
		if c.name == name {
			return c.children
		}
	}
	return nil
}

func naryCharFromSource(n omNode) string {
	if pr := firstChild(n, "naryPr"); pr != nil {
		switch charValue(*pr, "chr") {
		case "∑":
			return `\sum`
		case "∏":
			return `\prod`
		case "∫":
			return `\int`
		case "∮":
			return `\oint`
		case "":
			return `\sum`
		default:
			return `\sum`
		}
	}
	return `\sum`
}

func firstChild(n omNode, name string) *omNode {
	for i := range n.children {
		if n.children[i].name == name {
			return &n.children[i]
		}
	}
	return nil
}

func charValue(n omNode, name string) string {
	if c := firstChild(n, name); c != nil {
		return strings.TrimSpace(c.text)
	}
	return ""
}

func delimTex(s string) string {
	switch s {
	case "(", ")":
		return s
	case "[", "]":
		return s
	case "{", "}":
		return `\{`
	case "|":
		return "|"
	case "‖":
		return `\|`
	case "":
		return "."
	}
	return s
}

var _ = regexp.MustCompile

func escapeTeX(s string) string {
	if s == "" {
		return ""
	}
	r := strings.NewReplacer(
		`\`, `\backslash `,
		"{", `\{`,
		"}", `\}`,
		"_", `\_`,
		"^", `\^{}`,
		"&", `\&`,
		"%", `\%`,
		"#", `\#`,
	)
	out := r.Replace(s)
	greek := map[string]string{
		"α": `\alpha`, "β": `\beta`, "γ": `\gamma`, "δ": `\delta`,
		"ε": `\epsilon`, "θ": `\theta`, "λ": `\lambda`, "μ": `\mu`,
		"π": `\pi`, "ρ": `\rho`, "σ": `\sigma`, "τ": `\tau`,
		"φ": `\phi`, "ω": `\omega`, "Γ": `\Gamma`, "Δ": `\Delta`,
		"Θ": `\Theta`, "Λ": `\Lambda`, "Σ": `\Sigma`, "Φ": `\Phi`,
		"Ψ": `\Psi`, "Ω": `\Omega`, "∞": `\infty`, "→": `\to`,
	}
	for k, v := range greek {
		out = strings.ReplaceAll(out, k, v+" ")
	}
	return out
}

func xmlUnescape(s string) string {
	r := strings.NewReplacer("&amp;", "&", "&lt;", "<", "&gt;", ">", "&quot;", `"`, "&apos;", "'")
	return r.Replace(s)
}
