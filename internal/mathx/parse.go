package mathx

// Math is the parsed form of a small TeX-like subset. It is converted to
// MathML (preview/PDF) and OMML (docx) by the writers in this package.
//
// Supported syntax:
//
//	\frac{a}{b}  \sqrt{x}  \sqrt[n]{x}  x^{a}  x_{b}  x_{a}^{b}
//	\sum_{i=0}^{n} x   \int_{a}^{b} f   \lim_{x \to 0}
//	\alpha ... \Omega (Greek)  \sin \cos \tan \log \ln \exp \max \min
//	\left( ... \right)  \cdot \times \div \pm \mp \le \ge \ne \approx \infty
//	\vec{x} \bar{x} \hat{x} \dot{x} \mathrm{text} \text{text}
//
// Everything else is treated as literal text; a single character is italic.

type Node interface{}

type Seq []Node

type Text struct {
	S      string
	Italic bool
	Bold   bool
	Upright bool // function names, \mathrm, \text
}

type Frac struct{ Num, Den Seq }

type Sqrt struct {
	Index Seq // nil for square root
	Body  Seq
}

type Script struct {
	Base Seq
	Sup  Seq
	Sub  Seq
}

// Nary is a big operator with optional limits: sum, prod, int, lim.
type Nary struct {
	Op       string // "∑" "∏" "∫" "lim"
	Under    Seq
	Over     Seq
	SubSup   bool // integrals attach limits to the side
	HasLimit bool // lim/sum stack limits above/below
}

type Delim struct {
	Open, Close string
	Body        Seq
}

type Accent struct {
	Kind string // vec, bar, hat, dot
	Body Seq
}

type parser struct {
	src []rune
	pos int
}

func Parse(s string) Seq {
	p := &parser{src: []rune(s)}
	var out Seq
	for p.pos < len(p.src) {
		node, ok := p.parseAtom()
		if !ok {
			break
		}
		out = append(out, node)
	}
	return out
}

func (p *parser) peek() rune {
	if p.pos >= len(p.src) {
		return 0
	}
	return p.src[p.pos]
}

func (p *parser) eof() bool { return p.pos >= len(p.src) }

func (p *parser) skipSpace() {
	for !p.eof() && (p.src[p.pos] == ' ' || p.src[p.pos] == '\t' || p.src[p.pos] == '\n') {
		p.pos++
	}
}

func (p *parser) parseSeq(stopRune rune) Seq {
	var out Seq
	for {
		p.skipSpace()
		if p.eof() {
			return out
		}
		if stopRune != 0 && p.peek() == stopRune {
			return out
		}
		node, ok := p.parseAtom()
		if !ok {
			return out
		}
		out = append(out, node)
	}
}

func (p *parser) parseGroup() Seq {
	p.skipSpace()
	if p.peek() == '{' {
		p.pos++
		seq := p.parseSeq('}')
		if p.peek() == '}' {
			p.pos++
		}
		return seq
	}
	node, ok := p.parseAtom()
	if !ok {
		return nil
	}
	return Seq{node}
}

