//! Line icons on a 24-point square, from Lucide (ISC license) and drawn here as SVG paths.

use rune::{Color, El, LineCap, LineJoin, Shape, StrokeStyle, canvas};

use crate::data::Icon;

const GITHUB: &str = "M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.4 5.4 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65-.17.6-.22 1.23-.15 1.85v4M9 18c-4.51 2-5-2-7-2";
const LINKEDIN: &str = "M16 8a6 6 0 0 1 6 6v7h-4v-7a2 2 0 0 0-4 0v7h-4v-7a6 6 0 0 1 6-6zM2 9h4v12H2zM2 4a2 2 0 1 0 4 0a2 2 0 1 0-4 0z";
const EMAIL: &str = "M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM22 7l-9 5.7a2 2 0 0 1-2 0L2 7";
const LINK: &str = "M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7";
pub const LANGUAGE: &str = "M5 8l6 6M4 14l6-6 2-3M2 5h12M7 2h1M22 22l-5-10-5 10M14 18h6";
pub const SUN: &str = "M8 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0zM12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4";
pub const MOON: &str = "M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9z";

pub fn icon(d: &str, size: f32, color: Color) -> El {
    let style = StrokeStyle::new().with_cap(LineCap::Round).with_join(LineJoin::Round);
    canvas(Shape::new().view_box(24.0, 24.0).stroke_svg_styled(d, 2.0, &style, color)).size(size, size).a11y_hidden()
}

pub fn social(kind: Icon) -> &'static str {
    match kind {
        Icon::GitHub => GITHUB,
        Icon::LinkedIn => LINKEDIN,
        Icon::Email => EMAIL,
        Icon::Link => LINK,
    }
}
