use maud::{DOCTYPE, Html, html};
use serde_json::{Value, json};
use std::collections::HashMap;

macro_rules! emulator_url {
    ($path:literal) => {
        concat!(
            "https://github.com/hesperus-project/hesperus-emulator",
            $path
        )
    };
}

const ORG: &str = "https://github.com/hesperus-project";
const EMULATOR: &str = emulator_url!("");
const RESEARCH_PERCENT: f32 = 87.7;
/// The published address. Canonical links, link previews and the sitemap need full URLs.
pub const SITE_URL: &str = "https://hesperus-project.github.io/hesperus-web/";
const PREVIEW_SIZE: (u32, u32) = (1200, 630);
const FINISHES: [(&str, &str); 6] = [
    ("crimson", "Crimson Red"),
    ("night", "Night Blue"),
    ("olive", "Dark Olive"),
    ("brown", "Dark Brown"),
    ("white", "Smokey White"),
    ("black", "Jet Black"),
];

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Home,
    Emulator,
    Novem,
    Roadmap,
    Blog,
    Faq,
}

pub const ALL: [Page; 6] = [
    Page::Home,
    Page::Emulator,
    Page::Novem,
    Page::Roadmap,
    Page::Blog,
    Page::Faq,
];

/// The main navigation, with the overview in the middle.
const NAV: [Page; 3] = [Page::Emulator, Page::Home, Page::Novem];

/// The overview gives each of these one screen that links to its page.
const TOPICS: [Page; 3] = [Page::Roadmap, Page::Blog, Page::Faq];

pub type Versions = HashMap<&'static str, String>;

struct Meta {
    /// The search result title, which names the site.
    title: &'static str,
    /// The link preview title. Apps show the site name beside it.
    share: &'static str,
    description: &'static str,
}

struct Assets<'a> {
    root: &'static str,
    versions: &'a Versions,
}

impl Assets<'_> {
    fn path(&self, name: &str) -> String {
        match self.versions.get(name) {
            Some(hash) => format!("assets/{name}?v={hash}"),
            None => format!("assets/{name}"),
        }
    }

    fn url(&self, name: &str) -> String {
        format!("{}{}", self.root, self.path(name))
    }

    fn absolute(&self, name: &str) -> String {
        format!("{SITE_URL}{}", self.path(name))
    }
}

impl Page {
    pub fn path(self) -> &'static str {
        match self {
            Self::Home => "",
            Self::Emulator => "emulator/",
            Self::Novem => "novem/",
            Self::Roadmap => "roadmap/",
            Self::Blog => "blog/",
            Self::Faq => "faq/",
        }
    }

    pub fn url(self) -> String {
        format!("{SITE_URL}{}", self.path())
    }

    /// How the page appears in search results and link previews.
    fn meta(self) -> Meta {
        let (title, share, description) = match self {
            Self::Home => (
                "Hesperus | Open-source LUMIX S9 emulator and firmware",
                "Open-source emulator and firmware for the LUMIX S9",
                "Run the Panasonic LUMIX S9 firmware on Windows, macOS and Linux with Hesperus Emulator. Hesperus Novem, open-source custom firmware for the S9, is coming soon.",
            ),
            Self::Emulator => (
                "Hesperus Emulator | LUMIX S9 firmware emulator",
                "Hesperus Emulator for the LUMIX S9",
                "Run the Panasonic LUMIX S9 firmware on Windows, macOS or Linux. Hesperus Emulator is an open-source hardware emulator for the S9, written in Rust.",
            ),
            Self::Novem => (
                "Hesperus Novem | LUMIX S9 custom firmware, coming soon",
                "Hesperus Novem: custom firmware for the LUMIX S9",
                "Hesperus Novem is planned open-source custom firmware for the Panasonic LUMIX S9, written from scratch. There is no build to download yet.",
            ),
            Self::Roadmap => (
                "Roadmap for the LUMIX S9 emulator and firmware | Hesperus",
                "Roadmap for the LUMIX S9 emulator and firmware",
                "Progress on Hesperus Emulator and Novem, plus what LUMIX S9 firmware updates and independent mods already unlock, such as 1080p at 120 fps and open gate.",
            ),
            Self::Blog => (
                "Blog | Hesperus for the LUMIX S9",
                "Notes on building Hesperus for the LUMIX S9",
                "Notes on building Hesperus for the LUMIX S9, from testing the camera controls in the emulator to timing the intro film.",
            ),
            Self::Faq => (
                "LUMIX S9 emulator and firmware FAQ | Hesperus",
                "LUMIX S9 emulator and firmware FAQ",
                "Answers about the LUMIX S9 emulator, the firmware and key it needs, other LUMIX models, Novem custom firmware and feature requests.",
            ),
        };
        Meta {
            title,
            share,
            description,
        }
    }

    /// The link preview image and its alt text.
    fn preview(self) -> (&'static str, &'static str) {
        match self {
            Self::Emulator => (
                "preview-emulator.jpg",
                "Hesperus Emulator showing the S9 controls and a color bar test pattern, with the text: Run the LUMIX S9 firmware on Windows, macOS and Linux.",
            ),
            Self::Novem => (
                "preview-novem.jpg",
                "Rear of an S9 with an interface concept on its screen, with the text: Hesperus Novem, open-source firmware for the LUMIX S9, coming soon.",
            ),
            _ => (
                "preview.jpg",
                "A Crimson Red S9 beside the slogan: customizable in MANY forms, moddable in ANY form.",
            ),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Home => "Overview",
            Self::Emulator => "Emulator",
            Self::Novem => "Novem",
            Self::Roadmap => "Roadmap",
            Self::Blog => "Blog",
            Self::Faq => "FAQ",
        }
    }

    /// The overview screen for a topic page, which is also where its back link goes.
    fn anchor(self) -> Option<&'static str> {
        match self {
            Self::Roadmap => Some("roadmap"),
            Self::Blog => Some("blog"),
            Self::Faq => Some("faq"),
            _ => None,
        }
    }

    fn icon(self) -> Html {
        glyph(html! {
                @match self {
                    Self::Home => {
                        path d="M4 10.2v8.3A2.5 2.5 0 0 0 6.5 21h11a2.5 2.5 0 0 0 2.5-2.5v-8.3a2.5 2.5 0 0 0-1-2l-5.5-4.2a2.5 2.5 0 0 0-3 0L5 8.2a2.5 2.5 0 0 0-1 2Z" {}
                        path d="M12 10.5Q12.52 13.68 14.9 14.2Q12.52 14.72 12 17.9Q11.48 14.72 9.1 14.2Q11.48 13.68 12 10.5Z" fill="currentColor" stroke="none" {}
                    },
                    Self::Emulator => {
                        rect x="5" y="5" width="14" height="14" rx="3" {}
                        @for angle in [0,90,180,270] {
                            path d="M8.5 2v3M12 2v3M15.5 2v3" transform=(format!("rotate({angle} 12 12)")) {}
                        }
                        path d="M12 7.5Q12.63 11.37 15.51 12Q12.63 12.63 12 16.5Q11.37 12.63 8.49 12Q11.37 11.37 12 7.5Z" fill="currentColor" stroke="none" {}
                    },
                    Self::Novem => {
                        circle cx="12" cy="12" r="9.75" {}
                        path stroke-width="1.3" d="M8.01 7.25L17.35 3.85M12 5.8L21.34 9.2M15.99 7.25L20.95 15.86M18.11 10.92L16.38 20.71M17.37 15.1L9.76 21.49M14.12 17.83L4.18 17.83M9.88 17.83L2.27 11.44M6.63 15.1L4.9 5.31M5.89 10.92L10.86 2.32" {}
                        path d="M12 7.9Q12.57 11.43 15.2 12Q12.57 12.57 12 16.1Q11.43 12.57 8.8 12Q11.43 11.43 12 7.9Z" fill="currentColor" stroke="none" {}
                    },
                    Self::Roadmap => {
                        circle cx="5" cy="18.5" r="2.5" {}
                        circle cx="19" cy="5.5" r="2.5" {}
                        path d="M7.5 18.5H17a3.25 3.25 0 0 0 0-6.5H7a3.25 3.25 0 0 1 0-6.5h9.5" {}
                    },
                    Self::Blog => {
                        rect x="3" y="2.5" width="18" height="19" rx="4" {}
                        path d="M7.5 7.5h9m-9 4.5h9m-9 4.5h5" {}
                    },
                    Self::Faq => {
                        path d="M8 19.5 4 22v-5.2A8 8 0 0 1 2 11c0-5 4-9 10-9s10 4 10 9-4 9-10 9q-2 0-4-.5Z" {}
                        path d="M9.3 8a2.8 2.8 0 1 1 4.2 2.5Q12 11.3 12 13m0 3h.01" {}
                    },
                }
        })
    }
}

