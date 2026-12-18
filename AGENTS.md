# Hesperus web

Start with [docs/README.md](docs/README.md) for the build and [roadmap.md](roadmap.md) for release status.

- Edit `src/pages.rs` for markup and copy, `assets/site.css` for layout, and `player/src/browser.rs` for browser behavior. Keep the application in Rust. Leave the generated `dist/` and `target/` trees out of Git.
- Keep links relative. Every page must load directly under `/hesperus-web/` and at a domain root. The site has no server-side routes. Only the canonical link, link preview tags, structured data and `sitemap.xml` use full URLs, built from `SITE_URL` in `src/pages.rs`.
- Give each page its own title and description in `Page::meta`. Link previews are 1200 × 630 JPEGs. Update them when the text or images on them change, and label interface concepts on them too.
- Keep the slogan verbatim: `customizable in MANY forms` and `moddable in ANY form`.
- Use only the [documented camera finishes](docs/film.md). When the film changes, update both encodes, `player/src/lib.rs` and the handoff values in `assets/site.css` together.
- Keep the intro free of playback controls. Skip intro must stay reachable by keyboard. With reduced motion, without scripts or WebAssembly, or when autoplay is blocked, the page must open without the film.
- Check emulator claims against the [public emulator repository](https://github.com/hesperus-project/hesperus-emulator). Keep Novem at "Coming soon" until a public release exists. Label all simulated interfaces as concepts.
- Never include firmware, keys, private captures, raw camera models or local filesystem paths in the published site. Add public assets explicitly to `ASSETS` in `src/main.rs` and link them with `Assets::url` in `src/pages.rs`, which adds the content hash.

Run the [checks](docs/README.md#checks) before handing off changes. Preview both wide and narrow layouts after changing the film or CSS.
