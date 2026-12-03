//! Core of report-editor: document model, Typst-based layout, docx import/export.
//! The GUI on top lives in `main.rs`.

pub mod app;
pub mod cli;
pub mod docx;
pub mod model;
pub mod typst_out;
pub mod ui;
pub mod util;
