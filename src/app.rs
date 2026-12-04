use std::path::PathBuf;

use eframe::egui;
use egui::{Color32, RichText};

use crate::docx;
use crate::model::{Block, BlockType, Doc, Run, math};
use crate::typst_out::{self, Typed};
use crate::ui::dialogs::DialogState;

#[derive(Clone, Copy, PartialEq)]
pub enum Format {
    Bold,
    Italic,
    Sub,
    Sup,
}

impl Format {
    pub fn label(&self) -> &'static str {
        match self {
            Format::Bold => "B",
            Format::Italic => "I",
            Format::Sub => "x₂",
            Format::Sup => "x²",
        }
    }
}

#[derive(Clone)]
pub struct MathEditor {
    pub block_index: usize,
    pub run_index: Option<usize>,
}

pub struct App {
    pub doc: Doc,
    pub path: Option<PathBuf>,
    pub selected: Option<String>,
    pub scroll_to_selected: bool,
    pub dirty: bool,

    pub typed: Option<Typed>,
    pub preview_error: Option<String>,
    pub page_textures: Vec<egui::TextureHandle>,
    pub preview_page: usize,
    pub preview_dirty: bool,
    pub preview_scale: f32,

    pub math_editor: Option<MathEditor>,
    pub math_tex: String,
    pub math_preview_tex: Option<egui::TextureHandle>,
    pub math_error: Option<String>,