struct Post {
    id: &'static str,
    title: &'static str,
    date: &'static str,
    shown: &'static str,
    image: &'static str,
    size: (u32, u32),
    alt: &'static str,
    summary: &'static str,
    body: fn(&Assets) -> Html,
}

const POSTS: [Post; 2] = [
    Post {
        id: "color-bars",
        title: "Why the S9 shows color bars",
        date: "2026-12-16",
        shown: "Dec 16, 2026",
        image: "emulator.webp",
        size: (1600, 1000),
        alt: "Color bars on the S9 monitor beside the emulator's input log",
        summary: "Without firmware, the emulator shows a test pattern. The dials and the monitor still respond, so you can test them.",
        body: color_bars,
    },
    Post {
        id: "camera-intro",
        title: "Six finishes in six beats",
        date: "2026-12-16",
        shown: "Dec 16, 2026",
        image: "camera.webp",
        size: (1440, 960),
        alt: "The Crimson Red S9 in the first frame of the intro",
        summary: "The intro is silent, but its cuts follow a beat, from the six camera finishes to the six interface concepts.",
        body: camera_intro,
    },
];

struct Question {
    question: &'static str,
    answer: &'static str,
    /// Label and target. Site paths are relative to the site root.
    links: &'static [(&'static str, &'static str)],
    /// Also answered on the overview.
    featured: bool,
}

struct QuestionGroup {
    title: &'static str,
    link: Option<(&'static str, &'static str)>,
    questions: &'static [Question],
}

const FAQ: [QuestionGroup; 3] = [
    QuestionGroup {
        title: "Using the emulator",
        link: Some(("Get Hesperus Emulator", "emulator/")),
        questions: &[
            Question {
                question: "Why build an emulator first?",
                answer: "It lets us test changes on a computer before trying them on a camera. The emulator runs the S9's own firmware, so the firmware itself draws the menus and responds to the controls.",
                links: &[],
                featured: false,
            },
            Question {
                question: "Do I need an S9 to try it?",
                answer: "You can try the controls and move the monitor without a camera. To boot the S9 menus, you'll need firmware and a decryption key from your own camera. Neither comes with the emulator.",
                links: &[("Installation guide", emulator_url!("#installation"))],
                featured: true,
            },
            Question {
                question: "Why do I see color bars instead of a picture?",
                answer: "The bars are a test pattern that appears when no firmware is loaded. With firmware, you can open the menus and see shooting information in live view. The emulator can't produce a live image or take a photo yet.",
                links: &[("Try the input test", "blog/#color-bars")],
                featured: false,
            },
            Question {
                question: "Will it work with the S5 II or S5 IIX?",
                answer: "Hesperus currently targets the LUMIX S9 only. Other models would need their own hardware research and testing, even if they share parts with the S9.",
                links: &[],
                featured: true,
            },
        ],
    },
    QuestionGroup {
        title: "Novem firmware",
        link: Some(("See the roadmap", "roadmap/")),
        questions: &[
            Question {
                question: "Can I install Novem on my camera?",
                answer: "Not yet. Novem is the custom firmware we plan to write after the emulator reaches its major milestones. The screens in the intro are interface concepts. The desktop download is the emulator.",
                links: &[],
                featured: true,
            },
            Question {
                question: "What does background sync mean?",
                answer: "Imagine taking another shot while the previous one transfers to your phone. The goal is to keep copying photos and videos in the background without interrupting shooting.",
                links: &[],
                featured: false,
            },
            Question {
                question: "Will I be able to change what the rear wheel does?",
                answer: "We plan to let you remap buttons and dials or disable the rear wheel. Using a lens ring for exposure compensation is a separate request. Support for specific lenses is still an open question.",
                links: &[],
                featured: false,
            },
            Question {
                question: "What about false color, HEIF and gyro data?",
                answer: "Photographers have asked for false color to check exposure, HEIF photos and gyro data for stabilizing video in Gyroflow. These are community requests. We haven't confirmed which ones Novem can support.",
                links: &[],
                featured: false,
            },
            Question {
                question: "Can the S9 already record 1080p at 120 fps?",
                answer: "Yes. Panasonic added that option to MP4 (Lite) in firmware 2.1. You don't need Novem for it.",
                links: &[(
                    "Compare official and unofficial recording modes",
                    "roadmap/#s9-unlocks",
                )],
                featured: false,
            },
        ],
    },
    QuestionGroup {
        title: "Getting involved",
        link: None,
        questions: &[
            Question {
                question: "Is the emulator open source?",
                answer: "Yes. The Rust source is on GitHub under the GPL 3.0 or later. Panasonic's firmware isn't part of the repository.",
                links: &[("Browse the source", EMULATOR)],
                featured: true,
            },
            Question {
                question: "How can I suggest a feature or report a bug?",
                answer: "For a feature request, describe what you're trying to do with the S9. For an emulator bug, include your operating system, emulator version and steps to reproduce it. Keep firmware, keys and private captures out of public reports.",
                links: &[
                    ("Emulator issues", emulator_url!("/issues")),
                    (
                        "S9 discussion on Reddit",
                        "https://www.reddit.com/r/LumixS9/comments/1ygxcwj/",
                    ),
                ],
                featured: false,
            },
        ],
    },
];