func (p *parser) parseCommand() (Node, bool) {
	// p.peek() == '\\'
	p.pos++
	start := p.pos
	for !p.eof() && isLetter(p.peek()) {
		p.pos++
	}
	name := string(p.src[start:p.pos])
	if name == "" {
		if p.eof() {
			return Text{S: "\\"}, true
		}
		c := p.src[p.pos]
		p.pos++
		return Text{S: string(c)}, true
	}

	switch name {
	case "frac":
		num := p.parseGroup()
		den := p.parseGroup()
		return Frac{Num: num, Den: den}, true
	case "sqrt":
		var idx Seq
		if p.peek() == '[' {
			p.pos++
			idx = p.parseSeq(']')
			if p.peek() == ']' {
				p.pos++
			}
		}
		body := p.parseGroup()
		return Sqrt{Index: idx, Body: body}, true
	case "sum", "prod":
		op := "∑"
		if name == "prod" {
			op = "∏"
		}
		return p.parseNary(op, false), true
	case "int", "oint":
		op := "∫"
		if name == "oint" {
			op = "∮"
		}
		return p.parseNary(op, true), true
	case "lim":
		n := Nary{Op: "lim", HasLimit: true}
		c := p.parseNaryLimits()
		n.Over = c
		return n, true
	case "left":
		return p.parseLeftRight(), true
	case "vec", "bar", "hat", "dot", "ddot", "tilde":
		return Accent{Kind: name, Body: p.parseGroup()}, true
	case "mathrm", "text", "operatorname":
		body := p.parseGroup()
		return Text{S: flatten(body), Upright: true}, true
	case "mathbf":
		body := p.parseGroup()
		return Text{S: flatten(body), Bold: true}, true
	case "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta",
		"iota", "kappa", "lambda", "mu", "nu", "xi", "pi", "rho", "sigma",
		"tau", "upsilon", "phi", "chi", "psi", "omega",
		"Gamma", "Delta", "Theta", "Lambda", "Xi", "Pi", "Sigma", "Phi",
		"Psi", "Omega":
		return Text{S: greek(name), Italic: true}, true
	case "sin", "cos", "tan", "cot", "sec", "csc", "log", "ln", "exp", "max",
		"min", "arg", "deg", "det", "dim", "gcd", "ker", "limsup", "liminf",
		"sinh", "cosh", "tanh":
		return Text{S: name, Upright: true}, true
	case "cdot":
		return Text{S: "⋅"}, true
	case "times":
		return Text{S: "×"}, true
	case "div":
		return Text{S: "÷"}, true
	case "pm":
		return Text{S: "±"}, true
	case "mp":
		return Text{S: "∓"}, true
	case "le", "leq":
		return Text{S: "≤"}, true
	case "ge", "geq":
		return Text{S: "≥"}, true
	case "ne", "neq":
		return Text{S: "≠"}, true
	case "approx":
		return Text{S: "≈"}, true
	case "equiv":
		return Text{S: "≡"}, true
	case "infty":
		return Text{S: "∞"}, true
	case "to", "rightarrow":
		return Text{S: "→"}, true
	case "leftarrow":
		return Text{S: "←"}, true
	case "Rightarrow":
		return Text{S: "⇒"}, true
	case "partial":
		return Text{S: "∂"}, true
	case "nabla":
		return Text{S: "∇"}, true
	case "circ":
		return Text{S: "∘"}, true
	case "degree":
		return Text{S: "°"}, true
	case "prime":
		return Text{S: "′"}, true
	case "dots", "ldots", "cdots":
		return Text{S: "…"}, true
	case "quad":
		return Text{S: "\u2003"}, true
	case "qquad":
		return Text{S: "\u2003\u2003"}, true
	case ",":
		return Text{S: "\u2009"}, true
	case ";":
		return Text{S: "\u2005"}, true
	case "!":
		return Seq{}, true
	case " ":
		return Text{S: " "}, true
	case "{" :
		return Text{S: "{"}, true
	case "}":
		return Text{S: "}"}, true
	case "|":
		return Text{S: "‖"}, true
	case "\\":
		return LineBreak{}, true
	}
	// Unknown command: render the name upright.
	return Text{S: name, Upright: true}, true
}

type LineBreak struct{}

func (p *parser) parseNary(op string, sideLimits bool) Node {
	n := Nary{Op: op, SubSup: sideLimits}
	// Optional sub/superscript directly after the operator.
	if p.peek() == '_' {
		p.pos++
		n.Under = p.parseGroup()
	}
	if p.peek() == '^' {
		p.pos++
		n.Over = p.parseGroup()
	}
	return n
}

