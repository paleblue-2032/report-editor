use eframe::egui;
use egui::{Color32, RichText};

use crate::app::{App, Format};
use crate::model::{BlockType, Labels};

#[derive(Default)]
pub struct Pending {
    pub preview: bool,
    pub pick_image: Option<usize>,
    pub open_math: Option<(usize, Option<usize>)>,
    pub format: Option<Format>,
}

pub fn block_list(app: &mut App, ui: &mut egui::Ui) {
    let labels = Labels::compute(&app.doc);
    let mut move_up: Option<usize> = None;
    let mut move_down: Option<usize> = None;
    let mut delete: Option<usize> = None;
    let mut pending = Pending::default();
    let selected = app.selected.clone();

    egui::ScrollArea::vertical()
        .id_salt("blocks")
        .show(ui, |ui| {
            for (idx, block) in app.doc.blocks.iter_mut().enumerate() {
                let id = block.id.clone();
                let is_selected = selected.as_deref() == Some(id.as_str());
                let mut frame = egui::Frame::new()
                    .inner_margin(10.0)
                    .corner_radius(8.0)
                    .fill(ui.visuals().extreme_bg_color);
                if is_selected {
                    frame =
                        frame.stroke(egui::Stroke::new(2.0_f32, ui.visuals().selection.bg_fill));
                }
                let response = frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let kind = match block.kind {
                            BlockType::H1 => "章",
                            BlockType::H2 => "小章",
                            BlockType::P => "本文",
                            BlockType::List => "番号付き",
                            BlockType::Bullet => "箇条書き",
                            BlockType::Figure => "図",
                            BlockType::Table => "表",
                            BlockType::Equation => "数式",
                            BlockType::Pagebreak => "改ページ",
                            BlockType::Blank => "空行",
                        };
                        ui.label(RichText::new(kind).small().color(Color32::GRAY));
                        let label = labels.get(&block.id);
                        if !label.is_empty() {
                            ui.label(
                                RichText::new(label)
                                    .small()
                                    .color(ui.visuals().hyperlink_color),
                            );
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("✕").clicked() {
                                delete = Some(idx);
                            }
                            if ui.small_button("↓").clicked() {
                                move_down = Some(idx);
                            }
                            if ui.small_button("↑").clicked() {
                                move_up = Some(idx);
                            }
                        });
                    });

                    match block.kind {
                        BlockType::H1 | BlockType::H2 => {
                            let size = if block.kind == BlockType::H2 {
                                15.0
                            } else {
                                19.0
                            };
                            let mut text = block.plain();
                            let changed = ui
                                .add(
                                    egui::TextEdit::multiline(&mut text)
                                        .desired_rows(1)
                                        .font(egui::FontId::proportional(size))
                                        .hint_text("見出し"),
                                )
                                .changed();
                            if changed {
                                block.content = crate::app::runs_from_plain(&text);
                            }
                        }
                        BlockType::P | BlockType::List | BlockType::Bullet => {
                            // Inline editing only needs the block; app mutations are
                            // queued and applied after the loop.
                            rich_editor(ui, block, &mut pending, idx);
                        }
                        BlockType::Equation => {
                            equation_editor(ui, block, &mut pending);
                        }
                        BlockType::Figure => {
                            figure_editor(ui, idx, block, &mut pending);
                        }
                        BlockType::Table => {
                            table_editor(ui, idx, block, &mut pending);
                        }
                        BlockType::Pagebreak => {
                            ui.label(RichText::new("―― 改ページ ――").weak());
                        }
                        BlockType::Blank => {
                            ui.label(RichText::new("―― 空行 ――").weak());
                        }
                    }
                });

                if response.response.interact(egui::Sense::click()).clicked() {
                    app.selected = Some(id.clone());
                }
                if app.scroll_to_selected && is_selected {
                    response.response.scroll_to_me(Some(egui::Align::Center));
                    app.scroll_to_selected = false;
                }
                ui.add_space(6.0);
            }
        });

    if let Some(idx) = move_up {
        app.move_block(idx, -1);
    }
    if let Some(idx) = move_down {
        app.move_block(idx, 1);
    }
    if let Some(idx) = delete {
        app.delete_block(idx);
    }
    if let Some(idx) = pending.pick_image {
        app.pick_image(idx);
    }
    if let Some((idx, run)) = pending.open_math {
        app.open_math_editor(idx, run);
    }
    if let Some(fmt) = pending.format {
        if let Some(sel) = &selected {
            app.selected = Some(sel.clone());
        }
        app.toggle_format(fmt);
    }
    if pending.preview {
        app.request_preview();
    }
}

