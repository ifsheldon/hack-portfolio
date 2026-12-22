//! The drawn covers. Each fills a box of any size and is redrawn only when that size changes.

use std::f32::consts::{FRAC_PI_2, TAU};

use rune::{Color, El, Shape, SurfaceFit, canvas_with, el};

use crate::State;
use crate::data::Cover;
use crate::theme::*;

/// `cover` as an element; give it a size.
pub fn cover(cover: Cover, s: &State, width: f32, scale: f32) -> El {
    let draw: fn(f32, f32) -> Shape = match cover {
        Cover::Volume => volume,
        Cover::Dots => dots,
        Cover::Bars => bars,
        Cover::Fuse => fuse,
        Cover::Waves => waves,
        Cover::Tiles => tiles,
        Cover::Image(url) => {
            let e = el().fill(plum());
            return match &s.images {
                Some(images) => e.pixels_fit(images.url(url, width, scale).pixels(), SurfaceFit::Fill),
                None => e,
            };
        }
    };
    canvas_with(move |[w, h], _| draw(w, h))
}

fn back(w: f32, h: f32, color: Color) -> Shape {
    Shape::new().rect([0.0, 0.0, w, h], color)
}

fn circle(center: [f32; 2], r: f32) -> Vec<[f32; 2]> {
    let n = ((r * 2.5) as usize).clamp(10, 96);
    (0..n)
        .map(|i| {
            let (sin, cos) = (i as f32 / n as f32 * TAU).sin_cos();
            [center[0] + r * cos, center[1] + r * sin]
        })
        .collect()
}

/// A stack of contour rings.
fn volume(w: f32, h: f32) -> Shape {
    const RINGS: usize = 26;
    let mut s = back(w, h, navy());
    for i in 0..RINGS {
        let k = i as f32 / (RINGS - 1) as f32;
        let y = h * (0.12 + 0.56 * k);
        let r = (TAU / 2.0 * (0.08 + 0.84 * k)).sin() * (w * 0.36).min(h * 0.6);
        let ring: Vec<[f32; 2]> = (0..120)
            .map(|j| {
                let a = j as f32 / 120.0 * TAU;
                let r = r * (1.0 + 0.16 * (3.0 * a + k * 5.0).sin() + 0.08 * (5.0 * a - k * 7.0).sin());
                [w / 2.0 + r * a.cos(), y + r * 0.3 * a.sin()]
            })
            .collect();
        let color = if k < 0.5 { rose() } else { sun() };
        let mut outline = ring.clone();
        outline.push(ring[0]);
        s = s.fill(ring, color.alpha(0.16)).stroke(outline, 1.3, color.alpha(0.85));
    }
    s
}

/// A lit ball in halftone.
fn dots(w: f32, h: f32) -> Shape {
    const STEP: f32 = 15.0;
    let mut s = back(w, h, cream());
    let (r, cx, cy) = (h * 0.44, w * 0.68, h * 0.47);
    let mut y = STEP / 2.0;
    while y < h {
        let mut x = STEP / 2.0;
        while x < w {
            let (dx, dy) = ((x - cx) / r, (y - cy) / r);
            let d = dx * dx + dy * dy;
            let inside = d < 1.0;
            let v = if inside { 1.0 - (-dx * 0.6 - dy * 0.55 + (1.0 - d).sqrt() * 0.58).max(0.0) } else { 0.13 };
            s = s.fill(circle([x, y], STEP * 0.52 * v.max(0.12)), if inside { red() } else { rose() });
            x += STEP;
        }
        y += STEP;
    }
    s
}

fn bars(w: f32, h: f32) -> Shape {
    let bars: [(f32, f32, Color); 6] = [
        (0.1, 0.5, cream()),
        (0.22, 0.66, rose()),
        (0.22, 0.4, sun()),
        (0.1, 0.72, cream()),
        (0.34, 0.5, rose()),
        (0.1, 0.34, sun()),
    ];
    bars.iter().enumerate().fold(back(w, h, plum()), |s, (i, &(x, len, color))| {
        s.rounded_rect([w * x, 20.0 + i as f32 * 26.0, w * len * 0.95, 14.0], 7.0, color)
    })
}

/// Two discs and where they meet.
fn fuse(w: f32, h: f32) -> Shape {
    let r = w.min(h) * 0.3;
    let (y, d) = (h * 0.36, r * 0.6);
    let (left, right) = ([w / 2.0 - d, y], [w / 2.0 + d, y]);
    // The overlap: the right edge of the left disc, then the left edge of the right one.
    let half = 0.6f32.acos();
    let arc = |c: [f32; 2], from: f32| {
        (0..=32).map(move |i| {
            let (sin, cos) = (from + 2.0 * half * i as f32 / 32.0).sin_cos();
            [c[0] + r * cos, c[1] + r * sin]
        })
    };
    let lens: Vec<[f32; 2]> = arc(left, -half).chain(arc(right, TAU / 2.0 - half)).collect();
    back(w, h, sky()).fill(circle(right, r), sun()).fill(circle(left, r), red()).fill(lens, ink())
}

/// Lines that thicken downwards. Their round ends overlap at every point, so no seams show.
fn waves(w: f32, h: f32) -> Shape {
    let mut s = back(w, h, rose());
    for i in 0..13 {
        let n = i as f32;
        let line: Vec<[f32; 2]> = (0..=100)
            .map(|j| {
                let x = -5.0 + (w + 10.0) * j as f32 / 100.0;
                [x, h * (0.06 + n * 0.075) + (x / w * 7.0 + n * 0.36).sin() * h * 0.07 * (1.0 - n / 18.0)]
            })
            .collect();
        s = s.stroke(line, 1.5 + n * 0.55, if i % 4 == 1 { cream() } else { ink() });
    }
    s
}

/// Quarter discs, each turned its own way.
fn tiles(w: f32, h: f32) -> Shape {
    const STEP: f32 = 57.0;
    let mut s = back(w, h, sun());
    let mut k = 7u32;
    for row in 0..(h / STEP).ceil() as u32 {
        for column in 0..(w / STEP).ceil() as u32 {
            k = (k * 73 + 41) % 251;
            let turn = k % 4;
            let corner = [[0.0, 0.0], [STEP, 0.0], [STEP, STEP], [0.0, STEP]][turn as usize];
            let c = [column as f32 * STEP + corner[0], row as f32 * STEP + corner[1]];
            let mut wedge = vec![c];
            wedge.extend((0..=20).map(|i| {
                let (sin, cos) = ((turn as f32 + i as f32 / 20.0) * FRAC_PI_2).sin_cos();
                [c[0] + STEP * cos, c[1] + STEP * sin]
            }));
            s = s.fill(wedge, [ink(), red(), cream(), plum()][(k % 7 % 4) as usize]);
        }
    }
    s
}
