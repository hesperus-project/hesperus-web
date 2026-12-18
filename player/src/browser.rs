use super::{Overlay, overlay};
use js_sys::Array;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    Document, Element, Event, EventTarget, HtmlElement, HtmlInputElement, HtmlProgressElement,
    HtmlVideoElement, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
    MediaQueryList, ScrollBehavior, ScrollIntoViewOptions, Window,
};

type Result<T = ()> = std::result::Result<T, JsValue>;

struct Player {
    window: Window,
    body: HtmlElement,
    viewer: HtmlElement,
    site: HtmlElement,
    video: HtmlVideoElement,
    skip: HtmlElement,
    reduced: Option<MediaQueryList>,
    frame_pending: Cell<bool>,
    last_overlay: Cell<Option<Overlay>>,
    // Counts intro runs, so a late callback from an earlier run is ignored.
    run: Cell<u32>,
}

impl Player {
    fn reduced_motion(&self) -> bool {
        self.reduced.as_ref().is_some_and(MediaQueryList::matches)
    }

    fn zooming(&self) -> bool {
        self.body.get_attribute("data-intro").as_deref() == Some("zoom")
    }

    fn open_intro(self: &Rc<Self>) -> Result {
        self.run.set(self.run.get() + 1);
        self.site.set_inert(true);
        self.viewer.set_inert(false);
        self.viewer.set_hidden(false);
        self.body.set_attribute("data-intro", "")?;
        self.video.set_current_time(0.0);
        self.sync()?;
        self.play();
        Ok(())
    }

    // The intro has no play button, so open the page if the browser refuses
    // to play, as iOS does in Low Power Mode.
    fn play(self: &Rc<Self>) {
        let (player, run) = (self.clone(), self.run.get());
        let refused = move || {
            if player.run.get() == run {
                let _ = player.show_site();
            }
        };
        match self.video.play() {
            Ok(promise) => spawn_local(async move {
                if JsFuture::from(promise).await.is_err() {
                    refused();
                }
            }),
            Err(_) => refused(),
        }
    }

    fn show_site(&self) -> Result {
        if self.viewer.hidden() {
            return Ok(());
        }
        self.video.pause()?;
        self.viewer.set_hidden(true);
        self.body.remove_attribute("data-intro")?;
        self.site.set_inert(false);
        self.site.focus()
    }

    fn finish(self: &Rc<Self>) -> Result {
        if self.reduced_motion() {
            return self.show_site();
        }
        if let Some(style) = self.window.get_computed_style(&self.body)? {
            let px = |name: &str| -> Option<f64> {
                let value = style.get_property_value(name).ok()?;
                value.trim().strip_suffix("px")?.parse().ok()
            };
            if let (Some(lens), Some(cover)) = (px("--lens"), px("--cover")) {
                self.body
                    .style()
                    .set_property("--from", &format!("{:.4}", lens / cover))?;
            }
        }
        self.viewer.set_inert(true);
        self.body.set_attribute("data-intro", "zoom")?;
        // The zoom ends on animationend. This opens the page anyway if CSS animations are off.
        let (player, run) = (self.clone(), self.run.get());
        let fallback = Closure::once_into_js(move || {
            if player.run.get() == run {
                player.show_site()
            } else {
                Ok(())
            }
        });
        self.window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                fallback.unchecked_ref(),
                2400,
            )?;
        Ok(())
    }

    fn sync(self: &Rc<Self>) -> Result {
        if !self.video.paused() && !self.frame_pending.replace(true) {
            let player = self.clone();
            let next = Closure::once_into_js(move || {
                player.frame_pending.set(false);
                player.sync()
            });
            self.window.request_animation_frame(next.unchecked_ref())?;
        }
        let cue = overlay(self.video.current_time());
        if self.last_overlay.replace(Some(cue)) != Some(cue) {
            let style = self.viewer.style();
            for (name, value) in [
                ("--approach", cue.approach),
                ("--upper", cue.upper),
                ("--roll", cue.roll),
                ("--swap", f64::from(cue.swap)),
                ("--any", f64::from(cue.any)),
            ] {
                style.set_property(name, &format!("{value:.4}"))?;
            }
            style.set_property("--previous", cue.previous)?;
            style.set_property("--next", cue.next)?;
        }
        Ok(())
    }
}

