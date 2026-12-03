//! Texture cache for figure thumbnails. Uses a process-wide egui context so
//! images can be created without threading the app context everywhere.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use eframe::egui;

static CACHE: OnceLock<Mutex<HashMap<String, egui::TextureHandle>>> = OnceLock::new();
static CTX: OnceLock<egui::Context> = OnceLock::new();

pub fn set_context(ctx: &egui::Context) {
    let _ = CTX.set(ctx.clone());
}

pub fn figure_texture(id: &str, data_url: &str) -> Option<egui::TextureHandle> {
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(map) = cache.lock() {
        if let Some(tex) = map.get(id) {
            return Some(tex.clone());
        }
    }
    let ctx = CTX.get()?;
    let bytes = crate::util::base64_decode(data_url.split(',').nth(1)?)?;
    let image = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    let handle = ctx.load_texture(id.to_string(), color, egui::TextureOptions::LINEAR);
    if let Ok(mut map) = cache.lock() {
        map.insert(id.to_string(), handle.clone());
    }
    Some(handle)
}

pub fn invalidate(id: &str) {
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut map) = cache.lock() {
        map.remove(id);
    }
}

pub fn load_texture(name: &str, image: egui::ColorImage) -> egui::TextureHandle {
    if let Some(ctx) = CTX.get() {
        ctx.load_texture(name.to_string(), image, egui::TextureOptions::LINEAR)
    } else {
        egui::Context::default().load_texture(name.to_string(), image, egui::TextureOptions::LINEAR)
    }
}