fn rich_editor(
    ui: &mut egui::Ui,
    block: &mut crate::model::Block,
    pending: &mut Pending,
    idx: usize,
) {
    // Inline math runs get their own row of chips so they can be reopened.
    let math_runs: Vec<(usize, String)> = block
        .content
        .iter()
        .enumerate()
        .filter(|(_, r)| !r.math.is_empty())
        .map(|(i, r)| (i, r.math.clone()))
        .collect();
    if !math_runs.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("数式:").small().weak());
            for (run_index, tex) in math_runs {
                if ui
                    .small_button(format!("$ {} $", tex))
                    .on_hover_text("クリックで編集")
                    .clicked()
                {
                    pending.open_math = Some((idx, Some(run_index)));
                }
            }
        });
    }
    let mut plain = block.plain();
    let rows = if plain.len() > 80 { 3 } else { 1 };
    let response = ui.add(
        egui::TextEdit::multiline(&mut plain)
            .desired_rows(rows)
            .desired_width(f32::INFINITY)
            .hint_text("本文（$...$ で数式）"),
    );
    if response.changed() {
        block.content = crate::app::runs_from_markup(&plain);
        pending.preview = true;
    }
    ui.horizontal(|ui| {
        for fmt in [Format::Bold, Format::Italic, Format::Sub, Format::Sup] {
            let active = block.content.iter().any(|r| match fmt {
                Format::Bold => r.bold,
                Format::Italic => r.italic,
                Format::Sub => r.sub,
                Format::Sup => r.sup,
            });
            if ui.selectable_label(active, fmt.label()).clicked() {
                pending.format = Some(fmt);
            }
        }
        if ui.button("$ 数式を挿入").clicked() {
            pending.open_math = Some((idx, None));
        }
    });
}

fn equation_editor(ui: &mut egui::Ui, block: &mut crate::model::Block, pending: &mut Pending) {
    let mut tex = block.math_source();
    let response = ui.add(
        egui::TextEdit::multiline(&mut tex)
            .desired_rows(2)
            .desired_width(f32::INFINITY)
            .font(egui::TextStyle::Monospace)
            .hint_text("例: \\frac{E}{R}e^{-t/(RC)}"),
    );
    if response.changed() {
        block.content = vec![crate::model::Run {
            math: tex,
            ..Default::default()
        }];
        pending.preview = true;
    }
}

fn figure_editor(
    ui: &mut egui::Ui,
    idx: usize,
    block: &mut crate::model::Block,
    pending: &mut Pending,
) {
    let thumb = crate::ui::textures::figure_texture(&block.id, &block.image);
    ui.horizontal(|ui| {
        if let Some(tex) = thumb {
            ui.add(
                egui::Image::from_texture(egui::load::SizedTexture::from_handle(&tex))
                    .max_size(egui::vec2(120.0, 90.0)),
            );
        }
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                if ui.button("画像を選択").clicked() {
                    pending.pick_image = Some(idx);
                }
                ui.label(RichText::new(block.image_name.clone()).small().weak());
            });
            let mut width = block.width_cm;
            if ui
                .add(
                    egui::Slider::new(&mut width, 2.0..=17.0)
                        .suffix(" cm")
                        .text("幅"),
                )
                .changed()
            {
                block.width_cm = width;
                pending.preview = true;
            }
            if ui
                .add(
                    egui::TextEdit::singleline(&mut block.caption)
                        .hint_text("キャプション")
                        .desired_width(f32::INFINITY),
                )
                .changed()
            {
                pending.preview = true;
            }
            if ui
                .add(
                    egui::TextEdit::singleline(&mut block.label)
                        .hint_text("ラベル（空欄で自動: 図N）")
                        .desired_width(f32::INFINITY),
                )
                .changed()
            {
                pending.preview = true;
            }
        });
    });
}

fn table_editor(
    ui: &mut egui::Ui,
    idx: usize,
    block: &mut crate::model::Block,
    pending: &mut Pending,
) {
    let mut rows = block.rows.len();
    let mut cols = block.rows.iter().map(|r| r.len()).max().unwrap_or(0);
    ui.horizontal(|ui| {
        ui.label("行");
        ui.add(egui::DragValue::new(&mut rows).range(1..=30));
        ui.label("列");
        ui.add(egui::DragValue::new(&mut cols).range(1..=10));
        if ui.button("サイズ変更").clicked() {
            // resize in place; the caller owns the block
            let mut next = vec![vec![Vec::new(); cols]; rows];
            for (r, row) in block.rows.iter().enumerate().take(rows) {
                for (c, cell) in row.iter().enumerate().take(cols) {
                    next[r][c] = cell.clone();
                }
            }
            block.rows = next;
            pending.preview = true;
        }
        ui.checkbox(&mut block.has_header, "1行目ヘッダー");
    });
    let mut changed = false;
    egui::Grid::new(format!("tbl{idx}"))
        .striped(true)
        .show(ui, |ui| {
            let row_count = block.rows.len();
            for r in 0..row_count {
                let col_count = block.rows[r].len();
                for c in 0..col_count {
                    let mut text = crate::model::plain(&block.rows[r][c]);
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut text)
                            .desired_width(90.0)
                            .hint_text(if block.has_header && r == 0 {
                                "ヘッダー"
                            } else {
                                ""
                            }),
                    );
                    if resp.changed() {
                        block.rows[r][c] = crate::app::runs_from_plain(&text);
                        changed = true;
                    }
                }
                ui.end_row();
            }
        });
    if changed {
        pending.preview = true;
    }
    if ui
        .add(
            egui::TextEdit::singleline(&mut block.caption)
                .hint_text("表のキャプション")
                .desired_width(f32::INFINITY),
        )
        .changed()
    {
        pending.preview = true;
    }
    let _ = idx;
}