fn listen(target: &EventTarget, event: &str, action: impl Fn(Event) -> Result + 'static) -> Result {
    let callback = Closure::<dyn Fn(Event) -> Result>::new(action).into_js_value();
    target.add_event_listener_with_callback(event, callback.unchecked_ref())
}

fn element(doc: &Document, id: &str) -> Result<Element> {
    doc.get_element_by_id(id)
        .ok_or_else(|| format!("Missing #{id}").into())
}

fn appearance(window: &Window, doc: &Document) -> Result {
    let root = doc.document_element().ok_or("Missing root")?;
    let storage = window.local_storage().ok().flatten();
    let theme = element(doc, "theme")?;
    let system = window.match_media("(prefers-color-scheme: dark)")?;
    let is_dark = {
        let root = root.clone();
        let system = system.clone();
        move || match root.get_attribute("data-theme").as_deref() {
            Some("dark") => true,
            Some("light") => false,
            _ => system.as_ref().is_some_and(MediaQueryList::matches),
        }
    };
    let update = {
        let theme = theme.clone();
        let is_dark = is_dark.clone();
        move || theme.set_attribute("aria-pressed", if is_dark() { "true" } else { "false" })
    };
    update()?;
    if let Some(query) = system {
        let update = update.clone();
        listen(&query, "change", move |_| update())?;
    }
    let page = root.clone();
    let preferences = storage.clone();
    listen(&theme, "click", move |_| {
        let mode = if is_dark() { "light" } else { "dark" };
        page.set_attribute("data-theme", mode)?;
        if let Some(storage) = &preferences {
            let _ = storage.set_item("hesperus.theme", mode);
        }
        update()
    })?;
    theme.remove_attribute("hidden")?;

    if let Some(finishes) = doc.get_element_by_id("finishes") {
        if let Some(id) = root.get_attribute("data-finish")
            && let Some(input) = doc.get_element_by_id(&id)
            && let Some(input) = input.dyn_ref::<HtmlInputElement>()
        {
            input.set_checked(true);
        }
        listen(&finishes, "change", move |event| {
            let input: HtmlInputElement = event.target().ok_or("Missing finish")?.dyn_into()?;
            root.set_attribute("data-finish", &input.value())?;
            if let Some(storage) = &storage {
                let _ = storage.set_item("hesperus.finish", &input.value());
            }
            Ok(())
        })?;
    }
    Ok(())
}

/// A research percentage and its bar.
struct Figure {
    bar: HtmlProgressElement,
    label: Element,
    to: f64,
    places: usize,
}

impl Figure {
    const MS: f64 = 1200.0;

    fn new(item: &Element) -> Result<Self> {
        let bar = item.query_selector("progress")?.ok_or("Missing bar")?;
        let label = item.query_selector("strong")?.ok_or("Missing figure")?;
        let text = item.get_attribute("data-count").unwrap_or_default();
        Ok(Self {
            bar: bar.dyn_into()?,
            label,
            to: text.parse().map_err(|_| "Bad figure")?,
            places: text
                .split_once('.')
                .map_or(0, |(_, decimals)| decimals.len()),
        })
    }

    fn show(&self, value: f64) {
        self.bar.set_value(value);
        let places = self.places;
        self.label
            .set_text_content(Some(&format!("{value:.places$}%")));
    }

    fn play(self, window: Window, start: Option<f64>) -> Result {
        let next = window.clone();
        let step = Closure::once_into_js(move |now: f64| {
            let start = start.unwrap_or(now);
            let t = ((now - start) / Self::MS).min(1.0);
            self.show(self.to * (1.0 - (1.0 - t).powi(3)));
            if t < 1.0 {
                self.play(window, Some(start))
            } else {
                Ok(())
            }
        });
        next.request_animation_frame(step.unchecked_ref())?;
        Ok(())
    }
}

