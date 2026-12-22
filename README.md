<div align="center">

<img src="web/favicon.svg" width="72" alt="">

# HackPortfolio

A hackable portfolio template in Rust, drawn on the GPU by [Rune](https://github.com/anomalyco/rune).<br>
In Chinese and English, light and dark.

[**Demo**](https://hack-portfolio.reify.ing) · [Make it yours](#make-it-yours) · [Build and run](#build-and-run) · [Deploy](#deploy-to-vercel)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/dark.webp">
  <img src="docs/light.webp" width="860" alt="The top of the page: an introduction beside a photo, two directions of work, and the latest news">
</picture>

</div>

## What you get

* **One file to edit.** Your words, links and lists all live in [`src/personal_info.rs`](src/personal_info.rs).
* **Two languages, two themes.** The page follows the reader's browser, and two buttons switch them.
* **Room to grow.** News, projects, papers, jobs, schools and certificates can be any length. Long lists fold, and empty ones disappear.
* **Covers without pictures.** Six drawn patterns stand in until you have your own images.
* **Fits any screen**, from small phones to wide desktops.

<div align="center">
<img src="docs/phones.webp" width="860" alt="Four phone screens: the introduction in Chinese, projects in the dark theme, work and education, and the contact card">
</div>

## Make it yours

Fork the repo, then:

1. Put your own words in [`src/personal_info.rs`](src/personal_info.rs). The news, jobs, schools and certificate that come with the template are made up.

   ```rust
   pub const PAGE: Page = Page {
       title: t("你的名字", "Your name"),                    // Chinese, then English
       description: t("一句话介绍自己。", "One sentence about you."),
       url: Some("https://example.com"),                   // Your site, for previews of shared links
   };
   ```

   Every text is a pair, `t("中文", "English")`. Use `same("...")` when both are alike.
2. Replace [`web/images/portrait.jpg`](web/images/portrait.jpg). Any shape works; it is cropped to a square around the centre.
3. For your own pictures on projects and papers, put them in `web/images` and write `Cover::Image("images/my-project.webp")`.

To go further:

| To change | Edit |
| --- | --- |
| Colours, type sizes, the glow | [`src/theme.rs`](src/theme.rs), and the same background and glass colours in [`web/index.html`](web/index.html) |
| The sections and their order | [`src/page.rs`](src/page.rs) |
| The project wall | [`src/wall.rs`](src/wall.rs) |
| The drawn covers | [`src/art.rs`](src/art.rs) |
| The bar at the bottom | [`src/bar.rs`](src/bar.rs) |

## Build and run

You need [Rust](https://rustup.rs) and `wasm-bindgen` at the version in `Cargo.lock`:

```shell
cargo install wasm-bindgen-cli --version 0.2.130 --locked
./build.sh
python3 -m http.server 8080 --directory public
```

Then open <http://localhost:8080>. `./build.sh --dev` builds faster while you work, and `cargo test` checks the layout rules.

`?lang=zh`, `?lang=en`, `?theme=dark` and `?theme=light` open the page a certain way.

### Fonts

The text is set in Noto Sans SC. The page first loads a small file with just the characters it uses, and a bigger one with 3,755 common characters only when it needs more, so new text works right away. To put your new characters in the small file, run `./fonts.sh`.

## Deploy to Vercel

Import your fork in Vercel, then set these in the project's build settings:

| Setting | Value |
| --- | --- |
| Framework Preset | Other |
| Build Command | `bash vercel-build.sh` |
| Output Directory | `public` |
| Install Command | `bash vercel-install.sh` |

A build takes about six minutes. Any other static host works too: upload `public`.

> [!NOTE]
> * The page needs a browser with WebGPU. Others see a short message with your links.
> * A first visit downloads about 6 MB, most of it Rune itself.
> * Everything is drawn by WebAssembly, so search engines that don't run scripts see only the title and description.
> * Rune is pre-release, so `Cargo.toml` pins one commit. Moving to a newer one may need code changes.

## License

[MIT](LICENSE). Noto Sans SC is under the [SIL Open Font License](web/fonts/OFL.txt), and the icons are from [Lucide](https://lucide.dev) under the ISC License.

## Acknowledgements

The first version was written with Dioxus and is still in this repository's history. Its story: [Rewrite It in Rust with AI - Oxidize a Portfolio Website in a Day](https://ideas.reify.ing/en/blog/rwiir-with-ai/).

That version was based on [masterPortfolio](https://github.com/ashutosh1919/masterPortfolio), which is licensed under MIT.
