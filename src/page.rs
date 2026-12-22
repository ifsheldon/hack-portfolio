//! The page, top to bottom.

use rune::{Color, Cx, El, LoopSpec, Sequence, SurfaceFit, TextStyle, col, el, row, text};

use crate::data::*;
use crate::personal_info::*;
use crate::theme::*;
use crate::ui::*;
use crate::{List, State, art, icons, wall};

/// What every section needs to know.
#[derive(Clone, Copy)]
struct Look {
    lang: Lang,
    size: Size,
    th: Theme,
    scale: f32,
}

impl Look {
    fn say(self, zh: &'static str, en: &'static str) -> &'static str {
        t(zh, en).get(self.lang)
    }
    /// `s` for each language, for text with a number in it.
    fn count(self, n: usize, zh: [&str; 2], en: [&str; 2]) -> String {
        let [before, after] = if self.lang == Lang::Zh { zh } else { en };
        format!("{before}{n}{after}")
    }
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let size = cx.layout_with("page", |r| Size::of(r[2])).unwrap_or_else(|| Size::of(cx.window_size().0));
    let th = theme(s.dark.unwrap_or(cx.system_dark()));
    let look = Look { lang: s.lang, size, th, scale: cx.env().scale };

    let mut main = col().key("main").role("main").w_full();
    if !DIRECTIONS.is_empty() {
        main = main.child(directions(look));
    }
    if !NEWS.is_empty() {
        main = main.child(news(s, look));
    }
    if !PROJECTS.is_empty() {
        main = main.child(projects(s, cx, look));
    }
    if !PUBLICATIONS.is_empty() {
        main = main.child(publications(s, look));
    }
    if !WORK.is_empty() || !EDUCATION.is_empty() {
        main = main.child(paths(s, look));
    }
    if !CERTIFICATES.is_empty() {
        main = main.child(certificates(look));
    }
    main = main.child(contact(look));

    let content = col().key("content").w_full().max_w(CONTENT + 2.0 * size.margin()).px(size.margin())
        .child(intro(s, look))
        .child(main);
    col().key("page").w_full().fill(th.bg).items_center().pb(110.0)
        .on_layout(|s: &mut State, r| (s.phone, s.narrow) = (Size::of(r[2]).phone, r[2] < 370.0))
        .child(glow(cx, th))
        .child(content)
}

/// Soft lights that drift behind the top of the page. They hold still when the reader asks for
/// less motion, and stop while they are off the screen.
fn glow(cx: &Cx<State>, th: Theme) -> El {
    let width = cx.layout_with("page", |r| r[2]).unwrap_or(cx.window_size().0);
    // Smaller on a phone, so more than one colour shows.
    let k = (width / 1280.0).clamp(0.6, 1.3);
    let drifts = &DRIFTS[usize::from(!Size::of(width).phone)];
    let lights = GLOW.iter().enumerate().map(|(i, light)| {
        let size = light.size * k;
        let stop = |at: f32, a: f32| (at, Color::srgb(light.color).alpha(a * th.glow));
        el().key(format!("light-{i}")).size(size, size)
            .absolute(light.at[0] * width - size / 2.0, light.at[1] * GLOW_HEIGHT - size / 2.0)
            .radial_gradient([0.4, 0.44], size * 0.4, [
                stop(0.0, 1.0), stop(0.2, 0.9), stop(0.4, 0.64), stop(0.6, 0.34), stop(0.8, 0.1), stop(1.0, 0.0),
            ])
            .looping(LoopSpec::sequence(Sequence::new(&drifts[i]).repeating().fps(30.0)))
    });
    el().key("glow").pin(Some(0.0), Some(0.0), Some(0.0), None).h(GLOW_HEIGHT)
        .clip_fade(0.0, 0.0, 0.0, GLOW_HEIGHT * 0.6).a11y_hidden().children(lights)
}