/// Counts each research figure up from zero the first time it is mostly in view.
/// The page script hides the figures until then, unless motion is reduced.
fn research(window: &Window, doc: &Document) -> Result {
    let root = doc.document_element().ok_or("Missing root")?;
    let reduced = window
        .match_media("(prefers-reduced-motion: reduce)")?
        .is_some_and(|query| query.matches());
    let items = doc.query_selector_all(".research")?;
    if reduced || items.length() == 0 {
        return root.remove_attribute("data-count");
    }
    let view = window.clone();
    let seen = Closure::<dyn Fn(Array, IntersectionObserver) -> Result>::new(
        move |entries: Array, observer: IntersectionObserver| {
            for entry in entries.iter() {
                let entry: IntersectionObserverEntry = entry.dyn_into()?;
                if entry.is_intersecting() {
                    observer.unobserve(&entry.target());
                    Figure::new(&entry.target())?.play(view.clone(), None)?;
                }
            }
            Ok(())
        },
    )
    .into_js_value();
    let options = IntersectionObserverInit::new();
    options.set_threshold_f64(0.5);
    let observer = IntersectionObserver::new_with_options(seen.unchecked_ref(), &options)?;
    for i in 0..items.length() {
        let Some(item) = items
            .item(i)
            .and_then(|node| node.dyn_into::<Element>().ok())
        else {
            continue;
        };
        let label = item.query_selector("strong")?.ok_or("Missing figure")?;
        let text = label.text_content().unwrap_or_default();
        item.set_attribute("data-count", text.trim().trim_end_matches('%'))?;
        Figure::new(&item)?.show(0.0);
        observer.observe(&item);
    }
    Ok(())
}

#[wasm_bindgen(start)]
pub fn start() -> Result {
    let window = web_sys::window().ok_or("Missing window")?;
    let doc = window.document().ok_or("Missing document")?;
    appearance(&window, &doc)?;
    research(&window, &doc)?;
    if doc.get_element_by_id("viewer").is_none() {
        return Ok(());
    }
    let player = Rc::new(Player {
        body: doc.body().ok_or("Missing body")?,
        viewer: element(&doc, "viewer")?.dyn_into()?,
        site: element(&doc, "site")?.dyn_into()?,
        video: element(&doc, "film")?.dyn_into()?,
        skip: element(&doc, "skip")?.dyn_into()?,
        reduced: window.match_media("(prefers-reduced-motion: reduce)")?,
        frame_pending: Cell::new(false),
        last_overlay: Cell::new(None),
        run: Cell::new(0),
        window: window.clone(),
    });
    for event in ["play", "pause", "seeked"] {
        let p = player.clone();
        listen(&player.video, event, move |_| p.sync())?;
    }
    let p = player.clone();
    listen(&player.video, "ended", move |_| p.finish())?;
    let p = player.clone();
    listen(&player.site, "animationend", move |event| {
        if event.target() == event.current_target() && p.zooming() {
            p.show_site()
        } else {
            Ok(())
        }
    })?;
    let p = player.clone();
    listen(&player.skip, "click", move |event| {
        event.prevent_default();
        p.show_site()
    })?;
    let replay = element(&doc, "replay")?;
    let p = player.clone();
    listen(&replay, "click", move |_| {
        p.open_intro()?;
        p.skip.focus()
    })?;
    if let Some(query) = &player.reduced {
        let p = player.clone();
        listen(query, "change", move |_| {
            if p.reduced_motion() {
                p.show_site()
            } else {
                Ok(())
            }
        })?;
    }
    player.video.set_muted(true);
    player.viewer.set_attribute("data-ready", "")?;
    replay.remove_attribute("hidden")?;
    let hash = window.location().hash()?;
    if hash.is_empty() && !player.reduced_motion() {
        return player.open_intro();
    }
    player.viewer.set_hidden(true);
    if let Some(target) = doc.get_element_by_id(hash.trim_start_matches('#')) {
        // Jump there. The page scrolls smoothly and would otherwise animate down from the top.
        let options = ScrollIntoViewOptions::new();
        options.set_behavior(ScrollBehavior::Instant);
        target.scroll_into_view_with_scroll_into_view_options(&options);
    }
    Ok(())
}
