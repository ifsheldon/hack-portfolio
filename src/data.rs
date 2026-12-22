//! The shapes of the content in `personal_info.rs`.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    Zh,
    En,
}

/// A piece of text in both languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Text {
    pub zh: &'static str,
    pub en: &'static str,
}

/// Text that differs between Chinese and English.
pub const fn t(zh: &'static str, en: &'static str) -> Text {
    Text { zh, en }
}

/// Text that is the same in both languages, such as a name.
pub const fn same(s: &'static str) -> Text {
    Text { zh: s, en: s }
}

impl Text {
    pub fn get(self, lang: Lang) -> &'static str {
        match lang {
            Lang::Zh => self.zh,
            Lang::En => self.en,
        }
    }
}

/// What stands for the page elsewhere. `build.rs` also writes the English into `web/index.html`,
/// for search results and shared links.
#[allow(dead_code)]
pub struct Page {
    /// Also the browser tab's title, in the reader's language.
    pub title: Text,
    /// One sentence under the title.
    pub description: Text,
    /// The site's own address. Shared links then show the photo too.
    pub url: Option<&'static str>,
}

pub struct Greeting {
    /// One or a few sentences. `\n` starts a new line.
    pub intro: Text,
    /// Any size or shape: it is cropped to a square around its centre. `None` shows no photo.
    pub photo: Option<&'static str>,
    pub photo_alt: Text,
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub enum Icon {
    GitHub,
    LinkedIn,
    Email,
    Link,
}

pub struct Social {
    pub name: Text,
    pub url: &'static str,
    pub icon: Icon,
}

pub struct Direction {
    pub title: Text,
    pub description: Text,
    pub tools: &'static str,
}

pub struct News {
    pub date: Text,
    /// One sentence. Write links as `[label](url)`; `#pub` and the like jump within the page.
    pub text: Text,
}

/// The picture on a project or a paper: one of the drawn patterns, or your own image.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum Cover {
    Volume,
    Dots,
    Bars,
    Fuse,
    Waves,
    Tiles,
    /// A file under `web/`, such as `"images/project.webp"`.
    Image(&'static str),
}

pub struct Project {
    pub name: &'static str,
    pub url: &'static str,
    pub description: Text,
    pub cover: Cover,
}

pub struct Publication {
    pub title: Text,
    pub url: Option<&'static str>,
    pub authors: &'static str,
    pub venue: Text,
    pub summary: Option<Text>,
    pub cover: Cover,
}

/// A job, an internship, a degree or a course.
pub struct Entry {
    pub title: Text,
    pub place: Text,
    pub place_url: Option<&'static str>,
    pub location: Option<Text>,
    pub dates: Text,
    pub description: Option<Text>,
}

pub struct Certificate {
    pub title: Text,
    pub issuer: Text,
    pub url: &'static str,
}

pub struct Contact {
    pub title: Text,
    pub button: Text,
    pub email: &'static str,
    pub notes: &'static [ContactNote],
}

pub struct ContactNote {
    pub text: Text,
    pub link: Text,
    pub url: &'static str,
}
