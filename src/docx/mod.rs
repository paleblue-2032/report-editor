//! Writes the report as a .docx using the analysed template's styles.xml, so
//! Word output keeps the exact same formatting as the original reports.

pub mod import;
pub mod omml;

use std::io::Write;

use anyhow::{Result, anyhow};
use zip::write::SimpleFileOptions;

use crate::model::{Block, BlockType, Doc, Labels, Run, math};

const STYLES: &str = include_str!("../../assets/styles.xml");
const HEADER: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:wpc="http://schemas.microsoft.com/office/word/2010/wordprocessingCanvas" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math" xmlns:v="urn:schemas-microsoft-com:vml" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:w10="urn:schemas-microsoft-com:office:word" xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml" xmlns:w15="http://schemas.microsoft.com/office/word/2012/wordml" xmlns:wpg="http://schemas.microsoft.com/office/word/2010/wordprocessingGroup" xmlns:wpi="http://schemas.microsoft.com/office/word/2010/wordprocessingInk" xmlns:wne="http://schemas.microsoft.com/office/word/2006/wordml" xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:wp14="http://schemas.microsoft.com/office/word/2010/wordprocessingDrawing" mc:Ignorable="w14 w15 wp14"><w:body>"#;

pub fn export(doc: &Doc) -> Result<Vec<u8>> {
    let labels = Labels::compute(doc);
    let mut body = String::new();
    let mut media: Vec<(String, Vec<u8>)> = Vec::new();
    let mut rels = String::new();
    let mut next_rel = 20usize;
    let mut next_docpr = 1000usize;

    body.push_str(&cover(doc));

    for block in &doc.blocks {
        match block.kind {
            BlockType::H1 => body.push_str(&heading(1, &labels.get(&block.id), &block.content)),
            BlockType::H2 => body.push_str(&heading(2, &labels.get(&block.id), &block.content)),
            BlockType::P => body.push_str(&paragraph(&block.content)),
            BlockType::List => body.push_str(&list_item(&labels.get(&block.id), &block.content)),
            BlockType::Bullet => body.push_str(&bullet(&block.content)),
            BlockType::Equation => {
                let mut math_runs = block.content.iter().filter(|run| !run.math.is_empty());
                let raw = match (math_runs.next(), math_runs.next()) {
                    (Some(run), None) if !run.omml.is_empty() && run.math == run.omml_tex => {
                        Some(run.omml.as_str())
                    }
                    _ => None,
                };
                let inner = match raw {
                    Some(raw) => raw.to_string(),
                    None => math::to_omml_para(&math::parse(&block.math_source())),
                };
                body.push_str(&format!(
                    "<w:p><w:pPr><w:spacing w:beforeLines=\"50\" w:before=\"180\"/><w:ind w:leftChars=\"250\" w:left=\"600\"/></w:pPr>{inner}</w:p>"
                ));
            }
            BlockType::Figure => {
                let caption = crate::model::caption_text(
                    &pick(&block.label, &labels.get(&block.id)),
                    &block.caption,
                );
                next_docpr += 1;
                body.push_str(&figure(
                    block,
                    &caption,
                    &mut media,
                    &mut rels,
                    &mut next_rel,
                    next_docpr,
                )?);
            }
            BlockType::Table => {
                let caption = crate::model::caption_text(
                    &pick(&block.label, &labels.get(&block.id)),
                    &block.caption,
                );
                body.push_str(&table(block, &caption));
            }
            BlockType::Pagebreak => body.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>"),
            BlockType::Blank => body.push_str(
                "<w:p><w:pPr><w:spacing w:line=\"276\" w:lineRule=\"auto\"/></w:pPr></w:p>",
            ),
        }
    }

    body.push_str("<w:sectPr><w:footerReference w:type=\"default\" r:id=\"rId16\"/><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1985\" w:right=\"1701\" w:bottom=\"1701\" w:left=\"1701\" w:header=\"851\" w:footer=\"992\" w:gutter=\"0\"/><w:pgNumType w:start=\"1\"/><w:cols w:space=\"425\"/><w:docGrid w:type=\"lines\" w:linePitch=\"360\"/></w:sectPr></w:body></w:document>");

    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut buf);
        let opts =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        zw.start_file("[Content_Types].xml", opts)?;
        zw.write_all(content_types().as_bytes())?;
        zw.start_file("_rels/.rels", opts)?;
        zw.write_all(ROOT_RELS.as_bytes())?;
        zw.start_file("word/styles.xml", opts)?;
        zw.write_all(STYLES.as_bytes())?;
        for (name, xml) in [
            ("word/settings.xml", SETTINGS),
            ("word/numbering.xml", NUMBERING),
            ("word/fontTable.xml", FONT_TABLE),
            ("word/webSettings.xml", WEB_SETTINGS),
            ("word/footer1.xml", FOOTER),
            ("word/theme/theme1.xml", THEME),
            ("word/footnotes.xml", FOOTNOTES),
            ("word/endnotes.xml", ENDNOTES),
        ] {
            zw.start_file(name, opts)?;
            zw.write_all(xml.as_bytes())?;
        }
        zw.start_file("word/document.xml", opts)?;
        zw.write_all(HEADER.as_bytes())?;
        zw.write_all(body.as_bytes())?;

        let mut doc_rels = String::from(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering" Target="numbering.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings" Target="settings.xml"/><Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/webSettings" Target="webSettings.xml"/><Relationship Id="rId5" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/fontTable" Target="fontTable.xml"/><Relationship Id="rId16" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer" Target="footer1.xml"/><Relationship Id="rId17" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="theme/theme1.xml"/><Relationship Id="rId18" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footnotes" Target="footnotes.xml"/><Relationship Id="rId19" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/endnotes" Target="endnotes.xml"/>"#,
        );
        doc_rels.push_str(&rels);
        doc_rels.push_str("</Relationships>");
        zw.start_file("word/_rels/document.xml.rels", opts)?;
        zw.write_all(doc_rels.as_bytes())?;

        for (name, data) in &media {
            zw.start_file(format!("word/media/{name}"), opts)?;
            zw.write_all(data)?;
        }

        zw.start_file("docProps/core.xml", opts)?;
        zw.write_all(CORE_PROPS.as_bytes())?;
        zw.start_file("docProps/app.xml", opts)?;
        zw.write_all(APP_PROPS.as_bytes())?;
        zw.finish()?;
    }
    Ok(buf.into_inner())
}