    pub dialog: DialogState,
    pub status: String,
    pub toast: Option<(String, f64)>,
    pub last_edit_ms: u128,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        // Japanese text needs a CJK font. Prefer the bundled BIZ UD Gothic so
        // the UI looks the same on every platform, then fall back to system
        // fonts when present.
        let mut cjk = None;
        'bundled: for dir in crate::util::font_dirs() {
            for name in ["BIZUDGothic-Regular.ttf", "BIZUDPGothic-Regular.ttf"] {
                if let Ok(data) = std::fs::read(dir.join(name)) {
                    cjk = Some(data);
                    break 'bundled;
                }
            }
        }
        if cjk.is_none() {
            for path in [
                "/usr/share/fonts/opentype/noto/NotoSerifCJK-Regular.ttc",
                "/usr/share/fonts/truetype/noto/NotoSerifCJK-Regular.ttc",
                "/nix/store/x64izksg1yps3q500dgqd0n7k5djryib-noto-fonts-cjk-serif-2.003/share/fonts/opentype/noto-cjk/NotoSerifCJK-VF.otf.ttc",
            ] {
                if let Ok(data) = std::fs::read(path) {
                    cjk = Some(data);
                    break;
                }
            }
        }
        if cjk.is_none()
            && let Some(font) = std::env::var_os("REPORT_EDITOR_CJK_FONT")
        {
            cjk = std::fs::read(font).ok();
        }
        if let Some(data) = cjk {
            fonts.font_data.insert(
                "cjk".into(),
                std::sync::Arc::new(egui::FontData::from_owned(data)),
            );
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts.families.entry(family).or_default().push("cjk".into());
            }
        }
        cc.egui_ctx.set_fonts(fonts);
        crate::ui::textures::set_context(&cc.egui_ctx);

        let mut app = Self {
            doc: Doc::new_report(),
            path: None,
            selected: None,
            scroll_to_selected: false,
            dirty: false,
            typed: None,
            preview_error: None,
            page_textures: Vec::new(),
            preview_page: 0,
            preview_dirty: true,
            preview_scale: 1.4,

            math_editor: None,
            math_tex: String::new(),
            math_preview_tex: None,
            math_error: None,
            dialog: DialogState::new(),
            status: String::new(),
            toast: None,
            last_edit_ms: 0,
        };
        app.rebuild_preview(&cc.egui_ctx);
        app
    }

    pub fn request_preview(&mut self) {
        self.preview_dirty = true;
        self.dirty = true;
        self.last_edit_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
    }

    pub fn rebuild_preview(&mut self, ctx: &egui::Context) {
        let typed = typst_out::build(&self.doc);
        match crate::typst_out::compile::pages_png(&typed, self.preview_scale) {
            Ok(pages) => {
                self.preview_error = None;
                self.page_textures.clear();
                for (i, image) in pages.into_iter().enumerate() {
                    let handle =
                        ctx.load_texture(format!("page{i}"), image, egui::TextureOptions::LINEAR);
                    self.page_textures.push(handle);
                }
                if self.preview_page >= self.page_textures.len() {
                    self.preview_page = self.page_textures.len().saturating_sub(1);
                }
                self.typed = Some(typed);
            }
            Err(err) => {
                self.preview_error = Some(err.to_string());
                if let Ok(path) = crate::typst_out::compile::dump_source(&typed) {
                    self.preview_error = Some(format!("{}（ソース: {}）", err, path.display()));
                }
                self.typed = Some(typed);
            }
        }
        self.preview_dirty = false;
    }

    pub fn add_block(&mut self, kind: BlockType) {
        let mut block = Block::new(kind);
        if kind == BlockType::Figure {
            block.width_cm = 15.0;
            block.has_header = false;
        }
        if kind == BlockType::Table {
            block.rows = vec![vec![vec![]; 2]; 2];
            block.has_header = true;
        }
        let insert_at = self
            .selected
            .as_ref()
            .and_then(|id| self.doc.blocks.iter().position(|b| &b.id == id))
            .map(|i| i + 1)
            .unwrap_or(self.doc.blocks.len());
        self.doc.blocks.insert(insert_at, block);
        self.selected = Some(self.doc.blocks[insert_at].id.clone());
        self.request_preview();
    }

    pub fn insert_after(&mut self, index: usize, kind: BlockType) {
        let block = Block::new(kind);
        self.doc.blocks.insert(index + 1, block);
        self.request_preview();
    }

    pub fn move_block(&mut self, index: usize, delta: i32) {
        let target = index as i32 + delta;
        if target < 0 || target as usize >= self.doc.blocks.len() {
            return;
        }
        let block = self.doc.blocks.remove(index);
        self.doc.blocks.insert(target as usize, block);
        self.request_preview();
    }

    pub fn delete_block(&mut self, index: usize) {
        if index < self.doc.blocks.len() {
            self.doc.blocks.remove(index);
            self.request_preview();
        }
    }

    pub fn resize_table(&mut self, index: usize, rows: usize, cols: usize) {
        if let Some(block) = self.doc.blocks.get_mut(index) {
            let mut next = vec![vec![Vec::new(); cols]; rows];
            for (r, row) in block.rows.iter().enumerate().take(rows) {
                for (c, cell) in row.iter().enumerate().take(cols) {
                    next[r][c] = cell.clone();
                }
            }
            block.rows = next;
            self.request_preview();
        }
    }

    pub fn toggle_format(&mut self, format: Format) {
        let Some(id) = self.selected.clone() else {
            self.toast("ブロックを選択してください");
            return;
        };
        // The text editor does not expose a selection, so the toggle applies to
        // the whole block's runs, matching the toolbar's active state.
        if let Some(block) = self.doc.blocks.iter_mut().find(|b| b.id == id) {
            for run in &mut block.content {
                if !run.math.is_empty() {
                    continue;
                }
                match format {
                    Format::Bold => run.bold = !run.bold,
                    Format::Italic => run.italic = !run.italic,
                    Format::Sub => {
                        run.sub = !run.sub;
                        if run.sub {
                            run.sup = false;
                        }
                    }
                    Format::Sup => {
                        run.sup = !run.sup;
                        if run.sup {
                            run.sub = false;
                        }
                    }
                }
            }
            self.request_preview();
        }
    }

    pub fn format_selection_as_math(&mut self) {
        let Some(id) = self.selected.clone() else {
            self.toast("ブロックを選択してください");
            return;
        };
        let Some(index) = self.doc.blocks.iter().position(|b| b.id == id) else {
            return;
        };
        self.open_math_editor(index, Some(0));
    }

    pub fn open_math_editor(&mut self, block_index: usize, run_index: Option<usize>) {
        let tex = self
            .doc
            .blocks
            .get(block_index)
            .and_then(|b| {
                run_index
                    .and_then(|r| b.content.get(r))
                    .map(|run| run.math.clone())
            })
            .unwrap_or_default();
        self.math_tex = tex;
        self.math_editor = Some(MathEditor {
            block_index,
            run_index,
        });
        self.rebuild_math_preview();
    }

    pub fn rebuild_math_preview(&mut self) {
        let node = math::parse(&self.math_tex);
        let typst = math::to_typst(&node);
        let src = format!(
            "#set page(width: auto, height: auto, margin: 4pt)\n#set text(size: 16pt, font: (\"MS Mincho\", \"Noto Serif CJK JP\"))\n$ {typst} $\n"
        );
        let typed = Typed {
            source: src,
            images: Vec::new(),
        };
        match crate::typst_out::compile::pages_png(&typed, 1.0) {
            Ok(mut pages) => {
                self.math_error = None;
                if pages.is_empty() {
                    self.math_preview_tex = None;
                } else {
                    let image = pages.remove(0);
                    self.math_preview_tex =
                        Some(crate::ui::textures::load_texture("mathpreview", image));
                }
            }
            Err(err) => {
                self.math_error = Some(err.to_string());
                self.math_preview_tex = None;
            }
        }
    }

    pub fn apply_math_editor(&mut self) {
        let Some(editor) = self.math_editor.clone() else {
            return;
        };
        let tex = self.math_tex.trim().to_string();
        if let Some(block) = self.doc.blocks.get_mut(editor.block_index) {
            match editor.run_index {
                Some(run_index) if run_index < block.content.len() => {
                    block.content[run_index].math = tex;
                    block.content[run_index].text.clear();
                }
                _ => {
                    block.content.push(Run {
                        math: tex,
                        ..Default::default()
                    });
                }
            }
        }
        self.math_editor = None;
        self.request_preview();
    }

    pub fn add_figure_from_path(&mut self, path: &std::path::Path) {
        let Ok(bytes) = std::fs::read(path) else {
            self.toast("画像を読み込めませんでした");
            return;
        };
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png")
            .to_lowercase();
        let mime = match ext.as_str() {
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            _ => "image/png",
        };
        let mut block = Block::new(BlockType::Figure);
        block.image = format!("data:{mime};base64,{}", crate::util::base64_encode(&bytes));
        block.image_name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        block.width_cm = 15.0;
        block.has_header = false;
        let insert_at = self
            .selected
            .as_ref()
            .and_then(|id| self.doc.blocks.iter().position(|b| &b.id == id))
            .map(|i| i + 1)
            .unwrap_or(self.doc.blocks.len());
        self.selected = Some(block.id.clone());
        self.doc.blocks.insert(insert_at, block);
        self.request_preview();
    }

    pub fn pick_image(&mut self, block_index: usize) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("画像", &["png", "jpg", "jpeg", "gif"])
            .pick_file()
        else {
            return;
        };
        let Ok(bytes) = std::fs::read(&path) else {
            self.toast("画像を読み込めませんでした");
            return;
        };
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png")
            .to_lowercase();
        let mime = match ext.as_str() {
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            _ => "image/png",
        };
        let data_url = format!("data:{mime};base64,{}", crate::util::base64_encode(&bytes));
        if let Some(block) = self.doc.blocks.get_mut(block_index) {
            block.image = data_url;
            block.image_name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            block.width_cm = if block.width_cm > 0.0 {
                block.width_cm
            } else {
                15.0
            };
            crate::ui::textures::invalidate(&block.id);
        }
        self.request_preview();
    }

    pub fn toast(&mut self, msg: &str) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);
        self.toast = Some((msg.to_string(), now + 3.0));
    }

    pub fn open_dialog(&mut self, kind: crate::ui::dialogs::DialogKind) {
        self.dialog.kind = kind;
        self.dialog.open = true;
        self.dialog.path = match kind {
            crate::ui::dialogs::DialogKind::SaveDoc => self
                .path
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| "report.report.json".into()),
            crate::ui::dialogs::DialogKind::ExportDocx => {
                format!("{}.docx", sanitize(&self.doc.title))
            }
            crate::ui::dialogs::DialogKind::ExportPdf => {
                format!("{}.pdf", sanitize(&self.doc.title))
            }
            crate::ui::dialogs::DialogKind::OpenDoc => String::new(),
        };
    }

    pub fn confirm_dialog(&mut self) {
        let path = PathBuf::from(self.dialog.path.trim());
        if path.as_os_str().is_empty() {
            return;
        }
        let result: anyhow::Result<()> = match self.dialog.kind {
            crate::ui::dialogs::DialogKind::SaveDoc => self.save(&path),
            crate::ui::dialogs::DialogKind::ExportDocx => self.export_docx(&path),
            crate::ui::dialogs::DialogKind::ExportPdf => self.export_pdf(&path),
            crate::ui::dialogs::DialogKind::OpenDoc => self.open(&path),
        };
        match result {
            Ok(()) => {
                self.dialog.open = false;
                self.toast(&format!("完了: {}", path.display()));
            }
            Err(err) => self.toast(&format!("失敗: {err}")),
        }
    }

    fn save(&mut self, path: &PathBuf) -> anyhow::Result<()> {
        let json = serde_json::to_string_pretty(&self.doc)?;
        std::fs::write(path, json)?;
        self.path = Some(path.clone());
        self.dirty = false;
        Ok(())
    }

    fn open(&mut self, path: &PathBuf) -> anyhow::Result<()> {
        let bytes = std::fs::read(path)?;
        if path.extension().and_then(|e| e.to_str()) == Some("docx") {
            self.doc = crate::docx::import::import(&bytes)?;
            self.path = None;
        } else {
            self.doc = serde_json::from_slice(&bytes)?;
            self.path = Some(path.clone());
        }
        self.selected = None;
        self.request_preview();
        Ok(())
    }

    fn export_docx(&mut self, path: &PathBuf) -> anyhow::Result<()> {
        let data = docx::export(&self.doc)?;
        std::fs::write(path, data)?;
        Ok(())
    }

    fn export_pdf(&mut self, path: &PathBuf) -> anyhow::Result<()> {
        let typed = typst_out::build(&self.doc);
        let pdf = typst_out::compile::to_pdf(&typed)?;
        std::fs::write(path, pdf)?;
        Ok(())
    }
}

