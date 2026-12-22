//! Colours, type sizes and spacing. Change the look here.

use rune::{Color, TextStyle};

/// The font family in `web/fonts`.
pub const FAMILY: &str = "Noto Sans SC";

fn rgb(hex: u32) -> Color {
    Color::srgb(hex)
}

pub fn ink() -> Color {
    rgb(0x35203B)
}
pub fn plum() -> Color {
    rgb(0x6B3F73)
}
pub fn rose() -> Color {
    rgb(0xE79A8B)
}
pub fn red() -> Color {
    rgb(0xC8452F)
}
pub fn sun() -> Color {
    rgb(0xF6B93B)
}
pub fn cream() -> Color {
    rgb(0xFBE6C2)
}
pub fn sky() -> Color {
    rgb(0xA9C4D6)
}
pub fn navy() -> Color {
    rgb(0x24304F)
}
pub fn white() -> Color {
    rgb(0xFFFFFF)
}

/// The colours that differ between light and dark. The page background and the glass of the bar
/// are repeated in `web/index.html`, which draws them before Rune starts.
#[derive(Clone, Copy)]
pub struct Theme {
    pub bg: Color,
    pub ink: Color,
    pub soft: Color,
    pub line: Color,
    pub glass: Color,
    pub edge: Color,
    pub hover: Color,
    /// Strength of the background glow.
    pub glow: f32,
}

pub fn theme(dark: bool) -> Theme {
    if dark {
        Theme {
            bg: rgb(0x1C1520),
            ink: rgb(0xF6EEF8),
            soft: rgb(0xBDACC4),
            line: rgb(0x46364D),
            glass: rgb(0x241929).alpha(0.66),
            edge: white().alpha(0.16),
            hover: sun().alpha(0.2),
            glow: 0.36,
        }
    } else {
        Theme {
            bg: rgb(0xFCFAFB),
            ink: ink(),
            soft: rgb(0x6A5871),
            line: rgb(0xDCD1E0),
            glass: rgb(0xFFFCFD).alpha(0.72),
            edge: white().alpha(0.8),
            hover: sun().alpha(0.25),
            glow: 0.72,
        }
    }
}

/// One soft light behind the top of the page. It circles slowly around its own centre.
pub struct Light {
    /// `0xRRGGBB`
    pub color: u32,
    /// Centre, as fractions of the glow's width and height.
    pub at: [f32; 2],
    /// Diameter in points.
    pub size: f32,
    /// Seconds for one turn.
    pub period: f64,
}

pub const GLOW_HEIGHT: f32 = 820.0;
pub const GLOW: &[Light] = &[
    Light { color: 0xFFA79B, at: [0.24, 0.24], size: 1000.0, period: 46.0 },
    Light { color: 0xF7D9AE, at: [0.62, 0.05], size: 940.0, period: 58.0 },
    Light { color: 0xBFA0B4, at: [0.46, 0.34], size: 820.0, period: 38.0 },
    Light { color: 0xFFBDB8, at: [0.80, 0.42], size: 980.0, period: 52.0 },
    Light { color: 0xF3D2B4, at: [0.02, 0.10], size: 760.0, period: 64.0 },
];

/// The content's widest, before the margins at each side.
pub const CONTENT: f32 = 1072.0;

pub const H2: TextStyle = TextStyle::new(30.0, 600.0).lh(40.0).tracking(-0.3);
pub const H2_SMALL: TextStyle = TextStyle::new(24.0, 600.0).lh(33.0).tracking(-0.24);
pub const TITLE: TextStyle = TextStyle::new(18.0, 600.0).lh(26.0);
pub const LEAD: TextStyle = TextStyle::new(17.0, 400.0).lh(28.0);
pub const BODY: TextStyle = TextStyle::new(16.0, 400.0).lh(26.0);
pub const SMALL: TextStyle = TextStyle::new(15.0, 400.0).lh(25.0);
pub const LABEL: TextStyle = TextStyle::new(15.0, 500.0).lh(24.0);
pub const CAPTION: TextStyle = TextStyle::new(14.0, 400.0).lh(21.0);
pub const NOTE: TextStyle = TextStyle::new(13.0, 400.0).lh(20.0);
pub const TITLE_BIG: TextStyle = TextStyle::new(24.0, 600.0).lh(34.0);
pub const TITLE_PAPER: TextStyle = TextStyle::new(26.0, 600.0).lh(35.0);
