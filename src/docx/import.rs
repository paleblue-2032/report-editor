//! Reads an existing .docx into the report model. Mirrors the formatting the
//! original reports use: styles "a3" (title), "1" (heading 1), centered images
//! with a caption paragraph, "（n）" list items and "表N" captions above tables.

use std::collections::HashMap;
use std::io::{Cursor, Read};

use anyhow::{anyhow, Result};
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::model::{Block, BlockType, Doc, Meta};

pub fn import(data: &[u8]) -> Result<Doc> {
    let mut zip = zip::ZipArchive::new(Cursor::new(data))?;
    let mut document = String::new();
    let mut rels = String::new();
    let mut media: HashMap<String, Vec<u8>> = HashMap::new();

    for i in 0..zip.len() {
        let mut file = zip.by_index(i)?;
        let name = file.name().to_string();
        if name == "word/document.xml" {
            file.read_to_string(&mut document)?;
        } else if name == "word/_rels/document.xml.rels" {
            file.read_to_string(&mut rels)?;
        } else if let Some(rel_name) = name.strip_prefix("word/media/") {
            let mut buf = Vec::new();
            file.read_to_end(&mut buf)?;
            media.insert(rel_name.to_string(), buf);
        }
    }
    if document.is_empty() {
        return Err(anyhow!("word/document.xml が見つかりません"));
    }
    let rel_map = parse_rels(&rels);
    Ok(parse_document(&document, &rel_map, &media))
}

fn parse_rels(xml: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event() {
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) => {
                if e.name().as_ref() == b"Relationship" {
                    let mut id = String::new();
                    let mut target = String::new();
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"Id" => id = String::from_utf8_lossy(&attr.value).to_string(),
                            b"Target" => target = String::from_utf8_lossy(&attr.value).to_string(),
                            _ => {}
                        }
                    }
                    if !id.is_empty() {
                        map.insert(id, target);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }
    map
}

#[derive(Default, Debug)]
struct RawPara {
    style: String,
    text: String,
    image_rel: Option<String>,
    image_width_emu: i64,
    has_drawing: bool,
    math_tex: Vec<String>,
}

fn parse_document(
    xml: &str,
    rels: &HashMap<String, String>,
    media: &HashMap<String, Vec<u8>>,
) -> Doc {
    let mut doc = Doc {
        version: 1,
        ..Default::default()
    };
    // Only the body is relevant.
    let body = xml
        .find("<w:body>")
        .map(|i| &xml[i + 8..])
        .unwrap_or(xml);
    let body = body
        .rfind("</w:body>")
        .map(|i| &body[..i])
        .unwrap_or(body);

    let paragraphs = split_paragraphs(body);
    let mut title_lines: Vec<String> = Vec::new();
    let mut cover_phase = true;
    let mut meta = Meta::default();
    let mut last_figure: Option<usize> = None;
    let mut table_caption_pending = false;

    for (i, chunk) in paragraphs.iter().enumerate() {
        if chunk.starts_with("<w:tbl") {
            if let Some(block) = parse_table(chunk) {
                doc.blocks.push(block);
                table_caption_pending = true;
            }
            continue;
        }
        let para = parse_para(chunk);
        let text = para.text.trim().to_string();

        if para.has_drawing {
            let mut block = Block::new(BlockType::Figure);
            if let Some(rel) = &para.image_rel {
                if let Some(target) = rels.get(rel) {
                    let name = target.trim_start_matches('/').trim_start_matches("media/");
                    if let Some(bytes) = media.get(name) {
                        block.image = format!(
                            "data:image/png;base64,{}",
                            crate::util::base64_encode(bytes)
                        );
                    }
                }
            }
            block.width_cm = para.image_width_emu as f64 / 360000.0;
            last_figure = Some(doc.blocks.len());
            doc.blocks.push(block);
            cover_phase = false;
            continue;
        }

        // A styled paragraph means the cover section is over.
        if !para.style.is_empty() && para.style != "a3" {
            cover_phase = false;
        }

        if para.style == "a3" {
            if !text.is_empty() {
                title_lines.push(text);
            }
            continue;
        }

        if cover_phase {
            if text.starts_with("実験日") {
                meta.experiment_date = after_colon(&text);
                continue;
            }
            if text.starts_with("提出日") {
                meta.submit_date = after_colon(&text);
                continue;
            }
            if text.starts_with("氏名") {
                meta.name = after_colon(&text);
                continue;
            }
            if text.starts_with("学籍番号") {
                meta.student_id = after_colon(&text);
                continue;
            }
            if text.is_empty() {
                continue;
            }
            cover_phase = false;
        }

        if para.style == "1" {
            let mut block = Block::new(BlockType::H1);
            block.content = crate::app::runs_from_plain(&strip_heading_number(&text));
            doc.blocks.push(block);
            continue;
        }

        if text.is_empty() {
            if !para.math_tex.is_empty() {
                let mut block = Block::new(BlockType::Equation);
                block.content = vec![crate::model::Run {
                    math: para.math_tex.join(" "),
                    ..Default::default()
                }];
                doc.blocks.push(block);
            }
            let _ = i;
            continue;
        }

        if let Some(fig_index) = last_figure {
            if doc
                .blocks
                .get(fig_index)
                .map(|b| b.caption.is_empty())
                .unwrap_or(false)
                && text.starts_with('図')
            {
                let (label, caption) = split_label(&text, "図");
                if let Some(block) = doc.blocks.get_mut(fig_index) {
                    block.label = label;
                    block.caption = caption;
                }
                continue;
            }
        }

        if table_caption_pending {
            if let Some(block) = doc.blocks.last_mut() {
                if block.kind == BlockType::Table {
                    let (label, caption) = split_label(&text, "表");
                    block.label = label;
                    block.caption = caption;
                }
            }
            table_caption_pending = false;
            continue;
        }

        if is_subsection(&text) {
            let mut block = Block::new(BlockType::H2);
            block.content = crate::app::runs_from_plain(&strip_heading_number(&text));
            doc.blocks.push(block);
            continue;
        }
        if text.starts_with('・') {
            let mut block = Block::new(BlockType::Bullet);
            block.content = crate::app::runs_from_markup(text.trim_start_matches('・'));
            doc.blocks.push(block);
            continue;
        }
        if text.starts_with('（') && text.contains('）') {
            let mut block = Block::new(BlockType::List);
            block.content = crate::app::runs_from_markup(&strip_list_marker(&text));
            doc.blocks.push(block);
            continue;
        }
        let mut block = Block::new(BlockType::P);
        block.content = crate::app::runs_from_plain(&text);
        doc.blocks.push(block);
        last_figure = None;
    }

    if let Some(first) = title_lines.first() {
        doc.title = first.clone();
    }
    if title_lines.len() > 1 {
        doc.subtitle = title_lines[1..].join(" ");
    }
    doc.meta = meta;
    doc
}

