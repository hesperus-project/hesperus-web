# Camera film

`assets/hesperus.webm` (VP9) and `assets/hesperus.mp4` (H.264) hold the same silent intro: 1440 x 960, 60 fps, 432 frames (7.2 seconds), with a keyframe on every cut. It plays once. `camera.webp` is the first frame and poster. `rear.webp` is the [Novem still](#novem-still).

## Timeline

Each finish and each interface lasts one beat at 100 BPM (36 frames, 0.6 seconds). The camera never stops moving. The links open the lossless 1920 x 1200 concepts without the camera or slogan.

| Frames | Beats | Shot |
| ---: | ---: | --- |
| 0–215 | 0–5 | Descend and orbit through six finishes, one per beat. The level rear view arrives at frame 198, halfway through Jet Black |
| 199–215 | 5 | The Paranal photo lights up on the screen over frames 199–208, then the first concept fades in |
| 216–251 | 6 | [Photo](../assets/interface-01-photo.webp), `#ffcc54` |
| 252–287 | 7 | [Video](../assets/interface-02-video.webp), `#ff586a` |
| 288–323 | 8 | [Focus assist](../assets/interface-03-focus-assist.webp), `#55d9ff` |
| 324–359 | 9 | [Looks](../assets/interface-04-looks.webp), `#c098ff` |
| 360–395 | 10 | [Exposure](../assets/interface-05-exposure.webp), `#63e6af` |
| 396–431 | 11 | [Quick settings](../assets/interface-06-quick-settings.webp), `#ff8056` |

After frame 198 the view moves in slowly on the screen, which reaches 1008 x 630 pixels on the last frame.

MANY and ANY share a fixed left edge and baseline. MANY rolls down, with the next color dropping in from above as the old one exits below. ANY rolls up. Each roll spans 36 frames, centered on its cut, and never comes to a stop. The words swap in the same slot over frames 198–233 and cross at frame 216. The lowercase copy fades out over frames 198–214 and back in over frames 218–234. `player/src/lib.rs` drives both from the media clock. MANY follows the finishes, with a lighter graphite for Jet Black and no stroke. ANY follows the interface accents.

## Finishes

The model also contains custom combinations. Use only the named pairs below, never the full cross product.

| Beat | Body covering | Top and base | Model variant |
| ---: | --- | --- | ---: |
| 0 | Crimson Red | Jet Black | 3 |
| 1 | Night Blue | Jet Black | 1 |
| 2 | Dark Olive | Jet Black | 2 |
| 3 | Dark Brown | Titanium Gold | 9 |
| 4 | Smokey White | Light Silver | 7 |
| 5 | Jet Black | Jet Black | 0 |

Variant numbers are zero-based in the supplied `Lumix-S9-v3` scene. Lighting and the viewer's screen affect the apparent colors.

Panasonic references: [launch colors](https://www.panasonic.com/au/corporate/news/articles/panasonic-announces-new-lumix-s9-compact-full-frame-mirrorless-camera-for-creators.html), [silver-top finishes](https://www.panasonic.com/uk/corporate/news/articles/panasonic-announces-new-silver-top-colourways-of-its-popular-full-frame-lumix-s9-camera.html) and [Titanium Gold with dark brown accents](https://www.panasonic.com/de/corporate/presse/alle-meldungen/24-fy2025-lumix-s9-titanium-gold.html).

## Replacing the render

Use a copy of the supplied `Lumix-S9.blend` with glTF material variants enabled, and keep the model outside this repository. Hide the `Print_*` objects so no logo, product identifier or connector label appears.

The frame numbers in these steps come from the earlier 33 fps render. The 60 fps film follows the same steps and the timeline above, but its render script was not kept.

1. Render transparent Cycles frames at 3:2. Start at -28° azimuth, 20° elevation and 176 mm orthographic width. Advance 0.52° per frame through frame 45, then accelerate gradually through the remaining finishes. Reach 155.61° at frame 108 and ease through the last 24.39° to a level rear view at frame 122. Keep moving closer throughout.
2. Composite them over a dark radial stage, `#666363` in the center to `#070708` at the edges. The page is `#070708` around the film, so the frame edges disappear.
3. Project the photo onto the 67.2 x 42 mm screen as it lights up over frames 108–120. Fade in the first concept over frames 120–126. All six are mockups, not footage of working firmware.
4. Center on the screen and narrow the view from 104.38 mm at frame 126 to 96 mm at frame 233. The final display is 1008 x 630 pixels, centered in the film. `site.css` places it above the slogan at `--screen-y`. The page opens there and expands to fill the window over one beat. The clip uses half the screen dimensions in film widths (`--lcd-x: .35`, `--lcd-y: .21875`).
5. Encode both formats with a keyframe on every cut and fast start for the MP4. Keep the poster, player timing, accent colors and tests in sync with the renders.

## Novem still

`rear.webp` is a separate render of the whole camera from behind: Crimson Red with a Jet Black top (variant 3), level and orthographic, on a transparent background. Only the rear button labels from `Print_*` are shown.

1. Center the camera on the bounds of everything that renders and use a 146 mm wide frame. That leaves room around the strap eyelets, the hot shoe and the dials.
2. Render 2560 x 1520 at 64 samples with denoising and no motion blur.
3. Apply the film's tone curve, then project the [Photo](../assets/interface-01-photo.webp) concept onto the 67.2 x 42 mm screen the same way the film does.
4. Halve the size with premultiplied alpha, so the edges stay soft, and save it as lossy WebP with lossless alpha.

## Other assets

`paranal_sunset_moon_venus_CC-BY-4.0_ESO.jpg` is [Sunset view at Paranal with Moon, Venus and an AT](https://www.eso.org/public/images/yb_at_moon_venus_cc/) by ESO/Y. Beletsky ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)). The film and stills crop and color-adjust the photo and overlay the concept interfaces. The browser only needs the finished renders.

The desktop image is a WebP conversion of the [emulator's public input-test screenshot](https://github.com/hesperus-project/hesperus-emulator/blob/main/docs/images/showcase-rear.png) ([project license](https://github.com/hesperus-project/hesperus-emulator/blob/main/LICENSE)). It shows the emulator without firmware loaded.

[Geist and Geist Mono](https://github.com/vercel/geist-font/releases/tag/v1.10.0) are bundled locally under the [SIL Open Font License](../assets/OFL.txt).
