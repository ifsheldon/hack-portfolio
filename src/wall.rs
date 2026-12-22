//! The project wall: tiles of different sizes that always fill whole rows.

use rune::{BackdropBlur, Curve, Cx, Easing, El, GridTrack, col, el, row, text};

use crate::art;
use crate::data::{Lang, Project};
use crate::theme::*;
use crate::ui::*;
use crate::State;

/// How a cover grows under the pointer.
const ZOOM: Curve = Curve::tween(0.5, Easing::cubic(0.2, 0.9, 0.3, 1.0));
const GAP: f32 = 16.0;
const ROW: f32 = 228.0;
/// How many the wall shows before it folds.
pub const SHOWN: usize = 6;

/// A tile's place on the 12-column wall.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    column: usize,
    columns: usize,
    row: usize,
    rows: usize,
}

const fn place(column: usize, columns: usize, row: usize, rows: usize) -> Place {
    Place { column, columns, row, rows }
}

/// Six tiles make a pattern three rows tall; what is left over gets one that also
/// fills its rows.
fn places(count: usize) -> Vec<Place> {
    let mut out = Vec::with_capacity(count);
    let mut top = 0;
    while out.len() < count {
        let (pattern, rows): (&[Place], usize) = match count - out.len() {
            1 => (&[place(0, 12, 0, 1)], 1),
            2 => (&[place(0, 6, 0, 1), place(6, 6, 0, 1)], 1),
            3 => (&[place(0, 6, 0, 2), place(6, 6, 0, 1), place(6, 6, 1, 1)], 2),
            4 => (&[place(0, 6, 0, 2), place(6, 6, 0, 1), place(6, 3, 1, 1), place(9, 3, 1, 1)], 2),
            5 => (&[place(0, 6, 0, 2), place(6, 6, 0, 1), place(6, 6, 1, 1), place(0, 5, 2, 1), place(5, 7, 2, 1)], 3),
            _ => (
                &[
                    place(0, 6, 0, 2),
                    place(6, 6, 0, 1),
                    place(6, 3, 1, 1),
                    place(9, 3, 1, 1),
                    place(0, 5, 2, 1),
                    place(5, 7, 2, 1),
                ],
                3,
            ),
        };
        out.extend(pattern.iter().map(|p| Place { row: p.row + top, ..*p }));
        top += rows;
    }
    out
}

pub fn wall(projects: &[Project], s: &State, cx: &Cx<State>, size: Size, th: Theme) -> El {
    let places = places(projects.len());
    let scale = cx.env().scale;
    if size.phone {
        return phone_wall(projects, &places, s, scale, th);
    }
    let rows = places.iter().map(|p| p.row + p.rows).max().unwrap_or(0);
    let unit = (CONTENT + GAP) / 12.0;
    let tiles = projects.iter().zip(&places).map(|(project, p)| {
        let height = p.rows as f32 * (ROW + GAP) - GAP;
        tile(project, s, p.columns as f32 * unit - GAP, scale, p.rows > 1, th).h(height)
            .grid_place(p.column, p.columns, p.row, p.rows)
    });
    el().key("tiles").w_full().h(rows as f32 * (ROW + GAP) - GAP)
        .grid_columns(&[GridTrack::fr(1.0); 12]).gap(GAP).children(tiles)
}

/// One column, with the narrow tiles in pairs.
fn phone_wall(projects: &[Project], places: &[Place], s: &State, scale: f32, th: Theme) -> El {
    let mut wall = col().key("tiles").w_full().gap(12.0);
    let mut i = 0;
    while i < projects.len() {
        let one = |i: usize, width: f32| tile(&projects[i], s, width, scale, places[i].rows > 1, th);
        if places[i].columns == 3 {
            wall = wall.child(row().key(format!("pair-{i}")).w_full().gap(12.0)
                .child(one(i, 190.0).w(0.0).grow(1.0).h(210.0))
                .child(one(i + 1, 190.0).w(0.0).grow(1.0).h(210.0)));
            i += 2;
        } else {
            wall = wall.child(one(i, 400.0).w_full().h(if places[i].rows > 1 { 300.0 } else { 210.0 }));
            i += 1;
        }
    }
    wall
}

fn tile(p: &Project, s: &State, width: f32, scale: f32, big: bool, th: Theme) -> El {
    let (title, note, px, py) = if big {
        (TITLE_BIG, BODY, 20.0, 16.0)
    } else {
        (TITLE, if width < 200.0 { NOTE } else { CAPTION }, 16.0, 11.0)
    };
    let caption = col().key("caption").pin(Some(10.0), None, Some(10.0), Some(10.0)).px(px).py(py).radius(18.0)
        .backdrop_blur(BackdropBlur::new(20.0).saturate(1.5)).fill(th.glass).border(1.0, th.edge)
        .child(text(p.name).key("name").role("heading").level(3).font(title).color(th.ink).truncate())
        .child(text(p.description.get(s.lang)).key("what").font(note).color(th.ink).wrap());
    let e = el().key(p.name).href(p.url).radius(26.0).clip_rounded(26.0).min_w(0.0).hover_group()
        .child(art::cover(p.cover, s, width, scale).key("art").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .group_scale(1.04).group_motion(ZOOM, ZOOM).a11y_hidden())
        .child(caption);
    if s.lang == Lang::Zh { e.label(format!("{}，{}", p.name, p.description.zh)) } else { e.label(format!("{}, {}", p.name, p.description.en)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever the number of projects, no two tiles overlap and no row has a hole.
    #[test]
    fn always_fills_its_rows() {
        for count in 0..=20 {
            let places = places(count);
            assert_eq!(places.len(), count);
            let rows = places.iter().map(|p| p.row + p.rows).max().unwrap_or(0);
            let mut taken = vec![[0u8; 12]; rows];
            for p in &places {
                for r in &mut taken[p.row..p.row + p.rows] {
                    r[p.column..p.column + p.columns].iter_mut().for_each(|c| *c += 1);
                }
            }
            assert!(taken.iter().flatten().all(|&c| c == 1), "{count} projects");
        }
    }

    /// On a phone narrow tiles sit side by side, so they must come in twos.
    #[test]
    fn narrow_tiles_come_in_pairs() {
        for count in 0..=20 {
            let places = places(count);
            let mut i = 0;
            while i < places.len() {
                if places[i].columns == 3 {
                    assert_eq!(places[i + 1].columns, 3, "{count} projects");
                    i += 1;
                }
                i += 1;
            }
        }
    }
}
