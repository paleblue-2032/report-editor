//! Builds a Typst document from the report model. The same source feeds both the
//! in-app page preview (SVG) and the PDF export, so what you see is what prints.

pub mod compile;

use crate::model::math;
use crate::model::{Block, BlockType, Doc, Labels, Run, caption_text};

pub struct Typed {
    pub source: String,
    /// Images referenced from the source, in order of discovery.
    pub images: Vec<Vec<u8>>,
}

pub fn build(doc: &Doc) -> Typed {
    let labels = Labels::compute(doc);
    let mut images = Vec::new();
    let mut src = String::new();

    src.push_str(&preamble());
    src.push_str("\n// ---- cover ----\n");
    src.push_str(&cover(doc));
    src.push_str("\n#pagebreak()\n\n");
    src.push_str("// ---- body ----\n");

    let mut eq_count = 0usize;
    for block in &doc.blocks {
        match block.kind {
            BlockType::H1 => {
                src.push_str(&format!("= {}\n", typst_escape(&block.plain())));
            }
            BlockType::H2 => {
                src.push_str(&format!("== {}\n", typst_escape(&block.plain())));
            }
            BlockType::P => {
                let text = inline(block);
                if !text.trim().is_empty() {
                    src.push_str(&format!("{text}\n\n"));
                }
            }
            BlockType::List => {
                let label = labels.get(&block.id);
                let text = inline(block);
                src.push_str(&format!(
                    "#block(inset: (left: 3.2mm))[#h(0pt){label} {text}]\n"
                ));
            }
            BlockType::Bullet => {
                let text = inline(block);
                src.push_str(&format!("#block(inset: (left: 0mm))[・{text}]\n"));
            }
            BlockType::Equation => {
                eq_count += 1;
                let tex = block.math_source();
                let node = math::parse(&tex);
                let typst = math::to_typst(&node);
                src.push_str(&format!("$ {typst} $\n\n"));
            }
            BlockType::Figure => {
                let label = labels.get(&block.id);
                let caption = caption_text(&label, &block.caption);
                let width = if block.width_cm > 0.0 {
                    block.width_cm
                } else {
                    15.0
                };
                if let Some(data) = decode_data_url(&block.image) {
                    images.push(data);
                    let idx = images.len() - 1;
                    src.push_str(&format!(
                        "#figure(image(\"img{idx}.png\", width: {width:.2}cm), caption: [{}], kind: image, supplement: none)\n",
                        typst_escape(&caption)
                    ));
                } else if !caption.is_empty() {
                    src.push_str(&format!("#block()[{}]\n", typst_escape(&caption)));
                }
            }
            BlockType::Table => {
                let label = labels.get(&block.id);
                let caption = caption_text(&label, &block.caption);
                let cols = block.rows.iter().map(|r| r.len()).max().unwrap_or(0);
                if cols == 0 {
                    continue;
                }
                src.push_str(&format!(
                    "#figure(table(columns: {cols}, stroke: 0.5pt, align: center + horizon, inset: 4pt,\n"
                ));
                for (ri, row) in block.rows.iter().enumerate() {
                    let header = block.has_header && ri == 0;
                    for ci in 0..cols {
                        let cell = row.get(ci);
                        let text = match cell {
                            Some(runs) => inline_runs(runs),
                            None => String::new(),
                        };
                        if header {
                            src.push_str(&format!("  table.header([{text}]),\n"));
                        } else {
                            src.push_str(&format!("  [{text}],\n"));
                        }
                        let _ = ci;
                    }
                }
                src.push_str(&format!(
                    "), caption: [{}], kind: table, supplement: none)\n",
                    typst_escape(&caption)
                ));
            }
            BlockType::Pagebreak => src.push_str("#pagebreak()\n"),
            BlockType::Blank => src.push_str("#v(18pt)\n"),
        }
    }
    let _ = eq_count;
    Typed {
        source: src,
        images,
    }
}