fn pick(explicit: &str, auto: &str) -> String {
    if explicit.trim().is_empty() {
        auto.to_string()
    } else {
        explicit.to_string()
    }
}

fn run_xml(run: &Run, bold: bool) -> String {
    if !run.math.is_empty() {
        if !run.omml.is_empty() && run.math == run.omml_tex {
            return run.omml.clone();
        }
        let node = math::parse(&run.math);
        return math::to_omml(&node);
    }
    if run.text.is_empty() {
        return String::new();
    }
    let mut props = String::from(r#"<w:rPr><w:rFonts w:hint="eastAsia"/>"#);
    if bold || run.bold {
        props.push_str("<w:b/>");
    }
    if run.italic {
        props.push_str("<w:i/>");
    }
    if run.sub {
        props.push_str(r#"<w:vertAlign w:val="subscript"/>"#);
    }
    if run.sup {
        props.push_str(r#"<w:vertAlign w:val="superscript"/>"#);
    }
    props.push_str("</w:rPr>");
    format!(
        "<w:r>{props}<w:t xml:space=\"preserve\">{}</w:t></w:r>",
        escape(&run.text)
    )
}

fn runs_xml(runs: &[Run], bold: bool) -> String {
    runs.iter().map(|r| run_xml(r, bold)).collect()
}

fn cover(doc: &Doc) -> String {
    let mut s = String::new();
    for _ in 0..5 {
        s.push_str(r#"<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/></w:pPr></w:p>"#);
    }
    s.push_str(&format!(
        r#"<w:p><w:pPr><w:pStyle w:val="a3"/></w:pPr><w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
        escape(&doc.title)
    ));
    if !doc.subtitle.is_empty() {
        s.push_str(&format!(
            r#"<w:p><w:pPr><w:pStyle w:val="a3"/></w:pPr><w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
            escape(&doc.subtitle)
        ));
    }
    for _ in 0..9 {
        s.push_str(r#"<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/></w:pPr></w:p>"#);
    }
    let rows = [
        ("実験日", &doc.meta.experiment_date),
        ("提出日", &doc.meta.submit_date),
        ("氏名", &doc.meta.name),
        ("学籍番号", &doc.meta.student_id),
    ];
    for (label, value) in rows {
        if value.is_empty() {
            continue;
        }
        let label_xml = label_run(label);
        s.push_str(&format!(
            r#"<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/><w:ind w:left="3720" w:firstLine="840"/></w:pPr><LABEL><w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t>：</w:t></w:r><w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
            escape(value)
        ).replace("<LABEL>", &label_xml));
    }
    s.push_str(r#"<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/><w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1985" w:right="1701" w:bottom="1701" w:left="1701" w:header="851" w:footer="992" w:gutter="0"/><w:cols w:space="425"/><w:docGrid w:type="lines" w:linePitch="360"/></w:sectPr></w:pPr></w:p>"#);
    s
}

fn heading(level: u8, label: &str, content: &[Run]) -> String {
    if level == 1 {
        format!(
            r#"<w:p><w:pPr><w:pStyle w:val="1"/></w:pPr><w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">{label} </w:t></w:r>{}</w:p>"#,
            runs_xml(content, false)
        )
    } else {
        format!(
            r#"<w:p><w:pPr><w:spacing w:before="120" w:after="40"/></w:pPr><w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">{label} </w:t></w:r>{}</w:p>"#,
            runs_xml(content, false)
        )
    }
}

fn paragraph(content: &[Run]) -> String {
    let empty = content
        .iter()
        .all(|r| r.text.trim().is_empty() && r.math.is_empty());
    if empty {
        return r#"<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/></w:pPr></w:p>"#
            .to_string();
    }
    format!(
        r#"<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/><w:ind w:firstLineChars="100" w:firstLine="240"/></w:pPr>{}</w:p>"#,
        runs_xml(content, false)
    )
}

fn list_item(label: &str, content: &[Run]) -> String {
    format!(
        r#"<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/><w:ind w:left="600" w:hangingChars="250" w:hanging="600"/></w:pPr><w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r>{}</w:p>"#,
        escape(label),
        runs_xml(content, false)
    )
}

fn bullet(content: &[Run]) -> String {
    format!(
        r#"<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto"/></w:pPr><w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">・</w:t></w:r>{}</w:p>"#,
        runs_xml(content, false)
    )
}

const EMTU: f64 = 360000.0;

fn figure(
    block: &Block,
    caption: &str,
    media: &mut Vec<(String, Vec<u8>)>,
    rels: &mut String,
    next_rel: &mut usize,
    docpr: usize,
) -> Result<String> {
    let Some(data) = decode_data_url(&block.image) else {
        return Ok(paragraph(&[Run {
            text: "画像を読み込めませんでした".into(),
            ..Default::default()
        }]));
    };
    let (w, h) = image_size(&data).ok_or_else(|| anyhow!("画像サイズを取得できません"))?;
    let width_cm = if block.width_cm > 0.0 {
        block.width_cm
    } else {
        15.0
    };
    let cx = (width_cm * EMTU).round() as i64;
    let cy = (w as f64).max(1.0);
    let cy = (h as f64 / cy * cx as f64).round() as i64;

    *next_rel += 1;
    let rid = format!("rId{next_rel}");
    let name = format!("image{}.png", media.len() + 1);
    media.push((name.clone(), data));
    rels.push_str(&format!(
        r#"<Relationship Id="{rid}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/{name}"/>"#
    ));

    let mut s = String::new();
    s.push_str(r#"<w:p><w:pPr><w:ind w:left="600" w:hangingChars="250" w:hanging="600"/><w:jc w:val="center"/></w:pPr><w:r><w:rPr><w:noProof/></w:rPr>"#);
    s.push_str(&format!(
        r#"<w:drawing><wp:inline distT="0" distB="0" distL="0" distR="0"><wp:extent cx="{cx}" cy="{cy}"/><wp:effectExtent l="0" t="0" r="0" b="0"/><wp:docPr id="{docpr}" name="図 {docpr}"/><wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect="1"/></wp:cNvGraphicFramePr>"#
    ));
    s.push_str(r#"<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="0" name=""/><pic:cNvPicPr/></pic:nvPicPr>"#);
    s.push_str(&format!(
        r#"<pic:blipFill><a:blip r:embed="{rid}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>"#
    ));
    if !caption.is_empty() {
        s.push_str(&format!(
            r#"<w:p><w:pPr><w:ind w:left="600" w:hangingChars="250" w:hanging="600"/><w:jc w:val="center"/></w:pPr><w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
            escape(caption)
        ));
    }
    Ok(s)
}

fn table(block: &Block, caption: &str) -> String {
    let mut s = String::new();
    if !caption.is_empty() {
        s.push_str(&format!(
            r#"<w:p><w:pPr><w:ind w:left="600" w:hangingChars="250" w:hanging="600"/><w:jc w:val="center"/></w:pPr><w:r><w:rPr><w:rFonts w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
            escape(caption)
        ));
    }
    let cols = block.rows.iter().map(|r| r.len()).max().unwrap_or(0);
    if cols == 0 {
        return s;
    }
    let width = 9200 / cols;
    s.push_str(r#"<w:tbl><w:tblPr><w:tblStyle w:val="af0"/><w:tblW w:w="0" w:type="auto"/><w:tblInd w:w="600" w:type="dxa"/><w:tblLook w:val="04A0" w:firstRow="1" w:lastRow="0" w:firstColumn="1" w:lastColumn="0" w:noHBand="0" w:noVBand="1"/></w:tblPr><w:tblGrid>"#);
    for _ in 0..cols {
        s.push_str(&format!(r#"<w:gridCol w:w="{width}"/>"#));
    }
    s.push_str("</w:tblGrid>");
    for (ri, row) in block.rows.iter().enumerate() {
        s.push_str("<w:tr>");
        let header = block.has_header && ri == 0;
        for ci in 0..cols {
            s.push_str("<w:tc><w:tcPr>");
            s.push_str(&format!(r#"<w:tcW w:w="{width}" w:type="dxa"/>"#));
            if header {
                s.push_str(r#"<w:shd w:val="clear" w:color="auto" w:fill="F2F2F2"/>"#);
            }
            s.push_str(
                r#"<w:vAlign w:val="center"/></w:tcPr><w:p><w:pPr><w:jc w:val="center"/></w:pPr>"#,
            );
            if let Some(cell) = row.get(ci) {
                s.push_str(&runs_xml(cell, header));
            }
            s.push_str("</w:p></w:tc>");
        }
        s.push_str("</w:tr>");
    }
    s.push_str(r#"</w:tbl><w:p><w:pPr><w:spacing w:after="0"/></w:pPr></w:p>"#);
    s
}

fn label_run(label: &str) -> String {
    let chars: Vec<char> = label.chars().collect();
    let mut text = String::new();
    for (i, c) in chars.iter().enumerate() {
        if i > 0 {
            text.push(' ');
        }
        text.push(*c);
    }
    format!(
        r#"<w:r><w:rPr><w:rFonts w:hint="eastAsia"/><w:fitText w:val="1200"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r>"#,
        escape(&text)
    )
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn decode_data_url(url: &str) -> Option<Vec<u8>> {
    let comma = url.find(',')?;
    if !url[..comma].contains("base64") {
        return None;
    }
    crate::util::base64_decode(&url[comma + 1..])
}

fn image_size(data: &[u8]) -> Option<(u32, u32)> {
    use image::GenericImageView;
    let img = image::load_from_memory(data).ok()?;
    Some(img.dimensions())
}

fn content_types() -> String {
    let mut s = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Default Extension="jpeg" ContentType="image/jpeg"/><Default Extension="gif" ContentType="image/gif"/>"#,
    );
    for (part, ct) in [
        (
            "/word/document.xml",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml",
        ),
        (
            "/word/styles.xml",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml",
        ),
        (
            "/word/settings.xml",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml",
        ),
        (
            "/word/webSettings.xml",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.webSettings+xml",
        ),
        (
            "/word/numbering.xml",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml",
        ),
        (
            "/word/fontTable.xml",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.fontTable+xml",
        ),
        (
            "/word/footer1.xml",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml",
        ),
        (
            "/word/footnotes.xml",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.footnotes+xml",
        ),
        (
            "/word/endnotes.xml",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.endnotes+xml",
        ),
        (
            "/word/theme/theme1.xml",
            "application/vnd.openxmlformats-officedocument.theme+xml",
        ),
        (
            "/docProps/core.xml",
            "application/vnd.openxmlformats-package.core-properties+xml",
        ),
        (
            "/docProps/app.xml",
            "application/vnd.openxmlformats-officedocument.extended-properties+xml",
        ),
    ] {
        s.push_str(&format!(
            r#"<Override PartName="{part}" ContentType="{ct}"/>"#
        ));
    }
    s.push_str("</Types>");
    s
}

const ROOT_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/></Relationships>"#;
const CORE_PROPS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:dcmitype="http://purl.org/dc/dcmitype/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dc:creator>report-editor</dc:creator><cp:lastModifiedBy>report-editor</cp:lastModifiedBy></cp:coreProperties>"#;
const APP_PROPS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"><Application>report-editor</Application></Properties>"#;

include!("template_parts.rs");
