//! Brand artwork is intentionally absent from Files. Font assets remain for the speed-test card.

use std::sync::Arc;
use gpui_kit::RenderImage;

/// Transparent placeholder keeps existing layout callers source-compatible without drawing a logo.
pub const WORDMARK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 357 100"></svg>"#;
/// Transparent placeholder for compact logo slots.
pub const SMALL_LOGO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"></svg>"#;
pub const WORDMARK_INK: &str = "#f2f0ec";

/// Fonts retained for the speed-test card; they are not product logos.
pub static FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/BricolageGrotesque96pt-SemiBold.otf"),
    include_bytes!("../assets/fonts/BricolageGrotesque-Regular.otf"),
    include_bytes!("../assets/fonts/Doto-Black.ttf"),
];

pub fn wordmark_aspect() -> f32 { 3.57 }

pub fn wordmark_nested(x: f32, y: f32, height: f32, _ink: &str) -> String {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{height}\" viewBox=\"0 0 357 100\"></svg>", height * 3.57)
}

fn render_svg_image(svg: &str, height_px: u32) -> Option<Arc<RenderImage>> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_data(svg.as_bytes(), &usvg::Options::default()).ok()?;
    let size = tree.size();
    let scale = height_px.max(1) as f32 / size.height();
    let width = (size.width() * scale).ceil() as u32;
    let mut pix = tiny_skia::Pixmap::new(width.max(1), height_px.max(1))?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pix.as_mut());
    let mut data = pix.take();
    for px in data.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a > 0 && a < 255 {
            for c in &mut px[..3] { *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8; }
        }
        px.swap(0, 2);
    }
    let buf = image::RgbaImage::from_raw(width.max(1), height_px.max(1), data)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buf)])))
}

/// Transparent image retained only for compatibility with existing UI layout callers.
pub fn wordmark_image(height_px: u32, _ink: &str) -> Option<Arc<RenderImage>> {
    render_svg_image(WORDMARK, height_px)
}

/// Transparent image retained only for compatibility with existing UI layout callers.
pub fn small_logo_image(height_px: u32) -> Option<Arc<RenderImage>> {
    render_svg_image(SMALL_LOGO, height_px)
}

#[cfg(test)]
mod tests {
    #[test]
    fn brand_images_are_transparent() {
        let wordmark = super::wordmark_image(40, "#000000").expect("transparent wordmark");
        let small = super::small_logo_image(40).expect("transparent mark");
        assert_eq!(wordmark.size(0).height.0, 40);
        assert_eq!(small.size(0).height.0, 40);
    }

    #[test]
    fn the_fonts_are_there() {
        for f in super::FONTS {
            assert!(f.len() > 10_000 && (f.starts_with(b"OTTO") || f.starts_with(&[0, 1, 0, 0])));
        }
    }
}