fn intro(s: &State, l: Look) -> El {
    let font = TextStyle::new(l.size.intro, 600.0)
        .lh((l.size.intro * if l.lang == Lang::Zh { 1.42 } else { 1.28 }).round())
        .tracking(-0.01 * l.size.intro);
    let mut socials = row().key("socials").flex_wrap().gap(l.size.pick(8.0, 10.0)).mt(l.size.pick(24.0, 30.0));
    for social in SOCIALS {
        socials = socials.child(
            row().key(social.url).href(social.url).h(44.0).pl(l.size.pick(12.0, 15.0)).pr(l.size.pick(14.0, 18.0))
                .gap(l.size.pick(7.0, 9.0)).radius(22.0).center_y()
                .fill(l.th.glass).border(1.0, l.th.edge).hover(l.th.hover)
                .child(icons::icon(icons::social(social.icon), 19.0, l.th.ink))
                .child(text(social.name.get(l.lang)).font(LABEL).color(l.th.ink)),
        );
    }
    let words = col().key("words").min_w(0.0)
        .child(heading("hello", GREETING.intro.get(l.lang), 1, font, l.th.ink))
        .child(socials);
    let photo = GREETING.photo.map(|url| {
        let side = l.size.pick(168.0, 300.0);
        let e = el().key("photo").role("image").label(GREETING.photo_alt.get(l.lang)).size(side, side)
            .radius(l.size.pick(26.0, 32.0)).fill(l.th.line);
        match &s.images {
            Some(images) => e.pixels_fit(images.url(url, side, l.scale).pixels(), SurfaceFit::Fill),
            None => e,
        }
    });
    let head = if l.size.phone {
        col().gap(24.0).pt(32.0).pb(44.0).children(photo).child(words.w_full())
    } else {
        row().gap(56.0).pt(80.0).pb(64.0).center_y().child(words.w(0.0).grow(1.0)).children(photo)
    };
    head.key("intro").role("banner").w_full()
}

/// `e` as the page's column on a phone, else as a share of a row.
fn share(e: El, phone: bool, grow: f32) -> El {
    if phone { e.w_full() } else { e.w(0.0).grow(grow) }
}

fn directions(l: Look) -> El {
    let phone = l.size.phone;
    let mut rows = col().key("directions").w_full().gap(l.size.pick(28.0, 40.0)).pb(l.size.pick(48.0, 60.0));
    for (i, pair) in DIRECTIONS.chunks(2).enumerate() {
        let mut line = if phone { col().gap(28.0) } else { row().gap(56.0) }.key(format!("row-{i}")).w_full();
        for d in pair {
            line = line.child(share(
                col().key(d.title.en).gap(8.0).min_w(0.0)
                    .child(heading("title", d.title.get(l.lang), 2, H2_SMALL, l.th.ink))
                    .child(label("what", d.description.get(l.lang), LEAD, l.th.ink))
                    .child(label("tools", d.tools, SMALL, l.th.soft)),
                phone,
                1.0,
            ));
        }
        if pair.len() == 1 && !phone && DIRECTIONS.len() > 1 {
            line = line.child(share(el().key("rest"), false, 1.0));
        }
        rows = rows.child(line);
    }
    rows
}

fn news(s: &State, l: Look) -> El {
    const SHOWN: usize = 3;
    let phone = l.size.phone;
    let open = s.is_open(List::News);
    let folds = NEWS.len() > SHOWN;
    let mut list = col().key("list").role("list").w_full().gap(l.size.pick(16.0, 12.0));
    for (i, item) in NEWS.iter().enumerate().take(if open { NEWS.len() } else { SHOWN }) {
        let date = text(item.date.get(l.lang)).key("date").font(SMALL.lh(26.0)).color(l.th.soft);
        let words = linked("text", item.text.get(l.lang), BODY, l.th.ink, sun());
        let line = if phone { col().child(date).child(words) } else { row().gap(20.0).child(date.w(104.0)).child(words.w(0.0).grow(1.0)) };
        list = list.child(line.key(format!("news-{i}")).role("listitem").w_full());
    }
    let mut side = col().key("side").min_w(0.0).gap(18.0).child(list);
    if folds {
        let label = if open {
            l.say("收起", "Show less").to_owned()
        } else {
            l.count(NEWS.len() - SHOWN, ["更早的 ", " 条"], ["", " older"])
        };
        side = side.child(more("more", List::News, open, &label, l.th));
    }
    let title = heading("title", l.say("近况", "News"), 2, H2_SMALL, l.th.ink);
    if phone { col().gap(16.0) } else { row().gap(56.0) }.key("news").role("region").label(l.say("近况", "News"))
        .w_full().pb(l.size.pick(48.0, 68.0))
        .child(share(title, phone, 1.0))
        .child(share(side, phone, 3.0))
}

fn projects(s: &State, cx: &Cx<State>, l: Look) -> El {
    let open = s.is_open(List::Projects);
    let shown = if open { PROJECTS.len() } else { PROJECTS.len().min(wall::SHOWN) };
    let mut section = col().key("work").role("region").label(l.say("作品", "Work")).w_full().gap(24.0)
        .child(wall::wall(&PROJECTS[..shown], s, cx, l.size, l.th));
    if PROJECTS.len() > wall::SHOWN {
        let label = if open {
            l.say("收起", "Show less").to_owned()
        } else {
            l.count(PROJECTS.len() - wall::SHOWN, ["再看 ", " 个作品"], ["Show ", " more"])
        };
        section = section.child(more("more", List::Projects, open, &label, l.th));
    }
    section
}

