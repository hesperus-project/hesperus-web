# Build and publish

Install [rustup](https://rustup.rs), then run these commands from the repository root:

```sh
rustup toolchain install
cargo run --release --locked
```

`rust-toolchain.toml` selects stable Rust and the WebAssembly target. The build writes an `index.html` in `dist/` and in each of its `emulator/`, `novem/`, `roadmap/`, `blog/` and `faq/` folders. Shared files go in `dist/assets/`. The [film](film.md) is pre-rendered. A normal build needs neither Blender nor an emulator checkout.

## Local preview

Safari only plays video from servers that support byte-range requests, which basic file servers such as `python -m http.server` lack. Install Static Web Server once, then start it from the repository root:

```sh
cargo install --locked --no-default-features static-web-server
static-web-server
```

It reads `sws.toml` and serves `dist/` at [127.0.0.1:4173](http://127.0.0.1:4173/). The browser checks for a newer file on every load, so a rebuild shows up without clearing the cache. Opening the files directly from disk can block the WebAssembly loader.

## How it fits together

`src/main.rs` builds the `player` crate for `wasm32-unknown-unknown`, generates the browser bindings and copies the listed public assets. Keep `wasm-bindgen-cli-support` and `wasm-bindgen` pinned to matching versions. No separate binding CLI or Node installation is needed.

Each asset URL in the pages ends with a hash of the file, such as `site.css?v=37ed0c7c585802e3`. A changed file gets a new URL, so browsers never mix an old stylesheet, player or film with a new page. The fonts are loaded from `site.css` and keep plain URLs.

`src/pages.rs` renders static HTML with Maud. The navigation has three tabs: Emulator, Overview and Novem. The overview is a stack of full-window screens: the slogan with the finish picker, then Roadmap, Blog and FAQ. Each of those three shows a summary and links to its own page, which links back to the same screen. The blog posts and FAQ answers are listed once in `POSTS` and `FAQ`. Questions marked `featured` also appear on the overview. Every page loads the Rust browser module for appearance settings. The site follows the system theme until you choose light or dark. The browser remembers your choice and the camera finish selected on the overview.

Each page has its own search title, preview title and description in `Page::meta`, and its preview image in `Page::preview`. Titles pair Hesperus with LUMIX S9, because "Hesperus" alone mostly finds a poem, a town in Colorado and a spider. The canonical link, the preview tags, the structured data and `dist/sitemap.xml` need full URLs, so they start with `SITE_URL`. Change it if the site moves to another address. The preview images are 1200 × 630 JPEGs: `preview.jpg` for most pages, plus one each for the Emulator and Novem pages. Google Search ignores SVG icons, so `favicon.png` sits beside `mark.svg`.

Only the overview includes the intro. The Rust player keeps the overlay text in step with the film and opens the page through the camera's screen. The only control is Skip intro. The page opens directly with reduced motion, without scripts or WebAssembly, or if the browser blocks autoplay.

## Checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy -p player --target wasm32-unknown-unknown --locked -- -D warnings
cargo test --workspace --locked
cargo run --release --locked
```

Open the overview at the site root. The film plays once with no controls on screen. It switches finish on every beat, turns, zooms into the screen and opens the page there. Check Skip intro and Replay intro from the keyboard. With reduced motion the page opens straight away, and Replay intro still plays the film, then opens the page without the zoom. Links to `#site` or to an overview screen such as `#roadmap`, the Overview tab and every other page skip the intro, also after a refresh. Scroll through the overview: each screen fills the window and scrolling settles on one when it stops nearby. The research figure counts up from 0 % with its bar the first time it comes into view, on the overview and the Roadmap page. With reduced motion, without scripts or if the player fails to load, it shows the final figure.

## Publishing

1. In [repository settings](https://github.com/hesperus-project/hesperus-web/settings/pages), choose **Pages > Build and deployment > Source > GitHub Actions**. Use the existing workflow.
2. Push the reviewed source and assets to `main`. For a repeat deployment, run **GitHub Pages** from the Actions tab on `main`.
3. Open the URL reported by the deploy job. The default project URL is `https://hesperus-project.github.io/hesperus-web/`. Verify `emulator/`, `novem/`, `roadmap/`, `blog/`, `faq/` and the video from that address.

Google indexes a site under a project path through a URL-prefix property in [Search Console](https://search.google.com/search-console) for `https://hesperus-project.github.io/hesperus-web/`, with `sitemap.xml` submitted there. A `robots.txt` only works at the root of the host, which this repository doesn't serve. Google also shows a site name and favicon only for a whole host, so those need a custom domain or an organization site at `hesperus-project.github.io`.

[The workflow](../.github/workflows/pages.yml) runs checks and builds pull requests without publishing them. Only `dist/` is uploaded for deployment. See [GitHub's Pages configuration guide](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site).
