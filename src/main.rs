mod pages;

use std::{env, error::Error, fs, path::Path, process::Command};
use wasm_bindgen_cli_support::Bindgen;

const ASSETS: &[&str] = &[
    "site.css",
    "mark.svg",
    "favicon.png",
    "apple-touch-icon.png",
    "preview.jpg",
    "preview-emulator.jpg",
    "preview-novem.jpg",
    "geist.woff2",
    "geist-mono.woff2",
    "OFL.txt",
    "camera.webp",
    "crimson.webp",
    "night.webp",
    "olive.webp",
    "brown.webp",
    "white.webp",
    "black.webp",
    "rear.webp",
    "interface-01-photo.webp",
    "interface-02-video.webp",
    "interface-03-focus-assist.webp",
    "interface-04-looks.webp",
    "interface-05-exposure.webp",
    "interface-06-quick-settings.webp",
    "emulator.webp",
    "hesperus.mp4",
    "hesperus.webm",
];

fn main() -> Result<(), Box<dyn Error>> {
    env::set_current_dir(env!("CARGO_MANIFEST_DIR"))?;
    let dist = Path::new("dist");
    let assets = dist.join("assets");
    let mut cargo = Command::new(env!("CARGO"));
    // Rust panic locations end up in the public Wasm binary.
    if let Some(home) = env::home_dir() {
        let mut flags = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_else(|_| {
            env::var("RUSTFLAGS")
                .unwrap_or_default()
                .replace(' ', "\x1f")
        });
        if !flags.is_empty() {
            flags.push('\x1f');
        }
        flags.push_str(&format!("--remap-path-prefix={}=/build", home.display()));
        cargo.env("CARGO_ENCODED_RUSTFLAGS", flags);
    }
    let status = cargo
        .args([
            "build",
            "--locked",
            "--release",
            "-p",
            "player",
            "--target",
            "wasm32-unknown-unknown",
            "--target-dir",
            "target",
        ])
        .status()?;
    if !status.success() {
        return Err("Could not compile the film controls".into());
    }
    fs::create_dir_all(&assets)?;
    Bindgen::new()
        .input_path("target/wasm32-unknown-unknown/release/player.wasm")
        .web(true)?
        .omit_default_module_path(false)
        .typescript(false)
        .generate(&assets)?;
    for file in ASSETS {
        fs::copy(Path::new("assets").join(file), assets.join(file))?;
    }
    let mut versions = pages::Versions::new();
    for &file in ASSETS.iter().chain(&["player.js", "player_bg.wasm"]) {
        versions.insert(file, fingerprint(&fs::read(assets.join(file))?));
    }
    for page in pages::ALL {
        let folder = dist.join(page.path());
        fs::create_dir_all(&folder)?;
        let html = pages::render(page, &versions).into_string();
        fs::write(folder.join("index.html"), html)?;
    }
    fs::write(dist.join("sitemap.xml"), pages::sitemap())?;
    println!("Built {} pages in dist/", pages::ALL.len());
    Ok(())
}

fn fingerprint(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}
