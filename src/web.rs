//! The few things the page asks of the browser itself. Each does nothing outside one.

use crate::data::Lang;

#[cfg(target_arch = "wasm32")]
fn root() -> Option<web_sys::Element> {
    web_sys::window()?.document()?.document_element()
}

#[cfg(target_arch = "wasm32")]
fn stored(key: &str) -> Option<String> {
    web_sys::window()?.local_storage().ok()??.get_item(key).ok()?
}

#[cfg(target_arch = "wasm32")]
fn store(key: &str, value: &str) {
    if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
        storage.set_item(key, value).ok();
    }
}

/// The reader's language: `?lang=`, then what they chose before, then the browser's.
pub fn language() -> Lang {
    #[cfg(target_arch = "wasm32")]
    {
        let window = web_sys::window();
        let asked = window.as_ref().and_then(|w| w.location().search().ok()).and_then(|q| query(&q, "lang"));
        let browser = || window.as_ref().and_then(|w| w.navigator().language());
        return asked.or_else(|| stored("lang")).or_else(browser).map_or(Lang::En, |tag| parse(&tag));
    }
    #[cfg(not(target_arch = "wasm32"))]
    Lang::En
}

/// Dark or light as the reader chose it before (or by `?theme=`), or `None` to follow the system.
pub fn dark() -> Option<bool> {
    #[cfg(target_arch = "wasm32")]
    {
        let asked = web_sys::window().and_then(|w| w.location().search().ok()).and_then(|q| query(&q, "theme"));
        return match asked.or_else(|| stored("theme"))?.as_str() {
            "dark" => Some(true),
            "light" => Some(false),
            _ => None,
        };
    }
    #[cfg(not(target_arch = "wasm32"))]
    None
}

pub fn set_language(lang: Lang, remember: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        let tag = if lang == Lang::Zh { "zh-CN" } else { "en" };
        if let Some(root) = root() {
            root.set_attribute("lang", tag).ok();
        }
        if let Some(document) = web_sys::window().and_then(|w| w.document()) {
            document.set_title(crate::personal_info::PAGE.title.get(lang));
        }
        if remember {
            store("lang", tag);
        }
    }
    let _ = (lang, remember);
}

/// Tells `index.html`, which draws the page's background and the glass of the bar.
pub fn set_dark(dark: bool, remember: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        let theme = if dark { "dark" } else { "light" };
        if let Some(root) = root() {
            root.set_attribute("data-theme", theme).ok();
        }
        if remember {
            store("theme", theme);
        }
    }
    let _ = (dark, remember);
}

/// Gives a pill of the bar the size of what it holds.
pub fn size_pill(id: &str, width: f32, height: f32) {
    #[cfg(target_arch = "wasm32")]
    {
        use web_sys::wasm_bindgen::JsCast;
        let pill = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id));
        if let Some(pill) = pill.and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
            pill.style().set_property("width", &format!("{}px", width.ceil())).ok();
            pill.style().set_property("height", &format!("{}px", height.ceil())).ok();
            pill.set_attribute("data-ready", "").ok();
        }
    }
    let _ = (id, width, height);
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn parse(tag: &str) -> Lang {
    if tag.to_ascii_lowercase().starts_with("zh") { Lang::Zh } else { Lang::En }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn query(search: &str, key: &str) -> Option<String> {
    search.trim_start_matches('?').split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then(|| v.to_owned())
    })
}

/// Scrolls to a section, once the click that asked for it is over: at the pinned commit, Rune
/// panics when a link in a small canvas (`WebIsland`) moves the page while it handles the click.
pub fn go_to(section: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(window) = web_sys::window() {
        use wasm_bindgen::{JsCast, closure::Closure};
        let section = section.to_owned();
        let jump = Closure::once_into_js(move || {
            let document = web_sys::window().and_then(|w| w.document());
            if let Some(target) = document.and_then(|d| d.get_element_by_id(&section)) {
                target.scroll_into_view();
            }
        });
        window.set_timeout_with_callback(jump.unchecked_ref()).ok();
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = section;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages() {
        assert_eq!(parse("zh-CN"), Lang::Zh);
        assert_eq!(parse("ZH"), Lang::Zh);
        assert_eq!(parse("en-GB"), Lang::En);
        assert_eq!(parse("ja"), Lang::En);
    }

    #[test]
    fn queries() {
        assert_eq!(query("?a=1&lang=zh", "lang").as_deref(), Some("zh"));
        assert_eq!(query("?language=zh", "lang"), None);
        assert_eq!(query("", "lang"), None);
    }
}
