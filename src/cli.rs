//! Headless helpers used by tests and debugging: import a docx, then export
//! PDF and docx through the exact same code paths as the GUI.

use std::path::Path;

use anyhow::Result;

use crate::docx;
use crate::typst_out;

pub fn convert_docx(input: &Path, out_pdf: &Path, out_docx: &Path) -> Result<()> {
    let data = std::fs::read(input)?;
    let doc = docx::import::import(&data)?;
    let typed = typst_out::build(&doc);
    let pdf = typst_out::compile::to_pdf(&typed)?;
    std::fs::write(out_pdf, pdf)?;
    let docx_bytes = docx::export(&doc)?;
    std::fs::write(out_docx, docx_bytes)?;
    Ok(())
}

pub fn export_pdf_json(input: &Path, out_pdf: &Path) -> Result<()> {
    let data = std::fs::read(input)?;
    let doc: crate::model::Doc = serde_json::from_slice(&data)?;
    let typed = typst_out::build(&doc);
    let pdf = typst_out::compile::to_pdf(&typed)?;
    std::fs::write(out_pdf, pdf)?;
    Ok(())
}

pub fn export_docx_json(input: &Path, out_docx: &Path) -> Result<()> {
    let data = std::fs::read(input)?;
    let doc: crate::model::Doc = serde_json::from_slice(&data)?;
    let bytes = docx::export(&doc)?;
    std::fs::write(out_docx, bytes)?;
    Ok(())
}