fn publications(s: &State, l: Look) -> El {
    /// How many follow the first before the list folds.
    const SHOWN: usize = 4;
    let mut section = col().key("pub").role("region").label(l.say("论文", "Papers")).w_full().pt(l.size.section()).gap(28.0)
        .child(heading("title", l.say("写过的论文", "Things I've published"), 2, H2, l.th.ink));
    let Some((first, rest)) = PUBLICATIONS.split_first() else { return section };
    let words = paper(0, first, s, l, TITLE_PAPER);
    let sheet = sheet(first, s, l);
    section = section.child(if l.size.phone {
        col().key("first").w_full().gap(28.0).child(row().child(sheet)).child(words.w_full())
    } else {
        row().key("first").w_full().gap(48.0).center_y().child(sheet).child(words.w(0.0).grow(1.0))
    });
    let open = s.is_open(List::Publications);
    let shown = if open || rest.len() <= SHOWN + 1 { rest.len() } else { SHOWN };
    for (i, p) in rest.iter().enumerate().take(shown) {
        section = section.child(paper(i + 1, p, s, l, TITLE).w_full().max_w(760.0));
    }
    if rest.len() > SHOWN + 1 {
        let label = if open {
            l.say("收起", "Show less").to_owned()
        } else {
            l.count(rest.len() - SHOWN, ["再看 ", " 篇"], ["Show ", " more"])
        };
        section = section.child(more("more", List::Publications, open, &label, l.th));
    }
    section
}

fn paper(i: usize, p: &Publication, s: &State, l: Look, font: TextStyle) -> El {
    let title = p.title.get(l.lang);
    let title = match p.url {
        Some(url) => link("title", title, url, font, l.th.ink, sun()),
        None => heading("title", title, 3, font, l.th.ink),
    };
    let mut e = col().key(format!("paper-{i}")).role("article").min_w(0.0).gap(4.0)
        .child(title)
        .child(label("authors", p.authors, BODY, l.th.ink))
        .child(label("venue", p.venue.get(l.lang), BODY, l.th.soft));
    if let Some(summary) = p.summary {
        let open = s.is_open(List::Summary(i));
        let name = if open { l.say("收起摘要", "Hide the abstract") } else { l.say("读摘要", "Read the abstract") };
        e = e.child(
            row().key("read").role("button").label(name).expanded(open).focusable(true).self_start().py(4.0).mt(6.0).hover_group()
                .on_press(move |s: &mut State| s.toggle(List::Summary(i)))
                .child(text(name).font(BODY).color(l.th.ink).a11y_hidden()
                    .text_decoration(rune::TextDecoration::underline(0..name.len()).color(sun()).thickness(2.0).offset(4.0))),
        );
        if open {
            e = e.child(label("summary", summary.get(l.lang), BODY, l.th.ink).max_w(680.0).mt(4.0));
        }
    }
    e
}

/// The first paper as a sheet lying at a slight angle.
fn sheet(p: &Publication, s: &State, l: Look) -> El {
    let (w, h, picture) = if l.size.phone { (200.0, 240.0, 92.0) } else { (240.0, 290.0, 124.0) };
    let inner = w - 48.0;
    let rule = |key: &str, k: f32| el().key(key).size(inner * k, 5.0).radius(3.0).fill(Color::srgb(0xE8E0EA));
    el().key("sheet-box").size(w, h).a11y_hidden().child(
        col().key("sheet").size(w, h).px(24.0).py(26.0).gap(10.0).radius(8.0).fill(white())
            .shadow(10.0, 30.0, ink().alpha(0.13)).rotate(-0.052)
            .child(text(p.title.get(l.lang)).key("name").font(LABEL.lh(22.0)).color(ink()).truncate())
            .child(art::cover(p.cover, s, inner, l.scale).key("art").size(inner, picture).radius(6.0).clip_rounded(6.0))
            .child(spacer(2.0)).child(rule("a", 1.0)).child(rule("b", 1.0)).child(rule("c", 0.62)),
    )
}

fn paths(s: &State, l: Look) -> El {
    let phone = l.size.phone;
    let mut both = if phone { col().gap(56.0) } else { row().gap(64.0) }.key("paths").w_full().pt(l.size.section());
    if !WORK.is_empty() {
        both = both.child(share(path("job", l.say("工作", "Work experience"), WORK, List::Work, s, l), phone, 1.0));
    }
    if !EDUCATION.is_empty() {
        both = both.child(share(path("edu", l.say("教育", "Education"), EDUCATION, List::Education, s, l), phone, 1.0));
    }
    both
}

