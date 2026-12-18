# Hesperus web roadmap

## Built locally

- [x] Generate the overview, Emulator and Novem pages in Rust.
- [x] Play a continuous camera move through six retail finishes and six rear-screen concepts at 100 BPM.
- [x] Open the page on the camera's screen and zoom into it instead of looping.
- [x] Keep the intro free of playback controls, with Skip intro and Replay intro. Open the page directly with reduced motion, without scripts or when autoplay is blocked.
- [x] Link the emulator's desktop releases and installation guide. Mark Novem as coming soon.
- [x] Prepare the GitHub Pages workflow and [publishing instructions](docs/README.md#publishing).

## Polish

All done.

## First public deployment

- [ ] Enable GitHub Actions as the Pages source, publish `main` and verify the deployment URL.
- [ ] Check direct page loads and the intro on the published site, including iOS Safari (also in Low Power Mode, which blocks autoplay) and Android Chrome.

## When the projects change

- [ ] Refresh the desktop screenshot and supported features when the emulator gains a live image.
- [ ] Replace the Novem placeholder only once the project has public code and release information. Link verified builds and support notes when available.
- [ ] Replace the concept displays with footage of Novem when it can run on the camera. Keep the [finish order and film timing](docs/film.md) in sync with the player.
