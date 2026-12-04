//! Minimal OMML to TeX-like conversion used when importing docx equations.
//! The raw OMML is kept on the model for lossless docx export; this conversion
//! feeds the TeX based preview and PDF pipeline.

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

struct El {
    name: String,
    attrs: Vec<(String, String)>,
    text: String,
    children: Vec<El>,
}

pub fn to_tex(xml: &str) -> String {
    let Some(root) = parse(xml) else {
        return String::new();
    };
    let mut out = String::new();
    render(&root, &mut out);
    out.trim().to_string()
}

fn parse(xml: &str) -> Option<El> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut stack: Vec<El> = Vec::new();
    let mut root = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => stack.push(element(&e)),
            Ok(Event::Empty(e)) => {
                let el = element(&e);
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(el);
                } else {
                    root = Some(el);
                }
            }
            Ok(Event::Text(t)) => {
                if let (Some(current), Ok(text)) = (stack.last_mut(), t.unescape()) {
                    current.text.push_str(&text);
                }
            }
            Ok(Event::End(_)) => {
                if let Some(el) = stack.pop() {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(el);
                    } else {
                        root = Some(el);
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    root
}

fn element(e: &BytesStart<'_>) -> El {
    El {
        name: String::from_utf8_lossy(e.name().as_ref()).to_string(),
        attrs: e
            .attributes()
            .flatten()
            .map(|attr| {
                (
                    String::from_utf8_lossy(attr.key.as_ref()).to_string(),
                    String::from_utf8_lossy(&attr.value).to_string(),
                )
            })
            .collect(),
        text: String::new(),
        children: Vec::new(),
    }
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn child<'a>(el: &'a El, name: &str) -> Option<&'a El> {
    el.children.iter().find(|c| local(&c.name) == name)
}

fn attr<'a>(el: &'a El, name: &str) -> Option<&'a str> {
    el.attrs
        .iter()
        .find(|(key, _)| local(key) == name)
        .map(|(_, value)| value.as_str())
}

fn render(el: &El, out: &mut String) {
    match local(&el.name) {
        "t" => escape_text(&el.text, out),
        "r" => render_children(el, out),
        "f" => {
            out.push_str("\\frac{");
            render_opt(child(el, "num"), out);
            out.push_str("}{");
            render_opt(child(el, "den"), out);
            out.push('}');
        }
        "sSub" => {
            render_base(el, out);
            render_script(el, '_', "sub", out);
        }
        "sSup" => {
            render_base(el, out);
            render_script(el, '^', "sup", out);
        }
        "sSubSup" => {
            render_base(el, out);
            render_script(el, '_', "sub", out);
            render_script(el, '^', "sup", out);
        }
        "d" => {
            let open = child(el, "dPr")
                .and_then(|pr| child(pr, "begChr"))
                .and_then(|e| attr(e, "val"))
                .unwrap_or("(");
            let close = child(el, "dPr")
                .and_then(|pr| child(pr, "endChr"))
                .and_then(|e| attr(e, "val"))
                .unwrap_or(")");
            out.push_str("\\left");
            out.push_str(delim_tex(open));
            render_opt(child(el, "e"), out);
            out.push_str("\\right");
            out.push_str(delim_tex(close));
        }
        "rad" => {
            let degree_hidden = child(el, "radPr")
                .and_then(|pr| child(pr, "degHide"))
                .and_then(|e| attr(e, "val"))
                .map(|value| value == "1" || value == "true")
                .unwrap_or(true);
            if degree_hidden {
                out.push_str("\\sqrt{");
                render_opt(child(el, "e"), out);
                out.push('}');
            } else {
                out.push_str("\\sqrt[");
                render_opt(child(el, "deg"), out);
                out.push_str("]{");
                render_opt(child(el, "e"), out);
                out.push('}');
            }
        }
        "nary" => {
            let chr = child(el, "naryPr")
                .and_then(|pr| child(pr, "chr"))
                .and_then(|e| attr(e, "val"))
                .unwrap_or("∫");
            out.push_str(match chr {
                "∑" => "\\sum",
                "∏" => "\\prod",
                "∫" => "\\int",
                "∮" => "\\oint",
                other => other,
            });
            if let Some(sub) = child(el, "sub") {
                out.push_str("_{");
                render(sub, out);
                out.push('}');
            }
            if let Some(sup) = child(el, "sup") {
                out.push_str("^{");
                render(sup, out);
                out.push('}');
            }
            render_opt(child(el, "e"), out);
        }
        "acc" => {
            let chr = child(el, "accPr")
                .and_then(|pr| child(pr, "chr"))
                .and_then(|e| attr(e, "val"))
                .unwrap_or("\u{20d7}");
            let command = match chr {
                "¯" | "\u{0304}" => "\\bar",
                "ˆ" | "\u{0302}" => "\\hat",
                "˙" | "\u{0307}" => "\\dot",
                "¨" | "\u{0308}" => "\\ddot",
                "~" | "\u{0303}" => "\\tilde",
                _ => "\\vec",
            };
            out.push_str(command);
            out.push('{');
            render_opt(child(el, "e"), out);
            out.push('}');
        }
        "oMath" | "oMathPara" | "e" | "num" | "den" | "sub" | "sup" | "deg" | "lim" | "limLow"
        | "limUpp" | "func" | "fName" | "eqArr" | "m" | "mr" => render_children(el, out),
        // Property containers never contribute math content of their own.
        "rPr" | "ctrlPr" | "dPr" | "fPr" | "sSubPr" | "sSupPr" | "sSubSupPr" | "radPr"
        | "naryPr" | "accPr" | "funcPr" | "limLowPr" | "limUppPr" | "mPr" | "eqArrPr" | "boxPr"
        | "borderBoxPr" | "groupChrPr" | "barPr" => {}
        _ => render_children(el, out),
    }
}

fn render_children(el: &El, out: &mut String) {
    for child in &el.children {
        render(child, out);
    }
}

fn render_opt(el: Option<&El>, out: &mut String) {
    if let Some(el) = el {
        render(el, out);
    }
}

fn render_base(el: &El, out: &mut String) {
    out.push('{');
    render_opt(child(el, "e"), out);
    out.push('}');
}

fn render_script(el: &El, mark: char, name: &str, out: &mut String) {
    out.push(mark);
    out.push('{');
    render_opt(child(el, name), out);
    out.push('}');
}

fn delim_tex(delimiter: &str) -> &'static str {
    match delimiter {
        "" => ".",
        "{" => "\\{",
        "}" => "\\}",
        "(" => "(",
        ")" => ")",
        "[" => "[",
        "]" => "]",
        "|" => "|",
        _ => ".",
    }
}

fn escape_text(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            ' ' | '\t' | '\n' | '\r' => out.push_str("\\ "),
            '\\' | '{' | '}' | '_' | '^' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
}
