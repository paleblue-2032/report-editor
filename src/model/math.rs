//! Small TeX-like math parser. The AST renders to Typst math syntax (used by
//! the in-app preview and PDF export) and to OMML (used by the docx writer).

#[derive(Debug, Clone)]
pub enum Node {
    Text {
        s: String,
        italic: bool,
        upright: bool,
        bold: bool,
    },
    Seq(Vec<Node>),
    Frac(Box<Node>, Box<Node>),
    Sqrt {
        index: Option<Box<Node>>,
        body: Box<Node>,
    },
    Script {
        base: Box<Node>,
        sup: Option<Box<Node>>,
        sub: Option<Box<Node>>,
    },
    Nary {
        op: String,
        under: Option<Box<Node>>,
        over: Option<Box<Node>>,
        limits_below: bool,
    },
    Delim {
        open: String,
        close: String,
        body: Box<Node>,
    },
    Accent {
        kind: String,
        body: Box<Node>,
    },
}

pub fn parse(src: &str) -> Node {
    let mut p = Parser {
        chars: src.chars().collect(),
        pos: 0,
    };
    let seq = p.parse_seq(None);
    Node::Seq(seq)
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    fn skip_space(&mut self) {
        while matches!(self.peek(), Some(' ') | Some('\t') | Some('\n')) {
            self.pos += 1;
        }
    }

    fn parse_seq(&mut self, stop: Option<char>) -> Vec<Node> {
        let mut out = Vec::new();
        loop {
            self.skip_space();
            match self.peek() {
                None => break,
                Some(c) if Some(c) == stop => break,
                _ => {}
            }
            match self.parse_atom() {
                Some(n) => out.push(n),
                None => break,
            }
        }
        out
    }

    fn parse_group(&mut self) -> Node {
        self.skip_space();
        if self.peek() == Some('{') {
            self.pos += 1;
            let seq = self.parse_seq(Some('}'));
            if self.peek() == Some('}') {
                self.pos += 1;
            }
            return Node::Seq(seq);
        }
        match self.parse_atom() {
            Some(n) => n,
            None => Node::Seq(Vec::new()),
        }
    }

    fn parse_command(&mut self) -> Option<Node> {
        self.pos += 1; // backslash
        let start = self.pos;
        while matches!(self.peek(), Some(c) if c.is_ascii_alphabetic()) {
            self.pos += 1;
        }
        let name: String = self.chars[start..self.pos].iter().collect();
        if name.is_empty() {
            return self.next().map(|c| Node::Text {
                s: c.to_string(),
                italic: false,
                upright: false,
                bold: false,
            });
        }
        let node = match name.as_str() {
            "frac" => {
                let num = self.parse_group();
                let den = self.parse_group();
                Node::Frac(Box::new(num), Box::new(den))
            }
            "sqrt" => {
                let mut index = None;
                self.skip_space();
                if self.peek() == Some('[') {
                    self.pos += 1;
                    let seq = self.parse_seq(Some(']'));
                    if self.peek() == Some(']') {
                        self.pos += 1;
                    }
                    index = Some(Box::new(Node::Seq(seq)));
                }
                let body = self.parse_group();
                Node::Sqrt {
                    index,
                    body: Box::new(body),
                }
            }
            "sum" | "prod" => {
                let op = if name == "prod" { "∏" } else { "∑" };
                self.parse_nary(op, false)
            }
            "int" | "oint" => {
                let op = if name == "oint" { "∮" } else { "∫" };
                self.parse_nary(op, true)
            }
            "lim" => {
                let mut under = None;
                self.skip_space();
                if self.peek() == Some('_') {
                    self.pos += 1;
                    under = Some(Box::new(self.parse_group()));
                }
                Node::Nary {
                    op: "lim".into(),
                    under,
                    over: None,
                    limits_below: true,
                }
            }
            "left" => self.parse_left_right(),
            "vec" | "bar" | "hat" | "dot" | "ddot" | "tilde" => {
                let body = self.parse_group();
                Node::Accent {
                    kind: name,
                    body: Box::new(body),
                }
            }
            "mathrm" | "operatorname" => {
                let body = self.parse_group();
                Node::Text {
                    s: flatten(&body),
                    italic: false,
                    upright: true,
                    bold: false,
                }
            }
            "text" => {
                let body = self.parse_group();
                Node::Text {
                    s: flatten(&body),
                    italic: false,
                    upright: true,
                    bold: false,
                }
            }
            "mathbf" => {
                let body = self.parse_group();
                Node::Text {
                    s: flatten(&body),
                    italic: false,
                    upright: false,
                    bold: true,
                }
            }
            "alpha" | "beta" | "gamma" | "delta" | "epsilon" | "zeta" | "eta" | "theta"
            | "iota" | "kappa" | "lambda" | "mu" | "nu" | "xi" | "pi" | "rho" | "sigma" | "tau"
            | "upsilon" | "phi" | "chi" | "psi" | "omega" | "Gamma" | "Delta" | "Theta"
            | "Lambda" | "Xi" | "Pi" | "Sigma" | "Phi" | "Psi" | "Omega" => Node::Text {
                s: greek(&name).into(),
                italic: true,
                upright: false,
                bold: false,
            },
            "sin" | "cos" | "tan" | "cot" | "sec" | "csc" | "log" | "ln" | "exp" | "max"
            | "min" | "arg" | "deg" | "det" | "dim" | "gcd" | "ker" | "sinh" | "cosh" | "tanh" => {
                Node::Text {
                    s: name.clone(),
                    italic: false,
                    upright: true,
                    bold: false,
                }
            }
            "cdot" => sym("⋅"),
            "times" => sym("×"),
            "div" => sym("÷"),
            "pm" => sym("±"),
            "mp" => sym("∓"),
            "le" | "leq" => sym("≤"),
            "ge" | "geq" => sym("≥"),
            "ne" | "neq" => sym("≠"),
            "approx" => sym("≈"),
            "equiv" => sym("≡"),
            "infty" => sym("∞"),
            "to" | "rightarrow" => sym("→"),
            "leftarrow" => sym("←"),
            "Rightarrow" => sym("⇒"),
            "partial" => sym("∂"),
            "nabla" => sym("∇"),
            "circ" => sym("∘"),
            "prime" => sym("′"),
            "dots" | "ldots" | "cdots" => sym("…"),
            "quad" => sym("\u{2003}"),
            "qquad" => sym("\u{2003}\u{2003}"),
            "," => sym("\u{2009}"),
            ";" => sym("\u{2005}"),
            "!" => Node::Seq(Vec::new()),
            " " => sym(" "),
            "{" => sym("{"),
            "}" => sym("}"),
            "|" => sym("‖"),
            _ => Node::Text {
                s: name.clone(),
                italic: false,
                upright: true,
                bold: false,
            },
        };
        Some(node)
    }

    fn parse_nary(&mut self, op: &str, side_limits: bool) -> Node {
        let mut under = None;
        let mut over = None;
        if self.peek() == Some('_') {
            self.pos += 1;
            under = Some(Box::new(self.parse_group()));
        }
        if self.peek() == Some('^') {
            self.pos += 1;
            over = Some(Box::new(self.parse_group()));
        }
        Node::Nary {
            op: op.into(),
            under,
            over,
            limits_below: !side_limits,
        }
    }

    fn parse_left_right(&mut self) -> Node {
        self.skip_space();
        let open = match self.next() {
            Some(c) => delim_char(c),
            None => "(".to_string(),
        };
        let mut body = Vec::new();
        loop {
            self.skip_space();
            match self.peek() {
                None => break,
                Some('\\') => {
                    let save = self.pos;
                    self.pos += 1;
                    let start = self.pos;
                    while matches!(self.peek(), Some(c) if c.is_ascii_alphabetic()) {
                        self.pos += 1;
                    }
                    let word: String = self.chars[start..self.pos].iter().collect();
                    if word == "right" {
                        self.skip_space();
                        let close = match self.next() {
                            Some(c) => delim_char(c),
                            None => ")".to_string(),
                        };
                        return Node::Delim {
                            open,
                            close,
                            body: Box::new(Node::Seq(body)),
                        };
                    }
                    self.pos = save;
                }
                _ => {}
            }
            match self.parse_atom() {
                Some(n) => body.push(n),
                None => break,
            }
        }
        Node::Delim {
            open,
            close: ")".into(),
            body: Box::new(Node::Seq(body)),
        }
    }

    fn parse_atom(&mut self) -> Option<Node> {
        self.skip_space();
        let c = self.peek()?;
        let base = match c {
            '\\' => self.parse_command()?,
            '{' => {
                self.pos += 1;
                let seq = self.parse_seq(Some('}'));
                if self.peek() == Some('}') {
                    self.pos += 1;
                }
                Node::Seq(seq)
            }
            '}' => {
                self.pos += 1;
                sym("}")
            }
            '^' | '_' => Node::Seq(Vec::new()),
            _ => {
                self.pos += 1;
                Node::Text {
                    s: c.to_string(),
                    italic: c.is_ascii_alphabetic(),
                    upright: false,
                    bold: false,
                }
            }
        };

        let mut sup = None;
        let mut sub = None;
        loop {
            if self.peek() == Some('^') {
                self.pos += 1;
                sup = Some(Box::new(self.parse_group()));
                continue;
            }
            if self.peek() == Some('_') {
                self.pos += 1;
                sub = Some(Box::new(self.parse_group()));
                continue;
            }
            break;
        }
        if sup.is_some() || sub.is_some() {
            return Some(Node::Script {
                base: Box::new(base),
                sup,
                sub,
            });
        }
        Some(base)
    }
}

