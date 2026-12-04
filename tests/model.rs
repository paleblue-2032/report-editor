use report_editor::model::{Block, BlockType, Doc, Labels, Run, caption_text, math};

fn run(text: &str) -> Run {
    Run {
        text: text.into(),
        ..Default::default()
    }
}

#[test]
fn labels_number_headings_and_lists() {
    let mut doc = Doc::default();
    let mut h1a = Block::new(BlockType::H1);
    h1a.content = vec![run("目的")];
    let mut h1b = Block::new(BlockType::H1);
    h1b.content = vec![run("検討課題")];
    doc.blocks = vec![
        h1a,
        Block::new(BlockType::List),
        h1b,
        Block::new(BlockType::Figure),
    ];
    let labels = Labels::compute(&doc);
    assert_eq!(labels.get(&doc.blocks[0].id), "1.");
    assert_eq!(labels.get(&doc.blocks[1].id), "（1）");
    assert_eq!(labels.get(&doc.blocks[2].id), "2.");
    assert_eq!(labels.get(&doc.blocks[3].id), "図1");
}

#[test]
fn caption_includes_label() {
    assert_eq!(caption_text("図6a", "R = 100"), "図6a\u{3000}R = 100");
    assert_eq!(caption_text("", "だけ"), "だけ");
    assert_eq!(caption_text("図1", ""), "図1");
}

#[test]
fn parses_fraction_to_typst() {
    let node = math::parse(r"\frac{E}{R}");
    assert_eq!(math::to_typst(&node), "frac(E, R)");
}

#[test]
fn parses_scripts_and_greek() {
    let node = math::parse(r"e^{-t/(RC)}");
    assert!(math::to_typst(&node).contains('^'));
    let node = math::parse(r"\tau = RC");
    assert!(math::to_typst(&node).contains('τ'));
}

#[test]
fn typst_spaces_do_not_break_lines() {
    let node = math::parse(r"a\ b");
    let typst = math::to_typst(&node);
    assert!(typst.contains("thin"), "{typst}");
    assert!(!typst.contains("\\ "), "{typst}");
}

#[test]
fn typst_scripts_keep_simple_bases_unwrapped() {
    let node = math::parse("x^{2}");
    assert_eq!(math::to_typst(&node), "x^(2)");
}

#[test]
fn omml_wraps_fraction() {
    let node = math::parse(r"\frac{a}{b}");
    let omml = math::to_omml(&node);
    assert!(omml.starts_with("<m:oMath>"));
    assert!(omml.contains("<m:f>"));
}