func (p *parser) parseNaryLimits() Seq {
	if p.peek() == '_' {
		p.pos++
		return p.parseGroup()
	}
	return nil
}

func (p *parser) parseLeftRight() Node {
	p.skipSpace()
	open := "("
	if !p.eof() {
		open = delimString(p.peek())
		p.pos++
	}
	var body Seq
	for {
		p.skipSpace()
		if p.eof() {
			break
		}
		if p.peek() == '\\' {
			// Possible \right
			save := p.pos
			p.pos++
			start := p.pos
			for !p.eof() && isLetter(p.peek()) {
				p.pos++
			}
			if string(p.src[start:p.pos]) == "right" {
				p.skipSpace()
				closeDelim := ")"
				if !p.eof() {
					closeDelim = delimString(p.peek())
					p.pos++
				}
				return Delim{Open: open, Close: closeDelim, Body: body}
			}
			p.pos = save
		}
		node, ok := p.parseAtom()
		if !ok {
			break
		}
		body = append(body, node)
	}
	return Delim{Open: open, Close: ")", Body: body}
}

func delimString(r rune) string {
	switch r {
	case '(':
		return "("
	case ')':
		return ")"
	case '[':
		return "["
	case ']':
		return "]"
	case '|':
		return "|"
	case '.':
		return ""
	case '\\':
		return ""
	}
	return string(r)
}

func (p *parser) parseAtom() (Node, bool) {
	p.skipSpace()
	if p.eof() {
		return nil, false
	}
	c := p.peek()

	var base Node
	switch {
	case c == '\\':
		n, ok := p.parseCommand()
		if !ok {
			return nil, false
		}
		base = n
	case c == '{':
		p.pos++
		seq := p.parseSeq('}')
		if p.peek() == '}' {
			p.pos++
		}
		base = seq
	case c == '}':
		p.pos++
		return Text{S: "}"}, true
	case c == '^' || c == '_':
		// A script with an empty base.
		base = Seq{}
	default:
		p.pos++
		base = Text{S: string(c), Italic: isLetter(c)}
	}

	// Attach sub/superscripts.
	var sup, sub Seq
	haveScript := false
	for {
		if p.peek() == '^' {
			p.pos++
			sup = p.parseGroup()
			haveScript = true
			continue
		}
		if p.peek() == '_' {
			p.pos++
			sub = p.parseGroup()
			haveScript = true
			continue
		}
		break
	}
	if haveScript {
		return Script{Base: asSeq(base), Sup: sup, Sub: sub}, true
	}
	return base, true
}

func asSeq(n Node) Seq {
	if s, ok := n.(Seq); ok {
		return s
	}
	return Seq{n}
}

func flatten(seq Seq) string {
	var b []rune
	for _, n := range seq {
		switch v := n.(type) {
		case Text:
			b = append(b, []rune(v.S)...)
		case Seq:
			b = append(b, []rune(flatten(v))...)
		}
	}
	return string(b)
}

func isLetter(r rune) bool {
	return (r >= 'a' && r <= 'z') || (r >= 'A' && r <= 'Z')
}

func greek(name string) string {
	m := map[string]string{
		"alpha": "α", "beta": "β", "gamma": "γ", "delta": "δ", "epsilon": "ε",
		"zeta": "ζ", "eta": "η", "theta": "θ", "iota": "ι", "kappa": "κ",
		"lambda": "λ", "mu": "μ", "nu": "ν", "xi": "ξ", "pi": "π", "rho": "ρ",
		"sigma": "σ", "tau": "τ", "upsilon": "υ", "phi": "φ", "chi": "χ",
		"psi": "ψ", "omega": "ω",
		"Gamma": "Γ", "Delta": "Δ", "Theta": "Θ", "Lambda": "Λ", "Xi": "Ξ",
		"Pi": "Π", "Sigma": "Σ", "Phi": "Φ", "Psi": "Ψ", "Omega": "Ω",
	}
	return m[name]
}