fn sym(s: &str) -> Node {
    Node::Text {
        s: s.into(),
        italic: false,
        upright: false,
        bold: false,
    }
}

fn delim_char(c: char) -> String {
    match c {
        '.' => String::new(),
        '\\' => String::new(),
        other => other.to_string(),
    }
}

fn flatten(node: &Node) -> String {
    let mut out = String::new();
    match node {
        Node::Text { s, .. } => out.push_str(s),
        Node::Seq(list) => {
            for n in list {
                out.push_str(&flatten(n));
            }
        }
        _ => {}
    }
    out
}

fn greek(name: &str) -> &'static str {
    match name {
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "delta" => "δ",
        "epsilon" => "ε",
        "zeta" => "ζ",
        "eta" => "η",
        "theta" => "θ",
        "iota" => "ι",
        "kappa" => "κ",
        "lambda" => "λ",
        "mu" => "μ",
        "nu" => "ν",
        "xi" => "ξ",
        "pi" => "π",
        "rho" => "ρ",
        "sigma" => "σ",
        "tau" => "τ",
        "upsilon" => "υ",
        "phi" => "φ",
        "chi" => "χ",
        "psi" => "ψ",
        "omega" => "ω",
        "Gamma" => "Γ",
        "Delta" => "Δ",
        "Theta" => "Θ",
        "Lambda" => "Λ",
        "Xi" => "Ξ",
        "Pi" => "Π",
        "Sigma" => "Σ",
        "Phi" => "Φ",
        "Psi" => "Ψ",
        "Omega" => "Ω",
        _ => "",
    }
}

