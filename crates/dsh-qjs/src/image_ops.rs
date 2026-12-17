//! `createImageBitmap` + `OffscreenCanvas(…).convertToBlob` for the harness's worker sharp shim
//! (the engine's canvas-based sharp shim): decode, resize (drawImage to a smaller canvas), encode png/jpeg/webp.
use image::{DynamicImage, ImageFormat, imageops::FilterType};
use std::collections::HashMap;
use std::io::Cursor;

#[derive(Default)]
pub struct Images { next: u32, live: HashMap<u32, DynamicImage> }

impl Images {
    pub fn decode(&mut self, bytes: &[u8]) -> Result<(u32, u32, u32), String> {
        let img = image::load_from_memory(bytes).map_err(|e| format!("createImageBitmap: {e}"))?;
        self.next += 1;
        let (w, h) = (img.width(), img.height());
        self.live.insert(self.next, img);
        Ok((self.next, w, h))
    }
    pub fn free(&mut self, id: u32) { self.live.remove(&id); }

    /// Draw bitmap `id` scaled to w×h and encode as `mime` (quality 0..1 for jpeg). Returns (bytes, actual mime).
    pub fn render(&self, id: Option<u32>, w: u32, h: u32, mime: &str, quality: f64) -> Result<(Vec<u8>, &'static str), String> {
        let img = match id.and_then(|i| self.live.get(&i)) {
            Some(src) if src.width() == w && src.height() == h => src.clone(),
            Some(src) => src.resize_exact(w.max(1), h.max(1), FilterType::Lanczos3),
            None => DynamicImage::new_rgba8(w.max(1), h.max(1)),
        };
        let mut out = Cursor::new(Vec::new());
        let t = match mime {
            "image/jpeg" => {
                let q = (quality.clamp(0.0, 1.0) * 100.0).round() as u8;
                let rgb = DynamicImage::ImageRgb8(img.to_rgb8());
                rgb.write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, q.max(1))).map_err(|e| e.to_string())?;
                "image/jpeg"
            }
            // image-webp encodes lossless only; still a valid image/webp.
            "image/webp" => { DynamicImage::ImageRgba8(img.to_rgba8()).write_to(&mut out, ImageFormat::WebP).map_err(|e| e.to_string())?; "image/webp" }
            _ => { img.write_to(&mut out, ImageFormat::Png).map_err(|e| e.to_string())?; "image/png" }
        };
        Ok((out.into_inner(), t))
    }
}