/// Splits the body into top-level <w:p> and <w:tbl> chunks.
fn split_paragraphs(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = body.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let p = find_tag(body, "<w:p", i);
        let t = find_tag(body, "<w:tbl", i);
        let (start, tag) = match (p, t) {
            (None, None) => break,
            (Some(p), Some(t)) if p < t => (p, "w:p"),
            (Some(p), None) => (p, "w:p"),
            (_, Some(t)) => (t, "w:tbl"),
        };
        let Some(end) = find_close(body, start, tag) else {
            break;
        };
        out.push(body[start..end].to_string());
        i = end;
    }
    out
}

fn find_tag(s: &str, tag: &str, from: usize) -> Option<usize> {
    let mut i = from;
    while let Some(idx) = s[i..].find(tag) {
        let at = i + idx;
        let next = s.as_bytes().get(at + tag.len()).copied().unwrap_or(b'>');
        if matches!(next, b' ' | b'>' | b'\t' | b'\n' | b'\r' | b'/') {
            return Some(at);
        }
        i = at + tag.len();
    }
    None
}

fn find_close(s: &str, start: usize, tag: &str) -> Option<usize> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    // Self-closing paragraphs have no close tag.
    if let Some(gt) = s[start..].find('>') {
        if s.as_bytes().get(start + gt - 1) == Some(&b'/') {
            return Some(start + gt + 1);
        }
    }
    let mut depth = 0i32;
    let mut i = start;
    loop {
        let next_open = find_tag(s, &open, i);
        let next_close = s[i..].find(&close).map(|x| x + i);
        let Some(next_close) = next_close else {
            return None;
        };
        match next_open {
            Some(o) if o < next_close => {
                let end = s[o..].find('>')? + o + 1;
                if s.as_bytes().get(end - 2) != Some(&b'/') {
                    depth += 1;
                }
                i = end;
            }
            _ => {
                depth -= 1;
                i = next_close + close.len();
                if depth <= 0 {
                    return Some(i);
                }
            }
        }
    }
}