// ---------------------------------------------------------------------------
// Typst math output
// ---------------------------------------------------------------------------

pub fn to_typst(node: &Node) -> String {
    let mut out = String::new();
    write_typst(&mut out, node);
    out.trim().to_string()
}

fn is_simple_base(node: &Node) -> bool {
    match node {
        Node::Text { s, .. } => s.chars().count() == 1,
        Node::Delim { .. } => true,
        Node::Seq(list) if list.len() == 1 => is_simple_base(&list[0]),
        _ => false,
    }
}

fn write_typst(out: &mut String, node: &Node) {
    match node {
        Node::Text { s, .. } => {
            let escaped = s.replace('\\', "\\\\").replace('"', "\\\"");
            if s.chars().all(|c| c.is_ascii_alphabetic()) && s.len() > 1 {
                out.push_str(&format!("\"{escaped}\""));
            } else {
                for (i, part) in escaped.split(' ').enumerate() {
                    if i > 0 {
                        out.push_str(" thin ");
                    }
                    out.push_str(part);
                }
            }
        }
        Node::Seq(list) => {
            for (i, n) in list.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                write_typst(out, n);
            }
        }
        Node::Frac(num, den) => {
            out.push_str("frac(");
            write_typst(out, num);
            out.push_str(", ");
            write_typst(out, den);
            out.push(')');
        }
        Node::Sqrt { index, body } => {
            if let Some(index) = index {
                out.push_str("root(");
                write_typst(out, index);
                out.push_str(", ");
                write_typst(out, body);
                out.push(')');
            } else {
                out.push_str("sqrt(");
                write_typst(out, body);
                out.push(')');
            }
        }
        Node::Script { base, sup, sub } => {
            if is_simple_base(base) {
                write_typst(out, base);
            } else {
                out.push('(');
                write_typst(out, base);
                out.push(')');
            }
            if let Some(sub) = sub {
                out.push('_');
                out.push('(');
                write_typst(out, sub);
                out.push(')');
            }
            if let Some(sup) = sup {
                out.push('^');
                out.push('(');
                write_typst(out, sup);
                out.push(')');
            }
        }
        Node::Nary {
            op,
            under,
            over,
            limits_below,
        } => {
            let typst_op = match op.as_str() {
                "∑" => "sum",
                "∏" => "product",
                "∫" => "integral",
                "∮" => "integral.cont",
                "lim" => "lim",
                other => other,
            };
            out.push_str(typst_op);
            if let Some(under) = under {
                out.push('_');
                out.push('(');
                write_typst(out, under);
                out.push(')');
            }
            if let Some(over) = over {
                out.push('^');
                out.push('(');
                write_typst(out, over);
                out.push(')');
            }
            let _ = limits_below;
        }
        Node::Delim { open, close, body } => {
            if open.is_empty() || close.is_empty() {
                out.push_str("lr(");
            } else {
                out.push_str(&format!("lr({} ", typst_quote(open)));
            }
            write_typst(out, body);
            if open.is_empty() || close.is_empty() {
                out.push(')');
            } else {
                out.push_str(&format!(" {})", typst_quote(close)));
            }
        }
        Node::Accent { kind, body } => {
            let name = match kind.as_str() {
                "vec" => "arrow",
                "bar" => "macron",
                "hat" => "hat",
                "dot" => "dot",
                "ddot" => "dot.double",
                "tilde" => "tilde",
                _ => "arrow",
            };
            out.push_str(name);
            out.push('(');
            write_typst(out, body);
            out.push(')');
        }
    }
}

