//! SVG-backed icons avoid FemtoVG's small filled-Path contour artifacts.

use std::{cell::RefCell, collections::HashMap};

use slint::{ComponentHandle, Image};

use crate::{AppWindow, Icons};

const MAX_PATH_BYTES: usize = 64 * 1024;
const MAX_CACHED_ICONS: usize = 128;

pub fn install(ui: &AppWindow) {
    let cache = RefCell::new(HashMap::<String, Image>::new());
    ui.global::<Icons>().on_render_svg(move |commands| {
        if commands.is_empty() || commands.len() > MAX_PATH_BYTES {
            return Image::default();
        }
        let mut cache = cache.borrow_mut();
        if let Some(image) = cache.get(commands.as_str()) {
            return image.clone();
        }
        let escaped = commands.replace('&', "&amp;").replace('"', "&quot;")
            .replace('<', "&lt;").replace('>', "&gt;");
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path fill="white" d="{escaped}"/></svg>"#
        );
        let image = match Image::load_from_svg_data(svg.as_bytes()) {
            Ok(image) => image,
            Err(error) => {
                eprintln!("[Icons] SVG loading failed: {error}");
                Image::default()
            }
        };
        if cache.len() >= MAX_CACHED_ICONS {
            cache.clear();
        }
        cache.insert(commands.to_string(), image.clone());
        image
    });
}
