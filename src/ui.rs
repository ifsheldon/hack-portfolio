//! Small parts the sections share.

use rune::{Color, El, Link, LinkPaint, TextDecoration, TextStyle, Tx, el, row, text};

use crate::theme::*;
use crate::{List, State, web};

/// The sizes that change with the page's width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub phone: bool,
    /// The introduction's type size.
    pub intro: f32,
}

impl Size {
    pub fn of(width: f32) -> Size {
        Size { phone: width <= 820.0, intro: (width * 0.0315).clamp(28.0, 40.0).round() }
    }
    pub fn margin(self) -> f32 {
        if self.phone { 16.0 } else { 24.0 }
    }
    /// The space above a section.
    pub fn section(self) -> f32 {
        if self.phone { 72.0 } else { 104.0 }
    }
    pub fn pick<T>(self, phone: T, wide: T) -> T {
        if self.phone { phone } else { wide }
    }
}

pub fn label(key: &str, s: &str, style: TextStyle, color: Color) -> El {
    text(s).key(key).font(style).color(color).wrap().selectable(true)
}

pub fn heading(key: &str, s: &str, level: u8, style: TextStyle, color: Color) -> El {
    label(key, s, style, color).role("heading").level(level.into())
}

/// Text with `[label](url)` links in it, underlined in `line`.
pub fn linked(key: &str, s: &str, style: TextStyle, color: Color, line: Color) -> El {
    let (content, links) = parse_links(s);
    let mut e = label(key, &content, style, color);
    for (range, url) in links {
        e = e
            .text_decoration(TextDecoration::underline(range.clone()).color(line).thickness(2.0).offset(4.0))
            .link(Link::new(range, url).hover(LinkPaint::default().bg(sun().alpha(0.25))));
    }
    e.on_link(|_: &mut State, url: &str, tx: &mut Tx| {
        match url.strip_prefix('#') {
            Some(section) => web::go_to(section),
            None => drop(tx.open_url(url)),
        }
    })
}

/// A whole text that is one link.
pub fn link(key: &str, s: &str, url: &str, style: TextStyle, color: Color, line: Color) -> El {
    row().key(key).href(url).hover_group().child(
        text(s).font(style).color(color).wrap().shrink()
            .text_decoration(TextDecoration::underline(0..s.len()).color(line).thickness(2.0).offset(4.0)),
    )
}

type Links = Vec<(std::ops::Range<usize>, String)>;

fn parse_links(s: &str) -> (String, Links) {
    let (mut content, mut links, mut rest) = (String::with_capacity(s.len()), Vec::new(), s);
    while let Some(open) = rest.find('[') {
        let Some(mid) = rest[open..].find("](").map(|m| open + m) else { break };
        let Some(close) = rest[mid..].find(')').map(|c| mid + c) else { break };
        content.push_str(&rest[..open]);
        let start = content.len();
        content.push_str(&rest[open + 1..mid]);
        links.push((start..content.len(), rest[mid + 2..close].to_owned()));
        rest = &rest[close + 1..];
    }
    content.push_str(rest);
    (content, links)
}

/// The button that shows the rest of a list, or folds it again.
pub fn more(key: &str, list: List, open: bool, s: &str, t: Theme) -> El {
    row().key(key).role("button").label(s).expanded(open).focusable(true).self_start()
        .h(38.0).px(18.0).radius(19.0).center_y().border(1.5, sun()).hover(t.hover)
        .on_press(move |s: &mut State| s.toggle(list))
        .child(text(s).font(LABEL).color(t.ink).a11y_hidden())
}

pub fn spacer(h: f32) -> El {
    el().h(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_in_text() {
        let (text, links) = parse_links("完成了 [学院](https://example.org/) 的课，见 [论文](#pub)。");
        assert_eq!(text, "完成了 学院 的课，见 论文。");
        assert_eq!(&text[links[0].0.clone()], "学院");
        assert_eq!(links[0].1, "https://example.org/");
        assert_eq!((&text[links[1].0.clone()], links[1].1.as_str()), ("论文", "#pub"));
        assert_eq!(parse_links("a [b] c").0, "a [b] c");
    }

    #[test]
    fn sizes() {
        assert!(Size::of(375.0).phone && !Size::of(821.0).phone);
        assert_eq!((Size::of(375.0).intro, Size::of(1400.0).intro), (28.0, 40.0));
    }
}
