use eframe::egui;

use crate::app::App;

pub struct DialogState {
    pub open: bool,
    pub kind: DialogKind,
    pub path: String,
}

#[derive(Clone, Copy, PartialEq)]
pub enum DialogKind {
    SaveDoc,
    ExportDocx,
    ExportPdf,
    OpenDoc,
}

impl DialogState {
    pub fn new() -> Self {
        Self {
            open: false,
            kind: DialogKind::SaveDoc,
            path: String::new(),
        }
    }
}

impl Default for DialogState {
    fn default() -> Self {
        Self::new()
    }
}

pub fn dialog(app: &mut App, ctx: &egui::Context) {
    if !app.dialog.open {
        return;
    }
    let mut open = true;
    let mut cancel_clicked = false;
    let mut confirm = false;
    let mut browse = false;
    let title = match app.dialog.kind {
        DialogKind::SaveDoc => "レポートを保存",
        DialogKind::ExportDocx => "docx に書き出し",
        DialogKind::ExportPdf => "PDF に書き出し",
        DialogKind::OpenDoc => "レポートを開く",
    };
    egui::Window::new(title)
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(480.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.dialog.path)
                        .desired_width(360.0)
                        .hint_text("保存先 / 読み込み元のパス"),
                );
                if ui.button("参照…").clicked() {
                    browse = true;
                }
            });
            ui.add_space(6.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("OK").clicked() {
                    confirm = true;
                }
                if ui.button("キャンセル").clicked() {
                    cancel_clicked = true;
                }
            });
        });

    if browse {
        let dialog = rfd::FileDialog::new();
        let result = match app.dialog.kind {
            DialogKind::SaveDoc => dialog
                .add_filter("レポート", &["report.json", "json"])
                .set_file_name("report.report.json")
                .save_file(),
            DialogKind::ExportDocx => dialog
                .add_filter("Word 文書", &["docx"])
                .set_file_name("report.docx")
                .save_file(),
            DialogKind::ExportPdf => dialog
                .add_filter("PDF", &["pdf"])
                .set_file_name("report.pdf")
                .save_file(),
            DialogKind::OpenDoc => dialog
                .add_filter("レポート / Word", &["json", "docx"])
                .pick_file(),
        };
        if let Some(path) = result {
            app.dialog.path = path.to_string_lossy().to_string();
        }
    }

    if confirm {
        app.confirm_dialog();
    }
    if !open || cancel_clicked {
        app.dialog.open = false;
    }
}
