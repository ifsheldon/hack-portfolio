//! A portfolio page drawn by Rune. The browser scrolls the page and Rune draws it; the bar at the
//! bottom is two small canvases of their own, so it stays still while the page moves under it.
//!
//! The words are in `personal_info.rs` and the look in `theme.rs`.

use rune::{AppSpec, ImageCache};

mod art;
mod bar;
mod data;
mod icons;
mod page;
mod personal_info;
mod theme;
mod ui;
mod wall;
mod web;

use data::Lang;

/// The lists that fold.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum List {
    News,
    Projects,
    Publications,
    Work,
    Education,
    Summary(usize),
}

pub struct State {
    pub(crate) lang: Lang,
    /// The reader's choice, or `None` to follow the system.
    pub(crate) dark: Option<bool>,
    /// Whether the page is narrow, for the bar, which can't see the page's width.
    pub(crate) phone: bool,
    /// Too narrow for the bar at its usual phone size.
    pub(crate) narrow: bool,
    pub(crate) open: Vec<List>,
    pub(crate) images: Option<ImageCache>,
}

impl State {
    fn new() -> State {
        let (lang, dark) = (web::language(), web::dark());
        web::set_language(lang, false);
        if let Some(dark) = dark {
            web::set_dark(dark, false);
        }
        State { lang, dark, phone: false, narrow: false, open: Vec::new(), images: None }
    }

    pub(crate) fn is_open(&self, list: List) -> bool {
        self.open.contains(&list)
    }

    pub(crate) fn toggle(&mut self, list: List) {
        if self.is_open(list) {
            self.open.retain(|l| *l != list);
        } else {
            self.open.push(list);
        }
    }
}

fn spec() -> AppSpec<State> {
    AppSpec {
        families: (theme::FAMILY, theme::FAMILY),
        setup: Some(|s, waker| s.images = Some(ImageCache::new(waker))),
        ..AppSpec::new(personal_info::PAGE.title.get(web::language()), (1200.0, 900.0), State::new, page::view)
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {
    rune::text::set_pretty_wrap(true);
    let mut app = rune::App::new(spec())
        .web_document()
        // Every character the page uses today, then the common ones for text you add later. The
        // second is fetched only when the page has a character the first lacks.
        .font_url("fonts/noto-sans-sc-page.woff2")
        .font_url_for("fonts/noto-sans-sc-common.woff2", &[0x3000..=0x303F, 0x4E00..=0x9FFF, 0xFF00..=0xFFEF]);
    for (canvas, view) in bar::PILLS {
        app.web_island_with(rune::WebIsland::new(canvas, view).transparent(true).preserve_host_focus(true));
    }
    app.run();
}
