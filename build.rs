//! Fills `web/index.html` in from `src/personal_info.rs`: the title and description that search
//! results and shared links show, and the links for browsers that can't run the page.
//! `build.sh` copies the result to `public/`.

use std::{env, fs, path::Path};

#[allow(dead_code)]
#[path = "src/data.rs"]
mod data;
#[allow(dead_code)]
#[path = "src/personal_info.rs"]
mod personal_info;

use personal_info::{GREETING, PAGE, SOCIALS};

fn main() {
    for file in ["build.rs", "src/data.rs", "src/personal_info.rs", "web/index.html"] {
        println!("cargo::rerun-if-changed={file}");
    }

    let links: Vec<String> = SOCIALS
        .iter()
        .map(|s| format!(r#"<a href="{}">{}</a>"#, escape(s.url), escape(s.name.en)))
        .collect();
    // Shared links need full addresses, so these two wait for the site's own.
    let address = PAGE.url.map_or(String::new(), |url| {
        let url = escape(url.trim_end_matches('/'));
        let mut tags = format!(r#"<meta property="og:url" content="{url}/">"#);
        if let Some(photo) = GREETING.photo {
            tags += &format!("\n    <meta property=\"og:image\" content=\"{url}/{}\">", escape(photo));
        }
        tags
    });

    let mut html = fs::read_to_string("web/index.html").expect("web/index.html is readable");
    for (name, value) in [
        ("{{title}}", escape(PAGE.title.en)),
        ("{{description}}", escape(PAGE.description.en)),
        ("<!-- {{address}} -->", address),
        ("{{links}}", links.join(" &nbsp; ")),
    ] {
        assert!(html.contains(name), "web/index.html has lost its {name}");
        html = html.replace(name, &value);
    }
    let out = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    fs::write(Path::new(&out).join("index.html"), html).expect("OUT_DIR is writable");
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