fn glyph(shapes: Html) -> Html {
    html! {
        svg.glyph viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
            (shapes)
        }
    }
}

pub fn render(page: Page, versions: &Versions) -> Html {
    let root = if page == Page::Home { "./" } else { "../" };
    let assets = Assets { root, versions };
    let meta = page.meta();
    let (image, alt) = page.preview();
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (meta.title) }
                meta name="description" content=(meta.description);
                link rel="canonical" href=(page.url());
                meta name="robots" content="max-image-preview:large";
                meta property="og:type" content="website";
                meta property="og:site_name" content="Hesperus";
                meta property="og:title" content=(meta.share);
                meta property="og:description" content=(meta.description);
                meta property="og:url" content=(page.url());
                meta property="og:image" content=(assets.absolute(image));
                meta property="og:image:type" content="image/jpeg";
                meta property="og:image:width" content=(PREVIEW_SIZE.0);
                meta property="og:image:height" content=(PREVIEW_SIZE.1);
                meta property="og:image:alt" content=(alt);
                meta name="twitter:card" content="summary_large_image";
                meta name="color-scheme" content="light dark";
                script {
                    "try { for (const key of ['theme','finish']) { const value = localStorage.getItem('hesperus.' + key); if (value) document.documentElement.dataset[key] = value; } } catch {}"
                    // The player counts the research figures up from zero, so they start hidden.
                    "if (!matchMedia('(prefers-reduced-motion: reduce)').matches) document.documentElement.dataset.count = '';"
                }
                // Google Search needs a bitmap icon. Browsers that read SVG take the one after it.
                link rel="icon" type="image/png" sizes="96x96" href=(assets.url("favicon.png"));
                link rel="icon" type="image/svg+xml" href=(assets.url("mark.svg"));
                link rel="apple-touch-icon" href=(assets.url("apple-touch-icon.png"));
                link rel="preload" as="font" type="font/woff2" href=(format!("{root}assets/geist.woff2")) crossorigin;
                link rel="stylesheet" href=(assets.url("site.css"));
                script type="module" {
                    (format!("try {{ const module = await import('{}'); await module.default({{ module_or_path: '{}' }}); }} catch {{ document.getElementById('viewer')?.remove(); delete document.documentElement.dataset.count; }}", assets.url("player.js"), assets.url("player_bg.wasm")))
                }
                @if let Some(data) = structured_data(page, &assets) {
                    script type="application/ld+json" {
                        // XSS-SAFETY: the JSON comes from constants in this file. Escaping "<"
                        // keeps any "</script>" in a string from closing the tag.
                        (Html::from_already_escaped(data.to_string().replace('<', "\\u003c")))
                    }
                }
            }
            body {
                @if page == Page::Home {
                    (viewer(&assets))
                }
                #site tabindex="-1" {
                    .page { (site(page, &assets)) }
                }
            }
        }
    }
}

/// Schema.org data for search engines. It repeats facts that the page shows.
fn structured_data(page: Page, assets: &Assets) -> Option<Value> {
    let publisher = json!({ "@type": "Organization", "name": "Hesperus", "url": SITE_URL });
    let data = match page {
        Page::Home => json!({
            "@context": "https://schema.org",
            "@graph": [
                {
                    "@type": "WebSite",
                    "name": "Hesperus",
                    "alternateName": "Hesperus Project",
                    "url": SITE_URL,
                    "inLanguage": "en",
                },
                {
                    "@type": "Organization",
                    "name": "Hesperus",
                    "url": SITE_URL,
                    "logo": assets.absolute("apple-touch-icon.png"),
                    "sameAs": [ORG],
                },
            ],
        }),
        Page::Emulator => json!({
            "@context": "https://schema.org",
            "@type": "SoftwareApplication",
            "name": "Hesperus Emulator",
            "description": page.meta().description,
            "url": page.url(),
            "applicationCategory": "DeveloperApplication",
            "operatingSystem": "Windows, macOS, Linux",
            "downloadUrl": format!("{EMULATOR}/releases/latest"),
            "license": "https://spdx.org/licenses/GPL-3.0-or-later.html",
            "isAccessibleForFree": true,
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "EUR" },
            "screenshot": assets.absolute("emulator.webp"),
            "publisher": publisher,
        }),
        Page::Blog => json!({
            "@context": "https://schema.org",
            "@type": "Blog",
            "name": "Hesperus blog",
            "url": page.url(),
            "blogPost": POSTS.iter().map(|post| json!({
                "@type": "BlogPosting",
                "headline": post.title,
                "description": post.summary,
                "datePublished": post.date,
                "url": format!("{}#{}", page.url(), post.id),
                "image": assets.absolute(post.image),
                "author": publisher,
            })).collect::<Vec<_>>(),
        }),
        _ => return None,
    };
    Some(data)
}