fn preamble() -> String {
    r#"#set document(title: "report")
#set page(
  paper: "a4",
  margin: (top: 35mm, bottom: 30mm, x: 30mm),
)
#set text(
  font: ("Times New Roman", "Libertinus Serif", "MS Mincho", "ＭＳ 明朝", "BIZ UDMincho", "Noto Serif CJK JP"),
  size: 12pt,
  lang: "ja",
  fallback: true,
)
#set par(justify: true, leading: 9.84pt, spacing: 12pt, first-line-indent: (amount: 1em, all: true))
#set heading(numbering: "1.1")
#show heading.where(level: 1): set heading(numbering: "1.")
#show heading.where(level: 2): set heading(numbering: none)
#show heading.where(level: 1): it => block(above: 16pt, below: 6pt)[
  #set text(font: ("Times New Roman", "Libertinus Serif", "MS Mincho", "ＭＳ 明朝", "BIZ UDMincho", "Noto Serif CJK JP"), weight: "bold", size: 14pt)
  #set par(first-line-indent: 0pt)
  #it
]
#show heading.where(level: 2): it => block(above: 10pt, below: 3pt)[
  #set text(font: ("Times New Roman", "Libertinus Serif", "MS Mincho", "ＭＳ 明朝", "BIZ UDMincho", "Noto Serif CJK JP"), weight: "regular", size: 14pt)
  #set par(first-line-indent: 0pt)
  #it
]
#set math.equation(numbering: none, supplement: none)
#show math.equation: set text(
  font: ("New Computer Modern Math", "Noto Sans Math", "DejaVu Math TeX Gyre"),
)
#show math.equation.where(block: true): set block(above: 18pt, below: 15pt)
#show figure.caption: it => block(above: 2pt)[
  #set text(size: 12pt)
  #it
]
#show table.cell.where(y: 0): set text(weight: "regular")
#show figure: set block(breakable: false)
"#
    .to_string()
}

fn cover(doc: &Doc) -> String {
    let mut s = String::new();
    s.push_str("#block(height: 39mm)\n");
    s.push_str("#align(center)[\n");
    s.push_str(&format!(
        "  #set text(font: (\"Times New Roman\", \"Libertinus Serif\", \"MS Mincho\", \"ＭＳ 明朝\", \"BIZ UDMincho\", \"Noto Serif CJK JP\"), size: 28pt, tracking: -0.5pt)\n  #set par(leading: 12.1mm, justify: false, first-line-indent: 0pt)\n  {}\n",
        typst_escape(&doc.title)
    ));
    if !doc.subtitle.is_empty() {
        s.push_str(&format!(
            "  #linebreak()\n  {}\n",
            typst_escape(&doc.subtitle)
        ));
    }
    s.push_str("]\n");
    s.push_str("#block(height: 90mm)\n");
    s.push_str("#align(right + top)[\n");
    s.push_str("  #set text(size: 12pt)\n");
    s.push_str(
        "  #set par(justify: false, leading: 10pt, spacing: 12pt, first-line-indent: 0pt)\n",
    );
    let rows = [
        ("実験日", &doc.meta.experiment_date),
        ("提出日", &doc.meta.submit_date),
        ("氏名", &doc.meta.name),
        ("学籍番号", &doc.meta.student_id),
    ];
    let mut first_row = true;
    for (label, value) in rows {
        if value.is_empty() {
            continue;
        }
        let above = if first_row { 6 } else { 11 };
        first_row = false;
        s.push_str(&format!(
            "  #block(above: {above}pt, below: 0pt)[#box(width: 24mm, align(right)[{}])：{}]\n",
            spaced(label),
            typst_escape(value)
        ));
    }
    s.push_str("]\n");
    s
}

/// Justify a short Japanese label to four character cells, like the original cover.
fn spaced(label: &str) -> String {
    let chars: Vec<char> = label.chars().collect();
    if chars.len() <= 1 {
        return typst_escape(label);
    }
    let mut parts = Vec::new();
    for c in chars {
        parts.push(c.to_string());
    }
    typst_escape(&parts.join(" "))
}

fn inline(block: &Block) -> String {
    inline_runs(&block.content)
}

fn inline_runs(runs: &[Run]) -> String {
    let mut out = String::new();
    for run in runs {
        if !run.math.is_empty() {
            let node = math::parse(&run.math);
            let typst = math::to_typst(&node);
            out.push_str(&format!("${typst}$"));
            continue;
        }
        let mut text = typst_escape(&run.text);
        if run.bold {
            text = format!("#strong[{}]", text);
        }
        if run.italic {
            text = format!("#emph[{}]", text);
        }
        if run.sub {
            text = format!("#sub[{}]", text);
        }
        if run.sup {
            text = format!("#super[{}]", text);
        }
        out.push_str(&text);
    }
    out
}

/// Escape text for Typst markup while keeping Japanese readable.
pub fn typst_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' | '#' | '*' | '_' | '`' | '$' | '<' | '>' | '@' | '~' | '[' | ']' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

fn decode_data_url(url: &str) -> Option<Vec<u8>> {
    let comma = url.find(',')?;
    let head = &url[..comma];
    let body = &url[comma + 1..];
    if !head.contains("base64") {
        return None;
    }
    base64_decode(body)
}

fn base64_decode(s: &str) -> Option<Vec<u8>> {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut lookup = [255u8; 256];
    for (i, &b) in TABLE.iter().enumerate() {
        lookup[b as usize] = i as u8;
    }
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u32;
    for b in s.bytes() {
        if b == b'=' || b == b'\n' || b == b'\r' {
            continue;
        }
        let v = lookup[b as usize];
        if v == 255 {
            return None;
        }
        buf = (buf << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Some(out)
}