/// A list of jobs or degrees down a thin line.
fn path(key: &str, title: &str, entries: &[Entry], list: List, s: &State, l: Look) -> El {
    const SHOWN: usize = 4;
    let open = s.is_open(list);
    // Folding a single entry would hide it behind a button of the same size.
    let folds = entries.len() > SHOWN + 1;
    let shown = if folds && !open { SHOWN } else { entries.len() };
    let mut road = col().key("road").role("list").w_full().mt(26.0);
    for (i, e) in entries.iter().enumerate().take(shown) {
        road = road.child(entry(i, e, i + 1 == shown, l));
    }
    let mut section = col().key(key).role("region").label(title).min_w(0.0)
        .child(heading("title", title, 2, H2, l.th.ink))
        .child(road);
    if folds {
        let label = if open {
            l.say("收起", "Show less").to_owned()
        } else {
            l.count(entries.len() - SHOWN, ["再看 ", " 段"], ["Show ", " more"])
        };
        section = section.child(more("more", list, open, &label, l.th).mt(24.0).ml(28.0));
    }
    section
}

fn entry(i: usize, e: &Entry, last: bool, l: Look) -> El {
    let place = e.place.get(l.lang);
    let mut place = match e.place_url {
        Some(url) => row().key("place").child(link("name", place, url, SMALL, l.th.ink, sun())),
        None => row().key("place").child(label("name", place, SMALL, l.th.ink)),
    };
    if let Some(location) = e.location {
        place = place.child(text(format!("{}{}", l.say("，", ", "), location.get(l.lang))).key("where").font(SMALL).color(l.th.ink));
    }
    let mut words = col().key("words").w_full().pl(28.0).pb(if last { 0.0 } else { 32.0 })
        .child(heading("title", e.title.get(l.lang), 3, TITLE, l.th.ink))
        .child(place)
        .child(label("dates", e.dates.get(l.lang), SMALL, l.th.soft));
    if let Some(d) = e.description {
        words = words.child(label("what", d.get(l.lang), SMALL, l.th.ink).mt(6.0).max_w(510.0));
    }
    let mut item = el().key(format!("entry-{i}")).role("listitem").w_full()
        .child(el().key("dot").size(9.0, 9.0).radius(4.5).absolute(0.0, 9.0).fill(if i == 0 { sun() } else { l.th.line }));
    if !last {
        item = item.child(el().key("line").pin(Some(4.0), Some(26.0), None, Some(-1.0)).w(1.0).fill(l.th.line));
    }
    item.child(words)
}

fn certificates(l: Look) -> El {
    let cells = CERTIFICATES.iter().enumerate().map(|(i, c)| {
        col().key(format!("cert-{i}")).role("listitem").min_w(0.0).gap(4.0)
            .child(link("title", c.title.get(l.lang), c.url, TITLE, l.th.ink, sun()))
            .child(label("issuer", c.issuer.get(l.lang), SMALL, l.th.soft))
    });
    let grid = el().key("list").role("list").w_full().gaps(24.0, l.size.pick(24.0, 64.0));
    let grid = if l.size.phone { grid.auto_fill_columns(260.0) } else { grid.auto_fill_columns(200.0) };
    let title = l.say("证书", "Certifications");
    col().key("cert").role("region").label(title).w_full().pt(64.0).gap(22.0)
        .child(heading("title", title, 2, H2, l.th.ink))
        .child(grid.children(cells))
}

/// The yellow block; its colours are the same in light and dark.
fn contact(l: Look) -> El {
    let phone = l.size.phone;
    let font = if phone { TextStyle::new(27.0, 600.0).lh(37.0) } else { TextStyle::new(34.0, 600.0).lh(46.0) };
    let first = col().key("first").min_w(0.0).gap(20.0)
        .child(heading("title", CONTACT.title.get(l.lang), 2, font, ink()))
        .child(row().key("write").href(format!("mailto:{}", CONTACT.email)).self_start().h(48.0).px(24.0).radius(24.0).center_y()
            .fill(ink()).hover(white().alpha(0.12)).press_scale(0.98)
            .child(text(CONTACT.button.get(l.lang)).font(TextStyle::new(16.0, 600.0).lh(24.0)).color(white())));
    let mut block = if phone { col().gap(28.0).px(24.0).py(32.0) } else { row().gap(40.0).px(56.0).py(52.0).items_end() }
        .key("card").w_full().radius(32.0).fill(sun())
        .child(share(first, phone, 1.7));
    for (i, note) in CONTACT.notes.iter().enumerate() {
        let note = col().key(format!("note-{i}")).min_w(0.0)
            .child(label("text", note.text.get(l.lang), BODY, ink()))
            .child(link("link", note.link.get(l.lang), note.url, BODY, ink(), ink()));
        block = block.child(share(note, phone, 1.0));
    }
    el().key("hi").role("region").label(l.say("联系", "Contact")).w_full().pt(l.size.section()).child(block)
}