/// Lists every page by its full URL.
pub fn sitemap() -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for page in ALL {
        xml.push_str(&format!("  <url><loc>{}</loc></url>\n", page.url()));
    }
    xml.push_str("</urlset>\n");
    xml
}

fn site(page: Page, assets: &Assets) -> Html {
    let root = assets.root;
    let overview = format!("{root}#site");
    // Roadmap, Blog and FAQ open from the overview, so its tab stays marked there.
    let current = |item: Page| {
        if item == page {
            Some("page")
        } else if item == Page::Home && page.anchor().is_some() {
            Some("true")
        } else {
            None
        }
    };
    html! {
                a.skip href="#main" { "Skip to content" }
                header {
                    .wrap.masthead {
                        a.brand href=(&overview) {
                            img src=(assets.url("mark.svg")) width="40" height="40" alt="";
                            "Hesperus"
                        }
                        nav aria-label="Main" {
                            @for item in NAV {
                                @let url = if item == Page::Home { overview.clone() } else { format!("{root}{}", item.path()) };
                                a href=(url) aria-current=[current(item)] {
                                    (item.icon()) (item.label())
                                }
                            }
                        }
                        .tools {
                            button #theme type="button" aria-label="Dark mode" hidden {
                                svg viewBox="0 0 24 24" width="22" height="22" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none" aria-hidden="true" {
                                    path.moon d="M20.9 14.2A9.2 9.2 0 0 1 9.8 3.1a9 9 0 1 0 11.1 11.1Z" {}
                                    g.sun {
                                        circle cx="12" cy="12" r="4.5" {}
                                        @for angle in (0..360).step_by(45) {
                                            path d="M12 1.7v2.5" transform=(format!("rotate({angle} 12 12)")) {}
                                        }
                                    }
                                }
                            }
                            a.github href=(ORG) aria-label="Hesperus on GitHub" {
                                span { "GitHub" } (external())
                            }
                        }
                    }
                }
                main.wrap #main {
                    @if let Some(anchor) = page.anchor() {
                        a.back href=(format!("../#{anchor}")) {
                            svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
                                path d="M10 3 5 8l5 5" {}
                            }
                            "Overview"
                        }
                    }
                    @match page {
                        Page::Home => (home(assets)),
                        Page::Emulator => (emulator(assets)),
                        Page::Novem => (novem(assets)),
                        Page::Roadmap => (roadmap()),
                        Page::Blog => (blog(assets)),
                        Page::Faq => (faq()),
                    }
                }
                footer.wrap {
                    p { "Hesperus is an independent project, unaffiliated with Panasonic." }
                    a href=(format!("{ORG}/hesperus-web")) { "Website source" (external()) }
                }
    }
}

fn external() -> Html {
    html! {
        svg.external width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true" {
            path d="M3 13 13 3M3.5 3H13v9.5" {}
        }
    }
}

fn forward() -> Html {
    html! {
        svg.forward width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
            path d="M2.5 8h11M9 3.5 13.5 8 9 12.5" {}
        }
    }
}

/// A site path or a full URL. Full URLs get the external icon.
fn link(label: &str, href: &str, root: &str) -> Html {
    html! {
        @if href.starts_with("https://") {
            a.text-link href=(href) { (label) (external()) }
        } @else {
            a.text-link href=(format!("{root}{href}")) { (label) }
        }
    }
}

fn home(assets: &Assets) -> Html {
    let root = assets.root;
    html! {
        .hero.screen {
            .intro {
                h1.slogan { (slogan()) }
                p.lead { "Open-source emulation and custom firmware for the " strong { "LUMIX S9" } "." }
                button #replay hidden {
                    svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
                        path d="M3.5 12a8.5 8.5 0 1 0 2.49-6.01L4 8M4 4v4h4" {}
                        path d="M10.6 9.4v5.2l4.2-2.6Z" fill="currentColor" {}
                    }
                    "Replay intro"
                }
            }
            fieldset #finishes {
                legend.visually-hidden { "Camera finish and site accent" }
                @for (id, name) in FINISHES {
                    label {
                        input type="radio" name="finish" value=(id) id=(id) checked[id == "crimson"];
                        span.swatch {}
                        span.visually-hidden { (name) }
                        img src=(assets.url(&format!("{id}.webp"))) width="1280" height="760" alt="" fetchpriority=[(id != "crimson").then_some("low")];
                    }
                }
            }
            a.next href="#roadmap" {
                "Roadmap, blog and FAQ"
                svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" {
                    path d="m3 6 5 5 5-5" {}
                }
            }
        }
        @for topic in TOPICS {
            @let id = topic.anchor().unwrap_or_default();
            section.screen.topic #(id) aria-labelledby=(format!("{id}-title")) {
                .topic-head {
                    h2 #(format!("{id}-title")) { (topic.label()) }
                    p.lead {
                        @match topic {
                            Page::Roadmap => "The emulator already runs the S9 firmware. Novem starts once the emulator reaches its major milestones.",
                            Page::Blog => "Notes on building Hesperus, from testing the S9 controls in the emulator to timing the camera intro.",
                            _ => "Answers about running the emulator, supported cameras, Novem and feature requests.",
                        }
                    }
                }
                .topic-body {
                    @match topic {
                        Page::Roadmap => (roadmap_summary(root)),
                        Page::Blog => (blog_summary(assets)),
                        _ => (faq_summary(root)),
                    }
                }
                a.button.more href=(format!("{root}{}", topic.path())) {
                    @match topic {
                        Page::Roadmap => "See the full roadmap",
                        Page::Blog => "Read the blog",
                        _ => "See all questions",
                    }
                    (forward())
                }
            }
        }
    }
}

