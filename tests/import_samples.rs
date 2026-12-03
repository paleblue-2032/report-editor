use report_editor::docx;
use report_editor::model::BlockType;

fn sample(name: &str) -> Option<std::path::PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let path = std::path::PathBuf::from(home)
        .join("Documents")
        .join(format!("LTspiceを用いた電気・電子回路のシミュレーション_{name}.docx"));
    path.exists().then_some(path)
}

#[test]
fn imports_figures_equations_and_headings() {
    let Some(path) = sample("過渡応答") else {
        eprintln!("sample docx not found, skipping");
        return;
    };
    let data = std::fs::read(path).unwrap();
    let doc = docx::import::import(&data).unwrap();
    let count = |kind: BlockType| doc.blocks.iter().filter(|b| b.kind == kind).count();
    assert!(count(BlockType::Figure) >= 8, "figures");
    assert!(count(BlockType::Equation) >= 10, "equations");
    assert_eq!(count(BlockType::H1), 3, "headings");
    assert!(!doc.title.is_empty());
    assert!(!doc.meta.name.is_empty());
}

#[test]
fn exports_docx_with_content() {
    let mut doc = report_editor::model::Doc::new_report();
    doc.title = "テスト".into();
    let bytes = docx::export(&doc).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut names = Vec::new();
    for i in 0..zip.len() {
        names.push(zip.by_index(i).unwrap().name().to_string());
    }
    assert!(names.iter().any(|n| n == "word/document.xml"));
    assert!(names.iter().any(|n| n == "word/styles.xml"));
}