fn sanitize(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if "/\\:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    if cleaned.trim().is_empty() {
        "report".into()
    } else {
        cleaned.trim().to_string()
    }
}

/// Parses `$tex$` inside plain text into math runs.
pub fn runs_from_markup(text: &str) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('$') {
        if start > 0 {
            runs.push(Run {
                text: rest[..start].to_string(),
                ..Default::default()
            });
        }
        let after = &rest[start + 1..];
        if let Some(end) = after.find('$') {
            runs.push(Run {
                math: after[..end].to_string(),
                ..Default::default()
            });
            rest = &after[end + 1..];
        } else {
            runs.push(Run {
                text: rest[start..].to_string(),
                ..Default::default()
            });
            rest = "";
        }
    }
    if !rest.is_empty() {
        runs.push(Run {
            text: rest.to_string(),
            ..Default::default()
        });
    }
    runs
}

pub fn runs_from_plain(text: &str) -> Vec<Run> {
    if text.is_empty() {
        Vec::new()
    } else {
        vec![Run {
            text: text.to_string(),
            ..Default::default()
        }]
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            self.open_dialog(crate::ui::dialogs::DialogKind::SaveDoc);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
            self.doc = Doc::new_report();
            self.path = None;
            self.selected = None;
            self.request_preview();
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
            self.open_dialog(crate::ui::dialogs::DialogKind::OpenDoc);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::E)) {
            self.open_dialog(crate::ui::dialogs::DialogKind::ExportDocx);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::P)) {
            self.open_dialog(crate::ui::dialogs::DialogKind::ExportPdf);
        }

        // Dropping image files adds figure blocks.
        let dropped: Vec<egui::DroppedFile> = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            if let Some(path) = file.path {
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif") {
                    self.add_figure_from_path(&path);
                } else if ext == "docx" {
                    if let Ok(bytes) = std::fs::read(&path)
                        && let Ok(doc) = crate::docx::import::import(&bytes)
                    {
                        self.doc = doc;
                        self.selected = None;
                        self.request_preview();
                        self.toast("docx を取り込みました");
                    }
                } else if ext == "json"
                    && let Ok(bytes) = std::fs::read(&path)
                    && let Ok(doc) = serde_json::from_slice::<Doc>(&bytes)
                {
                    self.doc = doc;
                    self.path = Some(path.clone());
                    self.selected = None;
                    self.request_preview();
                }
            }
        }

        if self.preview_dirty {
            // Debounce: wait until the user pauses typing.
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }

        egui::TopBottomPanel::top("topbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Report Editor").strong());
                ui.separator();
                ui.label(RichText::new(&self.doc.title).small().color(Color32::GRAY));
                if self.dirty {
                    ui.label(RichText::new("•").color(Color32::from_rgb(220, 130, 60)));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("PDF").clicked() {
                        self.open_dialog(crate::ui::dialogs::DialogKind::ExportPdf);
                    }
                    if ui.button("docx").clicked() {
                        self.open_dialog(crate::ui::dialogs::DialogKind::ExportDocx);
                    }
                    if ui.button("保存").clicked() {
                        self.open_dialog(crate::ui::dialogs::DialogKind::SaveDoc);
                    }
                    if ui.button("開く").clicked() {
                        self.open_dialog(crate::ui::dialogs::DialogKind::OpenDoc);
                    }
                    if ui.button("新規").clicked() {
                        self.doc = Doc::new_report();
                        self.path = None;
                        self.selected = None;
                        self.request_preview();
                    }
                });
            });
        });

        egui::SidePanel::left("sidebar")
            .resizable(true)
            .default_width(230.0)
            .show(ctx, |ui| {
                crate::ui::panels::sidebar(self, ui);
            });

        egui::SidePanel::right("preview")
            .resizable(true)
            .default_width(420.0)
            .show(ctx, |ui| {
                crate::ui::panels::inspector(self, ui);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let mut title = self.doc.title.clone();
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut title)
                                .font(egui::FontId::proportional(22.0))
                                .hint_text("タイトル")
                                .desired_width(ui.available_width() - 60.0),
                        )
                        .changed()
                    {
                        self.doc.title = title;
                        self.request_preview();
                    }
                });
                let mut subtitle = self.doc.subtitle.clone();
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut subtitle)
                            .font(egui::FontId::proportional(16.0))
                            .hint_text("サブタイトル（任意）"),
                    )
                    .changed()
                {
                    self.doc.subtitle = subtitle;
                    self.request_preview();
                }
                ui.add_space(8.0);
                crate::ui::editor::block_list(self, ui);
                ui.add_space(40.0);
            });
        });

        crate::ui::math_popover::math_editor(self, ctx);
        crate::ui::dialogs::dialog(self, ctx);

        // Debounced preview rebuild: wait 300ms after the last edit.
        // Dropping image files adds figure blocks.
        let dropped: Vec<egui::DroppedFile> = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            if let Some(path) = file.path {
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif") {
                    self.add_figure_from_path(&path);
                } else if ext == "docx" {
                    if let Ok(bytes) = std::fs::read(&path)
                        && let Ok(doc) = crate::docx::import::import(&bytes)
                    {
                        self.doc = doc;
                        self.selected = None;
                        self.request_preview();
                        self.toast("docx を取り込みました");
                    }
                } else if ext == "json"
                    && let Ok(bytes) = std::fs::read(&path)
                    && let Ok(doc) = serde_json::from_slice::<Doc>(&bytes)
                {
                    self.doc = doc;
                    self.path = Some(path.clone());
                    self.selected = None;
                    self.request_preview();
                }
            }
        }

        if self.preview_dirty {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            if now.saturating_sub(self.last_edit_ms) > 300 {
                self.rebuild_preview(ctx);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(320));
            }
        }

        if let Some((msg, until)) = self.toast.clone() {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            if now < until {
                egui::Area::new("toast".into())
                    .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-16.0, -16.0))
                    .show(ctx, |ui| {
                        egui::Frame::window(ui.style()).show(ui, |ui| {
                            ui.label(msg);
                        });
                    });
                ctx.request_repaint_after(std::time::Duration::from_millis(500));
            }
        }
    }
}