fn roadmap_summary(root: &str) -> Html {
    html! {
        .panel.research {
            h3 #research-summary {
                (glyph(html! {
                    circle cx="10" cy="10" r="7.5" {}
                    path d="M15.5 15.5 22 22M6 10h2l1.5-3.5 2 7L13 10h1" {}
                }))
                "Original S9 firmware research"
            }
            strong aria-hidden="true" { (RESEARCH_PERCENT) "%" }
            progress aria-labelledby="research-summary" value=(RESEARCH_PERCENT) max="100" { (RESEARCH_PERCENT) "%" }
        }
        @for project in [Page::Emulator, Page::Novem] {
            a.project.novem[project == Page::Novem] href=(format!("{root}{}", project.path())) {
                .project-icon { (project.icon()) }
                div {
                    h3 { "Hesperus " (project.label())
                        span.badge { @if project == Page::Novem { "Coming soon" } @else { "Available now" } }
                    }
                    p { @if project == Page::Emulator { "Run the S9 on your desktop." } @else { "Firmware written from scratch." } }
                }
                svg.arrow viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true" {
                    path d="m9 5 7 7-7 7" stroke-linecap="round" stroke-linejoin="round" {}
                }
            }
        }
        p.later { "Also planned: browser controls over USB-C and an Android companion app." }
    }
}

fn blog_summary(assets: &Assets) -> Html {
    let root = assets.root;
    html! {
        .posts {
            @for post in &POSTS {
                a.post href=(format!("{root}blog/#{}", post.id)) {
                    img src=(assets.url(post.image)) width=(post.size.0) height=(post.size.1) loading="lazy" alt="";
                    div {
                        time datetime=(post.date) { (post.shown) }
                        h3 { (post.title) }
                        p { (post.summary) }
                    }
                }
            }
        }
    }
}

fn faq_summary(root: &str) -> Html {
    html! {
        .panel.faq {
            @for (i, question) in FAQ.iter().flat_map(|group| group.questions).filter(|q| q.featured).enumerate() {
                (answer(question, root, i == 0))
            }
        }
    }
}

fn answer(question: &Question, root: &str, open: bool) -> Html {
    html! {
        details open[open] {
            summary { (question.question) }
            p { (question.answer) }
            @for &(label, href) in question.links {
                (link(label, href, root))
            }
        }
    }
}

fn slogan() -> Html {
    html! {
        @for (start, word, end) in [("customizable", "MANY", "forms"), ("moddable", "ANY", "form")] {
            span {
                span.lower { (start) } " "
                span.ending {
                    span.lower { "in" } " "
                    em data-roll=(word) { span { (word) } }
                    " " span.lower { (end) }
                }
            }
        }
    }
}

fn viewer(assets: &Assets) -> Html {
    html! {
        figure #viewer aria-label="S9 design film" {
            .frame {
                video #film width="1440" height="960" muted playsinline preload="none" poster=(assets.url("camera.webp")) aria-describedby="synopsis" {
                    source src=(assets.url("hesperus.webm")) type="video/webm";
                    source src=(assets.url("hesperus.mp4")) type="video/mp4";
                }
            }
            figcaption #synopsis .visually-hidden {
                "An S9 turns through six finishes. As the view moves in on the rear screen, customizable in MANY forms changes to moddable in ANY form. The screen shows a sunset at Paranal by ESO/Y. Beletsky and six interface concepts before this page opens."
            }
            .film-head {
                .brand { img src=(assets.url("mark.svg")) width="40" height="40" alt=""; "Hesperus" }
                a #skip href="#site" {
                    "Skip intro"
                    svg width="16" height="16" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true" {
                        path d="M2 2 11 8 2 14ZM12 2h2v12h-2Z" {}
                    }
                }
            }
            p.slogan aria-hidden="true" { (slogan()) }
            p.concept aria-hidden="true" { "Interface concept" span { "Photo: ESO/Y. Beletsky" } }
            #loading role="progressbar" aria-label="Loading the intro" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0" {
                .ring {
                    svg viewBox="0 0 48 48" width="56" height="56" aria-hidden="true" {
                        circle cx="24" cy="24" r="21" pathLength="100" {}
                        circle.fill cx="24" cy="24" r="21" pathLength="100" {}
                    }
                    span aria-hidden="true" { "0%" }
                }
                "Loading the intro"
            }
        }
    }
}

fn emulator(assets: &Assets) -> Html {
    html! {
        .detail {
            .intro {
                h1 { "Hesperus" br; "Emulator" }
                p.lead { "A hardware emulator for the LUMIX S9, written in Rust. Run the camera's own firmware on Windows, macOS or Linux." }
                .actions {
                    a.button href=(format!("{EMULATOR}/releases/latest")) { "Download emulator" (external()) }
                    a.text-link href=(EMULATOR) { "Source code" (external()) }
                }
            }
            figure {
                img.desktop src=(assets.url("emulator.webp")) alt="Hesperus Emulator desktop window showing the S9 rear and top controls, a color bar test pattern and the machine state panel" width="1600" height="1000";
                figcaption { "Input test with no firmware loaded" }
            }
        }
        section.notes aria-label="Using the emulator" {
            div {
                h2 { "What works" }
                p { "Turn the dials, use the touch screen and change settings in the camera menus. The emulator reaches the live view information screen, but it doesn't produce a camera image yet." }
            }
            div {
                h2 { "Before you start" }
                p { "You'll need the firmware and decryption key from your own camera. Neither is included. " a.text-link href=(format!("{EMULATOR}#installation")) { "Installation guide" (external()) } }
            }
        }
    }
}

fn novem(assets: &Assets) -> Html {
    html! {
        .detail.novem {
            .intro {
                h1 { "Hesperus" br; "Novem" }
                p.lead { "An open-source firmware project for the LUMIX S9. Novem will be written from scratch." }
                p.status { span.badge { "Coming soon" } " There is no firmware build to download yet." }
                a.text-link href="../emulator/" { "Explore Hesperus Emulator" (external()) }
            }
            figure {
                img src=(assets.url("rear.webp")) alt="Rear of an S9 showing the Moon and Venus above Paranal at sunset" width="1280" height="760";
                figcaption { "Interface concept, not running firmware. " a.text-link href="../blog/#camera-intro" { "Photo: ESO/Y. Beletsky" } }
            }
        }
    }
}

