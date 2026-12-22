//! The bar at the bottom: one pill of links, one with the language and the theme. The glass is
//! drawn by the browser (`.pill` in `web/index.html`), so it blurs the page behind it.

use rune::{Cx, El, TextStyle, col, el, row, text};

use crate::data::{Lang, t};
use crate::personal_info::*;
use crate::theme::*;
use crate::{State, icons, web};

type View = fn(&State, &mut Cx<State>) -> El;

/// Each pill's canvas in `web/index.html`, and what it shows.
pub const PILLS: [(&str, View); 2] = [("nav", nav), ("prefs", prefs)];

fn is_dark(s: &State, cx: &Cx<State>) -> bool {
    s.dark.unwrap_or(cx.system_dark())
}

/// `inner` at its own size, telling the browser how big its pill must be.
fn pill(id: &'static str, inner: El) -> El {
    col().w_full().h_full().child(
        inner.key("inner").absolute(0.0, 0.0).padding(6.0)
            .on_layout(move |_: &mut State, r| web::size_pill(id, r[2], r[3])),
    )
}

fn nav(s: &State, cx: &mut Cx<State>) -> El {
    let th = theme(is_dark(s, cx));
    let phone = s.phone;
    let (size, pad) = match (phone, s.lang) {
        (false, _) => (15.0, 15.0),
        (true, Lang::Zh) => (14.0, 9.0),
        (true, Lang::En) if s.narrow => (12.0, 4.5),
        (true, Lang::En) => (13.0, 6.0),
    };
    let links = [
        ("work", t("作品", "Work"), !PROJECTS.is_empty()),
        ("pub", t("论文", "Papers"), !PUBLICATIONS.is_empty()),
        ("job", t("经历", "Career"), !WORK.is_empty()),
        ("edu", t("教育", "Study"), !EDUCATION.is_empty()),
        ("hi", t("联系", "Contact"), true),
    ];
    let mut bar = row().role("navigation").label(t("页面导航", "Page").get(s.lang)).gap(if phone { 0.0 } else { 2.0 });
    for (section, name, shown) in links {
        if shown {
            bar = bar.child(row().key(section).role("link").label(name.get(s.lang)).focusable(true).h(39.0).px(pad).radius(20.0).center().hover(th.hover)
                .on_press(move |_: &mut State| web::go_to(section))
                .child(text(name.get(s.lang)).font(TextStyle::new(size, 400.0).lh(24.0)).color(th.ink)));
        }
    }
    pill("nav-pill", bar)
}

fn prefs(s: &State, cx: &mut Cx<State>) -> El {
    let dark = is_dark(s, cx);
    let th = theme(dark);
    let width = if s.narrow { 30.0 } else if s.phone { 34.0 } else { 40.0 };
    let button = |key: &'static str, name: &str, d: &str| {
        el().key(key).role("button").label(name).focusable(true).size(width, 39.0).radius(20.0).center().hover(th.hover)
            .child(icons::icon(d, 20.0, th.ink))
    };
    let language = button("language", t("Switch to English", "切换到中文").get(s.lang), icons::LANGUAGE)
        .on_press(|s: &mut State| {
            s.lang = if s.lang == Lang::Zh { Lang::En } else { Lang::Zh };
            web::set_language(s.lang, true);
        });
    let theme = button("theme", t("切换亮暗", "Switch theme").get(s.lang), if dark { icons::MOON } else { icons::SUN })
        .on_press(move |s: &mut State| {
            s.dark = Some(!dark);
            web::set_dark(!dark, true);
        });
    pill("prefs-pill", row().gap(2.0).child(language).child(theme))
}
