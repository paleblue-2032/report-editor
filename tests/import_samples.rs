use report_editor::docx;
use report_editor::model::BlockType;

fn sample(name: &str) -> Option<std::path::PathBuf> {
    let file = format!("LTspiceを用いた電気・電子回路のシミュレーション_{name}.docx");
    let mut roots = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        roots.push(std::path::PathBuf::from(home).join("Documents"));
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        roots.push(std::path::PathBuf::from(home).join("Documents"));
    }
    roots.push(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../reference"));
    roots
        .into_iter()
        .map(|root| root.join(&file))
        .find(|path| path.exists())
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
    let inline = doc
        .blocks
        .iter()
        .filter(|block| block.kind == BlockType::P)
        .flat_map(|block| block.content.iter())
        .filter(|run| !run.math.is_empty())
        .count();
    assert!(inline >= 2, "inline math runs");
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