fn roadmap() -> Html {
    html! {
        h1.section-title { "Roadmap" }
        section.entry.research {
            h2 #research-title {
                (glyph(html! {
                    circle cx="10" cy="10" r="7.5" {}
                    path d="M15.5 15.5 22 22M6 10h2l1.5-3.5 2 7L13 10h1" {}
                }))
                "Original S9 firmware research"
            }
            strong aria-hidden="true" { (RESEARCH_PERCENT) "%" }
            progress aria-labelledby="research-title" value=(RESEARCH_PERCENT) max="100" { (RESEARCH_PERCENT) "%" }
        }
        section.entry {
            div {
                h2 { (Page::Emulator.icon()) "Hesperus Emulator" }
                p { "Test changes on a desktop first. The goal is to predict how a real S9 will respond before trying a modification on the camera." }
                a.text-link href=(format!("{EMULATOR}/blob/main/docs/roadmap.md")) { "Emulator roadmap on GitHub" (external()) }
            }
            ol.milestones {
                li {
                    h3 { "Available now" }
                    p { "The S9 firmware boots and responds to the dials, buttons and touch screen. You can change settings and open live view, but the screen only shows shooting information. There's no picture yet." }
                }
                li {
                    h3 { "Next: the first photo" }
                    p { "Feed live view with frames from a file, a webcam or a simulated scene. The goal is to press the shutter and find both a JPEG and a raw RW2 file on the virtual SD card." }
                }
                li {
                    h3 { "Later: video and connections" }
                    p { "Record video with sound, add USB and HDMI support, and connect to LUMIX Lab over Wi-Fi and Bluetooth." }
                }
            }
        }
        section.entry {
            div {
                h2 { (Page::Novem.icon()) "Hesperus Novem" }
                p { span.badge { "Coming soon" } }
                p { "Once the emulator reaches its major milestones, we'll start writing open-source firmware for the S9 from scratch. These are our goals. There's no public build yet." }
                a.text-link href="../novem/" { "See the interface concept" }
            }
            ul.goals {
                li {
                    h3 { "Menus and controls" }
                    p { "Switch between simple and advanced menus, make live view text easier to read and let you disable the rear wheel. Remap buttons and dials, rearrange menus and choose a theme." }
                }
                li {
                    h3 { "Recording modes" }
                    p { "Test which recording limits we can lift, including whether more modes can support 1080p at 120 fps." }
                }
                li {
                    h3 { "Film and paper simulation" }
                    p { "Pick a film stock and printing paper in the camera. Model grain, halation, DIR couplers, film and print bases, and glare in the finished image." }
                }
                li {
                    h3 { "Noise and autofocus" }
                    p { "Test a different approach to noise reduction and improve autofocus and AI subject recognition." }
                }
                li {
                    h3 { "Accessories and flash sync" }
                    p { "Expand Wi-Fi, Bluetooth and USB support. Test whether a USB hub can connect power, an external drive and a flash at the same time. Try synchronizing a flash over Wi-Fi." }
                }
                li {
                    h3 { "Background transfers" }
                    p { "Keep photos and videos in sync while you shoot." }
                }
                li { h3 { "Secret bonus" } }
            }
        }
        section.entry {
            h2 {
                (glyph(html! {
                    rect x="2" y="3.5" width="20" height="17" rx="3" {}
                    path d="M2 9h20M6 6.3h.1M9 6.3h.1M8 14.8h8M11 12.6V17" {}
                }))
                "Browser controls"
            }
            p { "Connect the S9 over USB-C to control the camera and update its firmware from a browser." }
        }
        section.entry {
            h2 {
                (glyph(html! {
                    rect x="5.5" y="1.5" width="13" height="21" rx="3.5" {}
                    path d="M10 4.5h4M10.5 19.5h3" {}
                }))
                "Android app"
            }
            p { "Build a dedicated Android companion app for the S9." }
        }
        section.entry #s9-unlocks {
            div {
                h2 {
                    (glyph(html! {
                        rect x="4" y="10.5" width="16" height="11" rx="3" {}
                        path d="M8 10.5V7a4.5 4.5 0 0 1 9-.5M12 15v2.5" {}
                    }))
                    "What's already unlocked on the S9?"
                }
                p { "These results come from Panasonic and independent developers, not from Novem." }
            }
            ul.goals {
                li {
                    h3 { "Panasonic firmware" }
                    p { "Version 2.1 added 1080p at 120 fps and 4K at 60 fps to MP4 (Lite). Version 2.0 added wired transfers in LUMIX Lab and support for grain and color noise in photo LUTs." }
                    a.text-link href="https://shop.panasonic.com/pages/lumix-firmware-update-new-2026" { "Panasonic release notes" (external()) }
                }
                li {
                    h3 { "Unofficial recording modes" }
                    p { "The lumix-s9-mod project reports internal ProRes recording, All-Intra menu options and 3K open gate at 100p. It also reports a way to turn off noise reduction and sharpening. These modifications are experimental." }
                    a.text-link href="https://www.cined.com/lumix-s9-firmware-mod-adds-internal-prores-and-full-frame-open-gate-at-100p/" { "CineD's coverage" (external()) }
                }
                li {
                    h3 { "Full-width video" }
                    p { "The Magic Lumix developer reports 3K CinemaScope at 120p with audio and 6K XPan at 48p. Both use the full sensor width in a widescreen crop." }
                    a.text-link href="https://www.eoshd.com/news/magic-lumix-pro-update-open-gate-48p-arri-log-c3-prores-coming-to-the-s9-and-s5-ii/" { "Magic Lumix developer update" (external()) }
                }
            }
        }
    }
}

fn blog(assets: &Assets) -> Html {
    html! {
        h1.section-title { "Blog" }
        @for post in &POSTS {
            article.entry #(post.id) {
                img src=(assets.url(post.image)) width=(post.size.0) height=(post.size.1) alt=(post.alt);
                div {
                    h2 { a href=(format!("#{}", post.id)) { (post.title) } }
                    time datetime=(post.date) { (post.shown) }
                    ((post.body)(assets))
                }
            }
        }
    }
}

fn color_bars(_: &Assets) -> Html {
    html! {
        p { "Open the emulator without firmware and you'll see a test pattern. Try turning the front dial one click. The bars stay put, but the dial position changes in the side panel and a new entry appears in the event log." }
        p { "You can test the monitor this way, too. Press M to step through the hinge positions, or drag the screen out to the side and tilt it. The bars follow the screen as it turns." }
        a.text-link href="../emulator/" { "Try Hesperus Emulator" }
    }
}

