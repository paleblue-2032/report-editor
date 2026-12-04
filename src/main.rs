#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

use report_editor::app;
use report_editor::cli;

fn main() -> eframe::Result<()> {
    // Headless mode for tests / batch conversion:
    //   report-editor --convert in.docx out.pdf out.docx
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 5 && args[1] == "--convert" {
        match cli::convert_docx(
            std::path::Path::new(&args[2]),
            std::path::Path::new(&args[3]),
            std::path::Path::new(&args[4]),
        ) {
            Ok(()) => println!("converted"),
            Err(err) => {
                eprintln!("error: {err:#}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    if args.len() >= 4 && args[1] == "--pdf" {
        if let Err(err) = cli::export_pdf_json(
            std::path::Path::new(&args[2]),
            std::path::Path::new(&args[3]),
        ) {
            eprintln!("error: {err:#}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if args.len() >= 4 && args[1] == "--docx" {
        if let Err(err) = cli::export_docx_json(
            std::path::Path::new(&args[2]),
            std::path::Path::new(&args[3]),
        ) {
            eprintln!("error: {err:#}");
            std::process::exit(1);
        }
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([900.0, 600.0])
            .with_title("Report Editor"),
        ..Default::default()
    };
    eframe::run_native(
        "report-editor",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