fn typst_quote(s: &str) -> String {
    match s {
        "(" | ")" | "[" | "]" | "|" | "{" | "}" => format!("\"{s}\""),
        _ => format!("\"{s}\""),
    }
}

// ---------------------------------------------------------------------------
// OMML output (docx)
// ---------------------------------------------------------------------------

pub fn to_omml(node: &Node) -> String {
    format!("<m:oMath>{}</m:oMath>", omml_node(node))
}

pub fn to_omml_para(node: &Node) -> String {
    format!(
        "<m:oMathPara><m:oMath>{}</m:oMath></m:oMathPara>",
        omml_node(node)
    )
}

const OMML_RPR: &str =
    r#"<w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr>"#;

fn omml_run(text: &str, props: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    format!(
        r#"<m:r>{OMML_RPR}{props}<m:t xml:space="preserve">{}</m:t></m:r>"#,
        xml_escape(text)
    )
}

fn ctrl() -> String {
    format!("<m:ctrlPr>{OMML_RPR}</m:ctrlPr>")
}

fn omml_node(node: &Node) -> String {
    match node {
        Node::Text {
            s, upright, bold, ..
        } => {
            let mut props = String::new();
            if *upright {
                props.push_str(r#"<m:rPr><m:sty m:val="p"/></m:rPr>"#);
            }
            if *bold {
                props.push_str(r#"<m:rPr><m:sty m:val="b"/></m:rPr>"#);
            }
            omml_run(s, &props)
        }
        Node::Seq(list) => list.iter().map(omml_node).collect(),
        Node::Frac(num, den) => format!(
            "<m:f><m:fPr>{}</m:fPr><m:num>{}</m:num><m:den>{}</m:den></m:f>",
            ctrl(),
            omml_node(num),
            omml_node(den)
        ),
        Node::Sqrt { index, body } => match index {
            Some(index) => format!(
                r#"<m:rad><m:radPr><m:degHide m:val="0"/>{}</m:radPr><m:deg>{}</m:deg><m:e>{}</m:e></m:rad>"#,
                ctrl(),
                omml_node(index),
                omml_node(body)
            ),
            None => format!(
                r#"<m:rad><m:radPr><m:degHide m:val="1"/>{}</m:radPr><m:deg/><m:e>{}</m:e></m:rad>"#,
                ctrl(),
                omml_node(body)
            ),
        },
        Node::Script { base, sup, sub } => {
            let base_xml = format!("<m:e>{}</m:e>", omml_node(base));
            match (sup, sub) {
                (Some(sup), Some(sub)) => format!(
                    "<m:sSubSup><m:sSubSupPr>{}</m:sSubSupPr>{}<m:sub>{}</m:sub><m:sup>{}</m:sup></m:sSubSup>",
                    ctrl(),
                    base_xml,
                    omml_node(sub),
                    omml_node(sup)
                ),
                (Some(sup), None) => format!(
                    "<m:sSup><m:sSupPr>{}</m:sSupPr>{}<m:sup>{}</m:sup></m:sSup>",
                    ctrl(),
                    base_xml,
                    omml_node(sup)
                ),
                (None, Some(sub)) => format!(
                    "<m:sSub><m:sSubPr>{}</m:sSubPr>{}<m:sub>{}</m:sub></m:sSub>",
                    ctrl(),
                    base_xml,
                    omml_node(sub)
                ),
                (None, None) => omml_node(base),
            }
        }
        Node::Nary {
            op, under, over, ..
        } => {
            let chr = match op.as_str() {
                "∑" | "∏" | "∫" | "∮" => op.as_str(),
                _ => {
                    if let Some(over) = over {
                        return format!(
                            r#"<m:limUpp><m:e>{}</m:e><m:lim>{}</m:lim></m:limUpp>"#,
                            omml_run(op, r#"<m:rPr><m:sty m:val="p"/></m:rPr>"#),
                            omml_node(over)
                        );
                    }
                    return omml_run(op, r#"<m:rPr><m:sty m:val="p"/></m:rPr>"#);
                }
            };
            let mut pr = String::from("<m:naryPr>");
            pr.push_str(&format!(r#"<m:chr m:val="{chr}"/>"#));
            if under.is_none() {
                pr.push_str(r#"<m:subHide m:val="1"/>"#);
            }
            if over.is_none() {
                pr.push_str(r#"<m:supHide m:val="1"/>"#);
            }
            pr.push_str(&ctrl());
            pr.push_str("</m:naryPr>");
            format!(
                "<m:nary>{}<m:sub>{}</m:sub><m:sup>{}</m:sup><m:e/></m:nary>",
                pr,
                under.as_ref().map(|n| omml_node(n)).unwrap_or_default(),
                over.as_ref().map(|n| omml_node(n)).unwrap_or_default()
            )
        }
        Node::Delim { open, close, body } => {
            let mut pr = String::from("<m:dPr>");
            if open != "(" {
                pr.push_str(&format!(r#"<m:begChr m:val="{}"/>"#, xml_escape(open)));
            }
            if close != ")" {
                pr.push_str(&format!(r#"<m:endChr m:val="{}"/>"#, xml_escape(close)));
            }
            pr.push_str(&ctrl());
            pr.push_str("</m:dPr>");
            format!("<m:d>{pr}<m:e>{}</m:e></m:d>", omml_node(body))
        }
        Node::Accent { kind, body } => {
            let chr = match kind.as_str() {
                "vec" => "\u{20d7}",
                "bar" => "¯",
                "hat" => "ˆ",
                "dot" => "˙",
                "ddot" => "¨",
                "tilde" => "~",
                _ => "\u{20d7}",
            };
            format!(
                r#"<m:acc><m:accPr><m:chr m:val="{chr}"/>{}</m:accPr><m:e>{}</m:e></m:acc>"#,
                ctrl(),
                omml_node(body)
            )
        }
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
