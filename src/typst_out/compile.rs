//! Typst compilation: builds a World from the generated source + embedded
//! images, then renders pages to SVG (preview) and PDF (export).

use std::path::PathBuf;
use std::sync::OnceLock;

use anyhow::{Result, anyhow};
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime};
use typst::layout::{Abs, Page, PagedDocument};
use typst::syntax::{FileId, Source, VirtualPath};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, World};
use typst_kit::fonts::{FontSearcher, Fonts};

use crate::typst_out::Typed;

struct ReportWorld {
    fonts: &'static Fonts,
    book: LazyHash<FontBook>,
    library: LazyHash<Library>,
    main: Source,
    files: Vec<(String, Bytes)>,
    now: Option<Datetime>,
}

static FONTS: OnceLock<Fonts> = OnceLock::new();

fn fonts() -> &'static Fonts {
    FONTS.get_or_init(|| {
        // Bundle BIZ UD Gothic so PDF output always has Japanese glyphs, and
        // still search system fonts for Mincho-style serif faces.
        let dirs: Vec<String> = crate::util::font_dirs()
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        let mut searcher = FontSearcher::new();
        searcher.include_system_fonts(true);
        searcher.search_with::<_, &str>(dirs.iter().map(|s| s.as_str()))
    })
}

impl World for ReportWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(FileError::NotFound("unknown".into()))
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        let name = id.vpath().as_rooted_path().to_string_lossy().to_string();
        for (file, data) in &self.files {
            if name.ends_with(file) {
                return Ok(data.clone());
            }
        }
        Err(FileError::NotFound("unknown".into()))
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.fonts.get(index).and_then(|slot| slot.get())
    }

    fn today(&self, _offset: Option<i64>) -> Option<Datetime> {
        self.now
    }
}

fn compile(typed: &Typed) -> Result<PagedDocument> {
    let files: Vec<(String, Bytes)> = typed
        .images
        .iter()
        .enumerate()
        .map(|(i, data)| (format!("img{i}.png"), Bytes::new(data.clone())))
        .collect();
    let main = Source::new(
        FileId::new(None, VirtualPath::new("main.typ")),
        typed.source.clone(),
    );
    let world = ReportWorld {
        fonts: fonts(),
        book: LazyHash::new(fonts().book.clone()),
        library: LazyHash::new(Library::default()),
        main,
        files,
        now: Datetime::from_ymd(2026, 1, 1),
    };
    let result = typst::compile::<PagedDocument>(&world);
    match result.output {
        Ok(doc) => Ok(doc),
        Err(errors) => {
            let mut msg = String::from("Typst のコンパイルに失敗しました:\n");
            for e in errors {
                msg.push_str(&e.message);
                msg.push('\n');
            }
            Err(anyhow!(msg))
        }
    }
}

/// Renders every page to an SVG string sized to the page.
pub fn pages_svg(typed: &Typed) -> Result<Vec<String>> {
    let doc = compile(typed)?;
    Ok(doc.pages.iter().map(typst_svg::svg).collect())
}

/// Produces a PDF entirely in-process.
pub fn to_pdf(typed: &Typed) -> Result<Vec<u8>> {
    let doc = compile(typed)?;
    let pdf = typst_pdf::pdf(&doc, &typst_pdf::PdfOptions::default())
        .map_err(|e| anyhow!("PDF 生成に失敗: {e:?}"))?;
    Ok(pdf)
}

/// Renders a single page to a raster image for the editor preview.
pub fn page_image(page: &Page, scale: f32) -> Result<egui::ColorImage> {
    let svg = typst_svg::svg(page);
    render_svg(&svg, scale)
}

pub fn render_svg(svg: &str, scale: f32) -> Result<egui::ColorImage> {
    let tree = resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default())
        .map_err(|e| anyhow!("SVG の解析に失敗: {e}"))?;
    let size = tree.size();
    let w = (size.width() * scale).ceil() as u32;
    let h = (size.height() * scale).ceil() as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w.max(1), h.max(1))
        .ok_or_else(|| anyhow!("画像バッファを確保できません"))?;
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [pixmap.width() as usize, pixmap.height() as usize],
        pixmap.data(),
    );
    Ok(image)
}

pub fn pages_png(typed: &Typed, scale: f32) -> Result<Vec<egui::ColorImage>> {
    let doc = compile(typed)?;
    let mut out = Vec::new();
    for page in &doc.pages {
        out.push(page_image(page, scale)?);
    }
    Ok(out)
}

/// Debug helper: writes the Typst source next to the temp files.
pub fn dump_source(typed: &Typed) -> Result<PathBuf> {
    let path = std::env::temp_dir().join("report-editor-debug.typ");
    std::fs::write(&path, &typed.source)?;
    Ok(path)
}

#[allow(dead_code)]
fn _abs(v: f64) -> Abs {
    Abs::pt(v)
}

pub fn debug_fonts() -> Vec<String> {
    fonts()
        .book
        .families()
        .map(|(n, _)| n.to_string())
        .collect()
}
