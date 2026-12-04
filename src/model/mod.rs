pub mod math;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Doc {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub meta: Meta,
    #[serde(default)]
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Meta {
    #[serde(default, rename = "experimentDate")]
    pub experiment_date: String,
    #[serde(default, rename = "submitDate")]
    pub submit_date: String,
    #[serde(default)]
    pub name: String,
    #[serde(default, rename = "studentId")]
    pub student_id: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Run {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub math: String,
    /// Raw `<m:oMath>` / `<m:oMathPara>` XML kept from an imported docx. It is
    /// written back unchanged while `math` still matches `omml_tex`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub omml: String,
    /// TeX text captured together with `omml`; used to detect edits.
    #[serde(default, skip_serializing_if = "String::is_empty", rename = "ommlTex")]
    pub omml_tex: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub sub: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub sup: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BlockType {
    H1,
    H2,
    P,
    List,
    Bullet,
    Figure,
    Table,
    Equation,
    Pagebreak,
    Blank,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: BlockType,
    #[serde(default)]
    pub content: Vec<Run>,
    #[serde(default, rename = "autoNumber")]
    pub auto_number: Option<bool>,
    #[serde(default)]
    pub marker: String,
    #[serde(default)]
    pub image: String,
    #[serde(default, rename = "imageName")]
    pub image_name: String,
    #[serde(default, rename = "widthCm")]
    pub width_cm: f64,
    #[serde(default)]
    pub caption: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub rows: Vec<Vec<Vec<Run>>>,
    #[serde(default, rename = "hasHeader")]
    pub has_header: bool,
}

impl Block {
    pub fn new(kind: BlockType) -> Self {
        Self {
            id: format!("b{}", uuid::Uuid::new_v4().simple()),
            kind,
            content: Vec::new(),
            auto_number: Some(true),
            marker: String::new(),
            image: String::new(),
            image_name: String::new(),
            width_cm: 0.0,
            caption: String::new(),
            label: String::new(),
            rows: Vec::new(),
            has_header: true,
        }
    }

    pub fn plain(&self) -> String {
        plain(&self.content)
    }

    /// TeX source of an equation block.
    pub fn math_source(&self) -> String {
        for run in &self.content {
            if !run.math.is_empty() {
                return run.math.clone();
            }
        }
        plain(&self.content)
    }

    pub fn is_empty(&self) -> bool {
        self.content
            .iter()
            .all(|r| r.text.trim().is_empty() && r.math.is_empty())
    }
}

pub fn plain(runs: &[Run]) -> String {
    let mut out = String::new();
    for run in runs {
        if !run.math.is_empty() {
            out.push('$');
            out.push_str(&run.math);
            out.push('$');
        } else {
            out.push_str(&run.text);
        }
    }
    out
}

/// Automatic numbering for headings, list items, figures and tables.
pub struct Labels {
    map: std::collections::HashMap<String, String>,
}

impl Labels {
    pub fn compute(doc: &Doc) -> Self {
        let mut map = std::collections::HashMap::new();
        let (mut h1, mut h2, mut li, mut fig, mut tbl) = (0, 0, 0, 0, 0);
        for b in &doc.blocks {
            match b.kind {
                BlockType::H1 => {
                    h1 += 1;
                    h2 = 0;
                    li = 0;
                    map.insert(b.id.clone(), format!("{h1}."));
                }
                BlockType::H2 => {
                    h2 += 1;
                    map.insert(b.id.clone(), format!("{h1}.{h2}"));
                }
                BlockType::List => {
                    if b.auto_number == Some(false) {
                        map.insert(b.id.clone(), b.marker.clone());
                    } else {
                        li += 1;
                        map.insert(b.id.clone(), format!("（{li}）"));
                    }
                }
                BlockType::Bullet => {
                    map.insert(b.id.clone(), "・".to_string());
                }
                BlockType::Figure => {
                    fig += 1;
                    let label = if b.label.is_empty() {
                        format!("図{fig}")
                    } else {
                        b.label.clone()
                    };
                    map.insert(b.id.clone(), label);
                }
                BlockType::Table => {
                    tbl += 1;
                    let label = if b.label.is_empty() {
                        format!("表{tbl}")
                    } else {
                        b.label.clone()
                    };
                    map.insert(b.id.clone(), label);
                }
                _ => {}
            }
        }
        Self { map }
    }

    pub fn get(&self, id: &str) -> String {
        self.map.get(id).cloned().unwrap_or_default()
    }
}

/// Caption line including the figure/table label.
pub fn caption_text(label: &str, caption: &str) -> String {
    let label = label.trim();
    let caption = caption.trim();
    match (label.is_empty(), caption.is_empty()) {
        (false, false) => format!("{label}\u{3000}{caption}"),
        (false, true) => label.to_string(),
        _ => caption.to_string(),
    }
}

impl Default for Doc {
    fn default() -> Self {
        Self {
            version: 1,
            title: String::new(),
            subtitle: String::new(),
            meta: Meta::default(),
            blocks: Vec::new(),
        }
    }
}

impl Doc {
    pub fn new_report() -> Self {
        let today = chrono_like_now();
        Self {
            version: 1,
            title: "レポートタイトル".into(),
            subtitle: String::new(),
            meta: Meta {
                experiment_date: today.clone(),
                submit_date: today,
                name: String::new(),
                student_id: String::new(),
            },
            blocks: vec![
                Block {
                    content: vec![Run {
                        text: "目的".into(),
                        ..Default::default()
                    }],
                    ..Block::new(BlockType::H1)
                },
                Block::new(BlockType::P),
                Block {
                    content: vec![Run {
                        text: "検討課題".into(),
                        ..Default::default()
                    }],
                    ..Block::new(BlockType::H1)
                },
                Block::new(BlockType::List),
                Block {
                    content: vec![Run {
                        text: "参考文献".into(),
                        ..Default::default()
                    }],
                    ..Block::new(BlockType::H1)
                },
                Block::new(BlockType::P),
            ],
        }
    }
}

fn chrono_like_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Days since epoch -> civil date (Howard Hinnant's algorithm).
    let days = (secs / 86_400) as i64;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y}年{m}月{d}日")
}
