use eframe::egui;
use egui::{Color32, RichText, Vec2};

use crate::app::App;
use crate::model::{BlockType, Labels};

pub fn sidebar(app: &mut App, ui: &mut egui::Ui) {
    ui.add_space(4.0);
    ui.label(RichText::new("アウトライン").small().strong());
    ui.separator();
    let labels = Labels::compute(&app.doc);
    egui::ScrollArea::vertical()
        .id_salt("outline")
        .max_height(220.0)
        .show(ui, |ui| {
            for block in &app.doc.blocks {
                match block.kind {
                    BlockType::H1 | BlockType::H2 | BlockType::Figure | BlockType::Table => {
                        let label = labels.get(&block.id);
                        let text = match block.kind {
                            BlockType::H1 | BlockType::H2 => block.plain(),
                            _ => {
                                if block.caption.is_empty() {
                                    label.clone()
                                } else {
                                    block.caption.clone()
                                }
                            }
                        };
                        let prefix = if matches!(block.kind, BlockType::H1 | BlockType::H2) {
                            format!("{label} ")
                        } else {
                            "▣ ".to_string()
                        };
                        let indent = if block.kind == BlockType::H2 {
                            12.0
                        } else {
                            0.0
                        };
                        ui.horizontal(|ui| {
                            ui.add_space(indent);
                            let resp = ui.add(
                                egui::Label::new(format!("{prefix}{text}"))
                                    .truncate()
                                    .sense(egui::Sense::click()),
                            );
                            if resp.clicked() {
                                app.selected = Some(block.id.clone());
                                app.scroll_to_selected = true;
                            }
                        });
                    }
                    _ => {}
                }
            }
        });

    ui.add_space(8.0);
    ui.label(RichText::new("追加").small().strong());
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        for (label, kind) in [
            ("章", BlockType::H1),
            ("小章", BlockType::H2),
            ("本文", BlockType::P),
            ("番号付き", BlockType::List),
            ("箇条書き", BlockType::Bullet),
            ("数式", BlockType::Equation),
            ("図", BlockType::Figure),
            ("表", BlockType::Table),
            ("改ページ", BlockType::Pagebreak),
            ("空行", BlockType::Blank),
        ] {
            if ui.button(label).clicked() {
                app.add_block(kind);
            }
        }
    });

    ui.add_space(8.0);
    ui.label(RichText::new("書式（選択範囲）").small().strong());
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        if ui.button("B").clicked() {
            app.toggle_format(crate::app::Format::Bold);
        }
        if ui.button("I").clicked() {
            app.toggle_format(crate::app::Format::Italic);
        }
        if ui.button("x₂").clicked() {
            app.toggle_format(crate::app::Format::Sub);
        }
        if ui.button("x²").clicked() {
            app.toggle_format(crate::app::Format::Sup);
        }
        if ui.button("$ 数式化").clicked() {
            app.format_selection_as_math();
        }
    });

    ui.add_space(8.0);
    ui.label(RichText::new("表紙").small().strong());
    ui.separator();
    egui::Grid::new("meta")
        .num_columns(2)
        .spacing([6.0, 4.0])
        .show(ui, |ui| {
            meta_row(ui, "実験日", &mut app.doc.meta.experiment_date);
            ui.end_row();
            meta_row(ui, "提出日", &mut app.doc.meta.submit_date);
            ui.end_row();
            meta_row(ui, "氏名", &mut app.doc.meta.name);
            ui.end_row();
            meta_row(ui, "学籍番号", &mut app.doc.meta.student_id);
            ui.end_row();
        });
}

fn meta_row(ui: &mut egui::Ui, label: &str, value: &mut String) {
    ui.label(RichText::new(label).small());
    if ui.text_edit_singleline(value).changed() {
        // caller detects changes via app doc diff markers
    }
}

pub fn inspector(app: &mut App, ui: &mut egui::Ui) {
    ui.add_space(4.0);
    ui.label(RichText::new("プレビュー").small().strong());
    ui.separator();

    if let Some(err) = &app.preview_error {
        ui.colored_label(Color32::from_rgb(200, 70, 60), err);
        return;
    }

    let Some(page) = app.page_textures.get(app.preview_page).cloned() else {
        ui.label("レンダリング中…");
        return;
    };
    let size = page.size_vec2();
    egui::ScrollArea::both().id_salt("preview").show(ui, |ui| {
        let available = ui.available_width();
        let aspect = size.y / size.x;
        let width = available.min(size.x);
        let height = width * aspect;
        ui.add(
            egui::Image::from_texture(egui::load::SizedTexture::from_handle(&page))
                .fit_to_exact_size(Vec2::new(width, height)),
        );
    });

    ui.horizontal(|ui| {
        if ui.button("◀").clicked() && app.preview_page > 0 {
            app.preview_page -= 1;
        }
        ui.label(format!(
            "{} / {}",
            app.preview_page + 1,
            app.page_textures.len().max(1)
        ));
        if ui.button("▶").clicked() && app.preview_page + 1 < app.page_textures.len() {
            app.preview_page += 1;
        }
    });
}
