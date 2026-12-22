# HackPortfolio

A hackable portfolio template in Rust, drawn on the GPU by [Rune](https://github.com/anomalyco/rune). In Chinese and English, light and dark.

See the demo on [hack-portfolio.reify.ing](https://hack-portfolio.reify.ing)!

The first version was written with Dioxus: [Rewrite It in Rust with AI - Oxidize a Portfolio Website in a Day](https://ideas.reify.ing/en/blog/rwiir-with-ai/). It is still in this repository's history.

## Make it yours

Fork the repo, then:

1. Put your own words in [`src/personal_info.rs`](src/personal_info.rs). Every text is a pair, `t("中文", "English")`; use `same("...")` when both are alike. `PAGE` holds the title, description and address that search results and shared links show. Lists can be any length: long ones fold, and an empty one hides its section. The news, jobs, schools and certificate that come with the template are made up.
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

1. Fork this repo.
2. Import your fork in Vercel.
3. In the project's build settings, set:
   * Build Command: `bash vercel-build.sh`
   * Install Command: `bash vercel-install.sh`
   * Output Directory: `public`

Any other static host works too: upload `public`.

## Good to know

* Rune is pre-release, so `Cargo.toml` pins one commit. Moving to a newer one may need code changes.
* The page needs a browser with WebGPU. Others see a short message with your contact links.
* Everything is drawn by WebAssembly, so search engines that don't run scripts see only the title and description.

## License

[MIT](LICENSE). Noto Sans SC is under the [SIL Open Font License](web/fonts/OFL.txt), and the icons are from [Lucide](https://lucide.dev) under the ISC License.

## Acknowledgements

The original page was based on [masterPortfolio](https://github.com/ashutosh1919/masterPortfolio), which is licensed under MIT.