fn camera_intro(assets: &Assets) -> Html {
    html! {
        p { "The intro is silent, but every cut lands on a beat. The film runs at 60 frames per second to a tempo of 100 beats per minute, so each beat lasts exactly 36 frames. Twelve beats make 7.2 seconds." }
        p { "The first six beats show the six finishes, one each. The view never stops. It starts above the front of the Crimson Red camera, drops to eye level and circles to the back, reaching the rear screen halfway through Jet Black. Then the Paranal photo lights up on the screen." }
        p { "The last six beats show the six interface concepts while the view keeps moving in. MANY takes its color from the camera body and rolls to the next one at every cut. With the first concept, customizable in MANY forms becomes moddable in ANY form, and ANY takes the accent color of each interface. The film ends on Quick settings, and the page opens out of the camera's screen." }
        p { "View each interface concept at full size:" }
        .interface-links {
            @for (label, file) in [
                ("Photo", "interface-01-photo.webp"),
                ("Video", "interface-02-video.webp"),
                ("Focus assist", "interface-03-focus-assist.webp"),
                ("Looks", "interface-04-looks.webp"),
                ("Exposure", "interface-05-exposure.webp"),
                ("Quick settings", "interface-06-quick-settings.webp"),
            ] {
                a.text-link href=(assets.url(file)) { (label) }
            }
        }
        p {
            "We cropped " a.text-link href="https://www.eso.org/public/images/yb_at_moon_venus_cc/" { "Sunset view at Paranal with Moon, Venus and an AT" }
            " by ESO/Y. Beletsky, adjusted the colors and added the camera graphics. The photo is licensed under "
            a.text-link href="https://creativecommons.org/licenses/by/4.0/" { "CC BY 4.0" } "."
        }
        a.text-link href="../#blog" { "Back to the overview" }
    }
}

