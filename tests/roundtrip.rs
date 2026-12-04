use report_editor::docx;
use report_editor::model::{Block, BlockType, Doc, Run};

fn document_xml(bytes: Vec<u8>) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut file = zip.by_name("word/document.xml").unwrap();
    let mut xml = String::new();
    std::io::Read::read_to_string(&mut file, &mut xml).unwrap();
    xml
}

fn reference_sample() -> Option<std::path::PathBuf> {
    let path =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../reference/sample.docx");
    path.exists().then_some(path)
}

fn tiny_png_data_url() -> String {
    // 1x1 transparent PNG.
    const B64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
    format!("data:image/png;base64,{B64}")
}

#[test]
fn docx_roundtrip_keeps_structure() {
    let mut doc = Doc::new_report();
    doc.title = "往復テスト".into();
    doc.subtitle = "サブ".into();
    doc.meta.name = "山田太郎".into();
    doc.blocks.push(Block {
        kind: BlockType::Equation,
        content: vec![Run {
            math: r"\frac{E}{R}".into(),
            ..Default::default()
        }],
        ..Block::new(BlockType::Equation)
    });
    let mut fig = Block::new(BlockType::Figure);
    fig.image = tiny_png_data_url();
    fig.width_cm = 8.0;
    fig.caption = "テスト図".into();
    doc.blocks.push(fig);

    let bytes = docx::export(&doc).unwrap();
    let back = docx::import::import(&bytes).unwrap();
    assert_eq!(back.title, "往復テスト");
    assert_eq!(back.subtitle, "サブ");
    assert!(back.blocks.iter().any(|b| b.kind == BlockType::Equation));
    let figure = back
        .blocks
        .iter()
        .find(|b| b.kind == BlockType::Figure)
        .expect("figure survives");
    assert!(figure.image.starts_with("data:image/png;base64,"));
    assert!(
        (figure.width_cm - 8.0).abs() < 0.2,
        "width {}",
        figure.width_cm
    );
    assert!(figure.caption.contains("テスト図"));
}

#[test]
fn reference_omml_structure_is_preserved() {
    let Some(path) = reference_sample() else {
        eprintln!("reference/sample.docx not found, skipping");
        return;
    };
    let data = std::fs::read(path).unwrap();
    let doc = docx::import::import(&data).unwrap();
    assert!(
        doc.blocks
            .iter()
            .any(|block| block.math_source().contains("\\frac")),
        "OMML is converted to TeX for previews"
    );
    assert_eq!(
        doc.blocks
            .iter()
            .filter(|block| block.kind == BlockType::Equation)
            .count(),
        13,
        "display equations"
    );

    let xml = document_xml(docx::export(&doc).unwrap());
    assert_eq!(xml.matches("<m:oMathPara").count(), 13, "oMathPara");
    assert_eq!(xml.matches("<m:oMath>").count(), 15, "oMath");
    assert_eq!(xml.matches("<m:f>").count(), 8, "fractions");
    assert_eq!(xml.matches("<m:sSub>").count(), 15, "subscripts");
    assert_eq!(xml.matches("<m:sSup>").count(), 7, "superscripts");
    assert_eq!(xml.matches("<m:d>").count(), 11, "delimiters");
}

#[test]
fn edited_equation_drops_raw_omml() {
    let raw = "<m:oMath><m:r><m:t>x</m:t></m:r></m:oMath>";
    let mut doc = Doc::new_report();
    let mut block = Block::new(BlockType::Equation);
    block.content = vec![Run {
        math: "x".into(),
        omml: raw.into(),
        omml_tex: "x".into(),
        ..Default::default()
    }];
    doc.blocks.push(block);

    let xml = document_xml(docx::export(&doc).unwrap());
    assert!(xml.contains(raw), "raw OMML is reused while unedited");

    doc.blocks.last_mut().unwrap().content[0].math = "\\frac{a}{b}".into();
    let xml = document_xml(docx::export(&doc).unwrap());
    assert!(!xml.contains(raw), "edited math ignores raw OMML");
    assert!(xml.contains("<m:f>"), "edited math is regenerated");
}

#[test]
fn docx_xml_is_well_formed() {
    use quick_xml::Reader;
    use quick_xml::events::Event;
    let bytes = docx::export(&Doc::new_report()).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    for name in [
        "word/document.xml",
        "word/styles.xml",
        "[Content_Types].xml",
    ] {
        let mut file = zip.by_name(name).unwrap();
        let mut xml = String::new();
        std::io::Read::read_to_string(&mut file, &mut xml).unwrap();
        let mut reader = Reader::from_str(&xml);
        let mut errors = 0;
        loop {
            match reader.read_event() {
                Ok(Event::Eof) => break,
                Err(_) => errors += 1,
                _ => {}
            }
        }
        assert_eq!(errors, 0, "{name} has XML errors");
    }
}
