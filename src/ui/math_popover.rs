use eframe::egui;
use egui::{Color32, RichText};

use crate::app::App;

const PALETTE: &[(&str, &str)] = &[
    (r"\frac{a}{b}", "a/b"),
    (r"\sqrt{x}", "√"),
    (r"\sqrt[n]{x}", "ⁿ√"),
    ("x^{2}", "x²"),
    ("x_{i}", "xᵢ"),
    ("x_{i}^{2}", "xᵢ²"),
    (r"\sum_{i=0}^{n}", "∑"),
    (r"\int_{a}^{b}", "∫"),
    (r"\lim_{x \to 0}", "lim"),
    (r"\left( x \right)", "( )"),
    (r"\alpha", "α"),
    (r"\beta", "β"),
    (r"\gamma", "γ"),
    (r"\theta", "θ"),
    (r"\lambda", "λ"),
    (r"\mu", "μ"),
    (r"\pi", "π"),
    (r"\sigma", "σ"),
    (r"\tau", "τ"),
    (r"\phi", "φ"),
    (r"\omega", "ω"),
    (r"\Omega", "Ω"),
    (r"\Delta", "Δ"),
    (r"\infty", "∞"),
    (r"\cdot", "⋅"),
    (r"\times", "×"),
    (r"\pm", "±"),
    (r"\le", "≤"),
    (r"\ge", "≥"),
    (r"\ne", "≠"),
    (r"\approx", "≈"),
    (r"\to", "→"),
    (r"\partial", "∂"),
];

pub fn math_editor(app: &mut App, ctx: &egui::Context) {
    if app.math_editor.is_none() {
        return;
    }
    let mut open = true;
    let mut apply = false;
    let mut cancel = false;
    let mut insert: Option<&str> = None;
    let mut tex = app.math_tex.clone();

    egui::Window::new("数式")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(420.0)
        .show(ctx, |ui| {
            ui.label(
                RichText::new("TeX 風に入力（\\frac{}{}, x^{2}, \\sqrt{} ...）")
                    .small()
                    .weak(),
            );
            let resp = ui.add(
                egui::TextEdit::multiline(&mut tex)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY)
                    .font(egui::TextStyle::Monospace),
            );
            if resp.changed() {
                app.math_tex = tex.clone();
                app.rebuild_math_preview();
            }
            resp.request_focus();

            ui.add_space(6.0);
            frame_preview(ui, app);

            ui.add_space(6.0);
            ui.label(RichText::new("パレット").small().weak());
            egui::Grid::new("palette")
                .num_columns(8)
                .spacing([4.0, 4.0])
                .show(ui, |ui| {
                    for (i, (src, label)) in PALETTE.iter().enumerate() {
                        if ui.small_button(*label).clicked() {
                            insert = Some(src);
                        }
                        if (i + 1) % 8 == 0 {
                            ui.end_row();
                        }
                    }
                });

            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("適用").clicked() {
                    apply = true;
                }
                if ui.button("キャンセル").clicked() {
                    cancel = true;
                }
            });
        });

    if let Some(src) = insert {
        app.math_tex.push_str(src);
        app.rebuild_math_preview();
    }
    if apply {
        app.apply_math_editor();
    }
    if cancel || !open {
        app.math_editor = None;
    }
}

fn frame_preview(ui: &mut egui::Ui, app: &App) {
    let frame = egui::Frame::new()
        .inner_margin(8.0)
        .corner_radius(6.0)
        .fill(ui.visuals().faint_bg_color);
    frame.show(ui, |ui| {
        ui.set_min_height(56.0);
        ui.vertical_centered(|ui| {
            if let Some(tex) = &app.math_preview_tex {
                ui.add(
                    egui::Image::from_texture(egui::load::SizedTexture::from_handle(tex))
                        .max_size(egui::vec2(340.0, 64.0)),
                );
            } else {
                ui.colored_label(Color32::GRAY, "プレビュー");
            }
        });
    });
}