fn faq() -> Html {
    html! {
        h1.section-title { "FAQ" }
        @for (i, group) in FAQ.iter().enumerate() {
            section.entry.faq {
                div {
                    h2 { (group.title) }
                    @if let Some((label, href)) = group.link {
                        (link(label, href, "../"))
                    }
                }
                div {
                    @for (j, question) in group.questions.iter().enumerate() {
                        (answer(question, "../", i == 0 && j == 0))
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(page: Page) -> String {
        render(page, &Versions::new()).into_string()
    }

    fn root(page: Page) -> &'static str {
        if page == Page::Home { "./" } else { "../" }
    }

    #[test]
    fn links_work_below_a_pages_project_path() {
        for page in ALL {
            let html = plain(page);
            let root = root(page);
            for dest in NAV {
                let path = if dest == Page::Home {
                    "#site"
                } else {
                    dest.path()
                };
                assert!(html.contains(&format!("href=\"{root}{path}\"")));
            }
            assert!(!html.contains("href=\"/") && !html.contains("src=\"/"));
            assert_eq!(html.matches("aria-current=").count(), 1);
            assert!(html.contains("player.js") && html.contains("id=\"theme\""));
            assert_eq!(html.contains("id=\"viewer\""), page == Page::Home);
        }
    }

    #[test]
    fn the_overview_sits_between_the_two_projects() {
        for page in ALL {
            let html = plain(page);
            let start = html.find("<nav").unwrap();
            let nav = &html[start..html[start..].find("</nav>").unwrap() + start];
            assert_eq!(nav.matches("<a ").count(), 3);
            let at = |label: &str| nav.find(&format!("{label}</a>")).unwrap();
            assert!(at("Emulator") < at("Overview") && at("Overview") < at("Novem"));
            let tab = &nav[nav[..at("Overview")].rfind("<a ").unwrap()..at("Overview")];
            let marked = match page {
                Page::Home => "aria-current=\"page\"",
                Page::Emulator | Page::Novem => "aria-current",
                _ => "aria-current=\"true\"",
            };
            assert_eq!(
                tab.contains(marked),
                !matches!(page, Page::Emulator | Page::Novem)
            );
        }
    }

    #[test]
    fn each_overview_topic_opens_its_page_and_back() {
        let home = plain(Page::Home);
        for topic in TOPICS {
            let id = topic.anchor().unwrap();
            assert!(home.contains(&format!("id=\"{id}\"")));
            assert!(home.contains(&format!("href=\"./{}\"", topic.path())));
            assert!(plain(topic).contains(&format!("href=\"../#{id}\"")));
        }
    }

    #[test]
    fn every_fragment_link_has_a_target() {
        let pages: Vec<(Page, String)> = ALL.iter().map(|&p| (p, plain(p))).collect();
        let mut checked = 0;
        for (page, html) in &pages {
            for part in html.split("href=\"").skip(1) {
                let href = &part[..part.find('"').unwrap()];
                let Some((path, id)) = href.split_once('#') else {
                    continue;
                };
                if href.starts_with("https://") {
                    continue;
                }
                let target = match path.strip_prefix(root(*page)) {
                    Some(rest) => ALL.into_iter().find(|p| p.path() == rest).unwrap(),
                    None if path.is_empty() => *page,
                    None => panic!("{href}"),
                };
                let html = &pages.iter().find(|(p, _)| *p == target).unwrap().1;
                assert!(html.contains(&format!("id=\"{id}\"")), "{href}");
                checked += 1;
            }
        }
        assert!(checked > 20);
    }

    #[test]
    fn the_overview_answers_the_featured_questions() {
        let (home, faq) = (plain(Page::Home), plain(Page::Faq));
        let questions = FAQ.iter().flat_map(|group| group.questions);
        assert_eq!(questions.clone().filter(|q| q.featured).count(), 4);
        for question in questions {
            let summary = html! { summary { (question.question) } }.into_string();
            assert!(faq.contains(&summary));
            assert_eq!(home.contains(&summary), question.featured);
        }
    }

    #[test]
    fn the_research_figure_is_final_without_the_player() {
        for page in [Page::Home, Page::Roadmap] {
            let html = plain(page);
            let figure = format!("{RESEARCH_PERCENT}%");
            assert!(html.contains(&format!("<strong aria-hidden=\"true\">{figure}</strong>")));
            assert!(html.contains(&format!("value=\"{RESEARCH_PERCENT}\"")));
            // A failed player load must show the figure again.
            assert!(html.contains("delete document.documentElement.dataset.count"));
        }
    }

    #[test]
    fn the_blog_matches_the_film() {
        let blog = plain(Page::Blog);
        assert!(blog.contains("60 frames per second") && blog.contains("100 beats per minute"));
        assert!(!blog.contains("33 frames") && !blog.contains("110 beats"));
        assert!(
            blog.contains("customizable in MANY forms") && blog.contains("moddable in ANY form")
        );
    }

    #[test]
    fn film_precedes_the_page_and_never_loops() {
        let html = plain(Page::Home);
        assert!(html.find("id=\"film\"").unwrap() < html.find("id=\"site\"").unwrap());
        assert!(html.contains("muted playsinline"));
        assert!(!html.contains(" loop"));
        assert!(html.contains("href=\"#site\""));
    }

    #[test]
    fn the_intro_has_no_playback_controls() {
        let versions = Versions::new();
        let intro = viewer(&Assets {
            root: "./",
            versions: &versions,
        })
        .into_string();
        assert!(!intro.contains("controls"));
        assert!(!intro.contains("<button") && !intro.contains("<input"));
        assert_eq!(intro.matches("<a ").count(), 1);
        assert!(intro.contains("data-roll=\"MANY\"") && intro.contains("data-roll=\"ANY\""));
    }

    #[test]
    fn each_interface_has_a_full_size_review_link() {
        let blog = plain(Page::Blog);
        let screens = crate::ASSETS.iter().filter(|f| f.starts_with("interface-"));
        assert_eq!(screens.clone().count(), 6);
        for file in screens {
            assert!(blog.contains(&format!("href=\"../assets/{file}\"")));
        }
    }

    #[test]
    fn only_the_emulator_has_a_release_link() {
        assert!(plain(Page::Emulator).contains("/releases/latest"));
        assert!(!plain(Page::Novem).contains("/releases"));
        assert!(plain(Page::Novem).contains("Coming soon"));
    }

    #[test]
    fn asset_urls_change_with_the_file() {
        let versions = Versions::from([
            ("site.css", "1a".to_string()),
            ("rear.webp", "2b".to_string()),
            ("player_bg.wasm", "3c".to_string()),
        ]);
        let home = render(Page::Home, &versions).into_string();
        assert!(home.contains("href=\"./assets/site.css?v=1a\""));
        assert!(home.contains("module_or_path: './assets/player_bg.wasm?v=3c'"));
        let novem = render(Page::Novem, &versions).into_string();
        assert!(novem.contains("src=\"../assets/rear.webp?v=2b\""));
    }

    #[test]
    fn link_previews_use_full_urls() {
        assert!(SITE_URL.starts_with("https://") && SITE_URL.ends_with('/'));
        let versions = Versions::from([("preview.jpg", "4d".to_string())]);
        for page in ALL {
            let html = render(page, &versions).into_string();
            let url = format!("{SITE_URL}{}", page.path());
            assert!(html.contains(&format!("<link rel=\"canonical\" href=\"{url}\">")));
            assert!(html.contains(&format!("property=\"og:url\" content=\"{url}\"")));
            let (image, alt) = page.preview();
            assert!(crate::ASSETS.contains(&image) && !alt.is_empty());
            let version = if image == "preview.jpg" { "?v=4d" } else { "" };
            assert!(html.contains(&format!(
                "property=\"og:image\" content=\"{SITE_URL}assets/{image}{version}\""
            )));
            assert!(html.contains("name=\"twitter:card\" content=\"summary_large_image\""));
        }
    }

    #[test]
    fn titles_and_descriptions_fit_search_results() {
        let mut seen = Vec::new();
        for page in ALL {
            let Meta {
                title,
                share,
                description,
            } = page.meta();
            // "Hesperus" alone also names a poem, a town and a spider.
            assert!(title.len() <= 60 && title.contains("Hesperus"), "{title}");
            assert!(title.contains("LUMIX S9") || description.contains("LUMIX S9"));
            assert!(share.contains("LUMIX S9") && !share.ends_with("| Hesperus"));
            assert!((100..=160).contains(&description.len()), "{description}");
            assert!(description.contains("LUMIX S9"), "{description}");
            assert!(!seen.contains(&title) && !seen.contains(&description));
            seen.extend([title, description]);
            let html = plain(page);
            assert!(html.contains(&format!("<title>{title}</title>")));
            assert!(html.contains(&format!("property=\"og:title\" content=\"{share}\"")));
        }
    }

    #[test]
    fn structured_data_is_valid_json() {
        let mut found = 0;
        for page in ALL {
            let html = plain(page);
            let Some(start) = html.find("<script type=\"application/ld+json\">") else {
                continue;
            };
            let body = &html[start..];
            let body = &body[body.find('>').unwrap() + 1..body.find("</script>").unwrap()];
            let data: Value = serde_json::from_str(body).unwrap();
            assert_eq!(data["@context"], "https://schema.org");
            found += 1;
        }
        assert_eq!(found, 3);
        let emulator = structured_data(
            Page::Emulator,
            &Assets {
                root: "../",
                versions: &Versions::new(),
            },
        );
        assert_eq!(
            emulator.unwrap()["operatingSystem"],
            "Windows, macOS, Linux"
        );
    }

    #[test]
    fn the_sitemap_lists_every_page_once() {
        let xml = sitemap();
        assert_eq!(xml.matches("<loc>").count(), ALL.len());
        for page in ALL {
            assert_eq!(
                xml.matches(&format!("<loc>{}</loc>", page.url())).count(),
                1
            );
        }
    }

    #[test]
    fn camera_picker_uses_packaged_finishes() {
        let home = plain(Page::Home);
        assert_eq!(home.matches("name=\"finish\"").count(), 6);
        assert_eq!(home.matches(" checked").count(), 1);
        for (id, name) in FINISHES {
            let file = format!("{id}.webp");
            assert!(crate::ASSETS.contains(&file.as_str()));
            assert!(home.contains(&format!("src=\"./assets/{file}\"")));
            // The swatches show no text. The hidden name is for screen readers.
            assert!(home.contains(&format!("<span class=\"visually-hidden\">{name}</span>")));
        }
    }
}