fn parse_para(chunk: &str) -> RawPara {
    let mut para = RawPara::default();
    let mut reader = Reader::from_str(chunk);
    reader.config_mut().trim_text(false);
    let mut in_text = false;
    let mut in_math_text = false;
    let mut math_buf = String::new();
    let mut math_depth = 0;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                // Most formatting tags in OOXML are self-closing, so attributes
                // must be read from both Start and Empty events.
                match e.name().as_ref() {
                    b"w:pStyle" => {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"w:val" {
                                para.style = String::from_utf8_lossy(&attr.value).to_string();
                            }
                        }
                    }
                    b"w:t" => in_text = true,
                    b"m:oMath" => math_depth += 1,
                    b"m:t" => in_math_text = true,
                    b"wp:extent" => {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"cx" {
                                para.image_width_emu =
                                    String::from_utf8_lossy(&attr.value).parse().unwrap_or(0);
                            }
                        }
                    }
                    b"a:blip" => {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"r:embed" {
                                para.image_rel =
                                    Some(String::from_utf8_lossy(&attr.value).to_string());
                            }
                        }
                    }
                    b"w:drawing" | b"wp:inline" => para.has_drawing = true,
                    _ => {}
                }
            }
            Ok(Event::Text(t)) => {
                let value = t.unescape().map(|c| c.to_string()).unwrap_or_default();
                if in_math_text {
                    math_buf.push_str(&value);
                } else if in_text {
                    para.text.push_str(&value);
                }
            }
            Ok(Event::End(e)) => match e.name().as_ref() {
                b"w:t" => in_text = false,
                b"m:t" => in_math_text = false,
                b"m:oMath" => {
                    math_depth -= 1;
                    if math_depth == 0 && !math_buf.trim().is_empty() {
                        para.math_tex.push(math_buf.clone());
                        math_buf.clear();
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }
    para
}

fn parse_table(chunk: &str) -> Option<Block> {
    let mut rows: Vec<Vec<Vec<crate::model::Run>>> = Vec::new();
    let trs = split_by(chunk, "<w:tr", "w:tr");
    for tr in trs {
        let mut row = Vec::new();
        for tc in split_by(&tr, "<w:tc", "w:tc") {
            let mut text = String::new();
            let mut reader = Reader::from_str(&tc);
            let mut in_text = false;
            loop {
                match reader.read_event() {
                    Ok(Event::Start(e)) => {
                        if e.name().as_ref() == b"w:t" {
                            in_text = true;
                        }
                    }
                    Ok(Event::End(e)) => {
                        if e.name().as_ref() == b"w:t" {
                            in_text = false;
                        }
                    }
                    Ok(Event::Text(t)) => {
                        if in_text {
                            if let Ok(v) = t.unescape() {
                                text.push_str(&v);
                            }
                        }
                    }
                    Ok(Event::Eof) => break,
                    Err(_) => break,
                    _ => {}
                }
            }
            row.push(crate::app::runs_from_plain(text.trim()));
        }
        rows.push(row);
    }
    if rows.is_empty() {
        return None;
    }
    let mut block = Block::new(BlockType::Table);
    block.rows = rows;
    block.has_header = true;
    Some(block)
}

fn split_by(s: &str, open: &str, tag: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(start) = find_tag(s, open, i) {
        let Some(end) = find_close(s, start, tag) else {
            break;
        };
        out.push(s[start..end].to_string());
        i = end;
    }
    out
}

fn after_colon(s: &str) -> String {
    for sep in ['：', ':'] {
        if let Some(idx) = s.find(sep) {
            return s[idx + sep.len_utf8()..].trim().to_string();
        }
    }
    s.trim().to_string()
}

fn strip_heading_number(s: &str) -> String {
    let mut chars = s.chars().peekable();
    let mut out = String::new();
    let mut consumed = false;
    while let Some(c) = chars.peek().copied() {
        if c.is_ascii_digit() || c == '.' {
            chars.next();
            consumed = true;
        } else {
            break;
        }
    }
    if consumed {
        for c in chars {
            out.push(c);
        }
        out.trim().to_string()
    } else {
        s.to_string()
    }
}

fn strip_list_marker(s: &str) -> String {
    if let Some(end) = s.find('）') {
        s[end + '）'.len_utf8()..].trim().to_string()
    } else {
        s.to_string()
    }
}

fn is_subsection(s: &str) -> bool {
    let parts: Vec<&str> = s.splitn(2, ' ').collect();
    if parts.len() < 2 {
        return false;
    }
    let head = parts[0];
    let mut dots = 0;
    for c in head.chars() {
        if c == '.' {
            dots += 1;
        } else if !c.is_ascii_digit() {
            return false;
        }
    }
    dots == 1
}

fn split_label(s: &str, kind: &str) -> (String, String) {
    let rest = s.trim_start_matches(kind);
    let mut label_tail = String::new();
    for c in rest.chars() {
        if c.is_ascii_digit() || c.is_ascii_alphabetic() {
            label_tail.push(c);
        } else if c == ' ' || c == '\u{3000}' {
            if label_tail.is_empty() {
                continue;
            }
            break;
        } else {
            break;
        }
    }
    if label_tail.is_empty() {
        return (String::new(), s.trim().to_string());
    }
    let label = format!("{kind}{label_tail}");
    let caption = s
        .trim_start_matches(kind)
        .trim_start_matches(&label_tail)
        .trim()
        .to_string();
    (label, caption)
}
