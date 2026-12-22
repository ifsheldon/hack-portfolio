//! Colours, type sizes and spacing. Change the look here.

use rune::{Beat, Color, TextStyle};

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

/// One soft light behind the top of the page.
pub struct Light {
    /// `0xRRGGBB`
    pub color: u32,
    /// Centre, as fractions of the glow's width and height.
    pub at: [f32; 2],
    /// Diameter in points.
    pub size: f32,
    pub drift: Drift,
}

/// How a light moves: from where it starts through two poses, then back the same way, for ever.
/// A pose is a move right (in page widths), a move down (in points) and a size.
#[derive(Clone, Copy)]
pub struct Drift {
    /// Seconds from the start to the last pose.
    pub seconds: f64,
    pub poses: [[f32; 3]; 2],
}

const EAST: Drift = Drift { seconds: 26.0, poses: [[0.20, 70.0, 1.15], [0.38, -20.0, 0.9]] };
const WEST: Drift = Drift { seconds: 34.0, poses: [[-0.22, 120.0, 0.9], [-0.46, 20.0, 1.2]] };
const AROUND: Drift = Drift { seconds: 30.0, poses: [[-0.24, -60.0, 1.25], [0.22, -120.0, 1.0]] };

pub const GLOW_HEIGHT: f32 = 820.0;
pub const GLOW: [Light; 5] = [
    Light { color: 0xFFA79B, at: [0.24, 0.24], size: 1000.0, drift: EAST },
    Light { color: 0xF7D9AE, at: [0.62, 0.05], size: 940.0, drift: WEST },
    Light { color: 0xBFA0B4, at: [0.46, 0.34], size: 820.0, drift: AROUND },
    Light { color: 0xFFBDB8, at: [0.80, 0.42], size: 980.0, drift: WEST },
    Light { color: 0xF3D2B4, at: [0.02, 0.10], size: 760.0, drift: EAST },
];

/// The lights' keyframes for a phone and for a wider page. Rune wants them made ahead of time.
pub static DRIFTS: [[[Beat; 5]; GLOW.len()]; 2] = [drifts(400.0), drifts(1280.0)];

const fn drifts(width: f32) -> [[Beat; 5]; GLOW.len()] {
    let mut all = [[Beat::new(0.0); 5]; GLOW.len()];
    let mut i = 0;
    while i < GLOW.len() {
        let Drift { seconds, poses: [middle, end] } = GLOW[i].drift;
        all[i] = [
            Beat::new(0.0),
            pose(middle, width, seconds * 0.5),
            pose(end, width, seconds),
            pose(middle, width, seconds * 1.5),
            Beat::new(seconds * 2.0),
        ];
        i += 1;
    }
    all
}

const fn pose([right, down, size]: [f32; 3], width: f32, at: f64) -> Beat {
    Beat::new(at).translate(right * width, down).scale(size)
}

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
