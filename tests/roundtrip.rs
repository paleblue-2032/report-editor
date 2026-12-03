use report_editor::docx;
use report_editor::model::{Block, BlockType, Doc, Run};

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
        content: vec![Run { math: r"\frac{E}{R}".into(), ..Default::default() }],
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
    assert!((figure.width_cm - 8.0).abs() < 0.2, "width {}", figure.width_cm);
    assert!(figure.caption.contains("テスト図"));
}

#[test]
fn docx_xml_is_well_formed() {
    use quick_xml::events::Event;
    use quick_xml::Reader;
    let bytes = docx::export(&Doc::new_report()).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    for name in ["word/document.xml", "word/styles.xml", "[Content_Types].xml"] {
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
