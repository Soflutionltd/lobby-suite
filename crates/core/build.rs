#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, VerifyingKey, pkcs8::DecodePublicKey};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};

#[path = "src/lobby_brand.rs"]
mod lobby_brand;

const CATALOG_URL: &str = "https://getartcraft.com/launcher-catalog.toml";
const SIGNATURE_URL: &str = "https://getartcraft.com/launcher-catalog.toml.sig";
const PUBLIC_KEY_PEM: &str = include_str!("assets/launcher-catalog-public-key.pem");
const MAX_CATALOG_BYTES: usize = 1 << 20;
const MAX_SIGNATURE_BYTES: usize = 128;
const MAX_ICON_BYTES: usize = 256 << 10;

#[derive(Deserialize)]
struct Manifest {
    apps: Vec<App>,
}

#[derive(Deserialize)]
struct App {
    id: String,
    name: String,
    tagline: String,
    color: [u8; 3],
    ink_light: [u8; 3],
    ink_dark: [u8; 3],
    repo: String,
    former_repo: Option<String>,
    #[serde(default)]
    former_ids: Vec<String>,
    #[serde(default)]
    former_names: Vec<String>,
    kind: String,
    publisher: String,
    msi_publisher: Option<String>,
    bundle: Option<String>,
    #[serde(default)]
    former_bundles: Vec<String>,
    site: Option<String>,
    mac_team: Option<String>,
    mac_bundle_name: Option<String>,
    icon_url: String,
    icon_sha256: String,
    details: Option<Details>,
}

#[derive(Deserialize)]
struct Details {
    headline: String,
    about: String,
    platforms: String,
    #[serde(default)]
    features: Vec<Feature>,
    #[serde(default)]
    shots: Vec<Shot>,
}

#[derive(Deserialize)]
struct Feature {
    title: String,
    text: String,
}

#[derive(Deserialize)]
struct Shot {
    key: String,
    caption: String,
}

fn optional(s: &Option<String>) -> String {
    s.as_ref().map_or_else(|| "None".to_owned(), |v| format!("Some({v:?})"))
}

fn slice(items: &[String]) -> String {
    format!("&{items:?}")
}

fn verify_signature(bytes: &[u8], signature: &[u8], key: &VerifyingKey) -> Result<(), String> {
    if bytes.len() > MAX_CATALOG_BYTES || signature.len() > MAX_SIGNATURE_BYTES {
        return Err("catalog or signature exceeds byte limit".into());
    }
    let encoded = std::str::from_utf8(signature).map_err(|_| "signature is not UTF-8")?.trim();
    let decoded = STANDARD.decode(encoded).map_err(|_| "invalid base64 signature")?;
    let sig = Signature::from_slice(&decoded).map_err(|_| "invalid Ed25519 signature length")?;
    key.verify_strict(bytes, &sig).map_err(|_| "catalog signature does not match the pinned key".into())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn build_agent() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    let config = ureq::Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(20)))
        .max_redirects(0)
        .user_agent("ArtCraft-Launcher-Build/1.0")
        .build();
    ureq::Agent::new_with_config(config)
}

fn fetch_bytes(agent: &ureq::Agent, url: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    let mut response = agent.get(url).call().map_err(|e| format!("GET {url}: {e}"))?;
    let mut reader = response.body_mut().as_reader();
    let mut bytes = Vec::new();
    let mut limited = std::io::Read::take(&mut reader, (max_bytes + 1) as u64);
    std::io::Read::read_to_end(&mut limited, &mut bytes).map_err(|e| format!("read {url}: {e}"))?;
    if bytes.len() > max_bytes {
        return Err(format!("{url} exceeded {max_bytes} bytes"));
    }
    Ok(bytes)
}

fn cache_dir(out_dir: &Path) -> PathBuf {
    if let Ok(explicit) = env::var("ARTCRAFT_CATALOG_CACHE_DIR")
        && !explicit.trim().is_empty()
    {
        return PathBuf::from(explicit);
    }
    // Share the build cache across OUT_DIR hashes under Cargo's target directory.
    let mut ancestor = out_dir.to_path_buf();
    while let Some(parent) = ancestor.parent() {
        if ancestor.file_name().is_some_and(|n| n == "build")
            && let Some(profile_dir) = ancestor.parent()
            && let Some(target_dir) = profile_dir.parent()
        {
            return target_dir.join("artcraft-catalog-cache");
        }
        ancestor = parent.to_path_buf();
    }
    out_dir.join("catalog-cache")
}

fn load_verified_catalog(agent: &ureq::Agent, cache: &Path, key: &VerifyingKey) -> Result<(Vec<u8>, Vec<u8>), Box<dyn Error>> {
    let cached_toml = cache.join("launcher-catalog.toml");
    let cached_sig = cache.join("launcher-catalog.toml.sig");

    if let Ok(override_dir) = env::var("ARTCRAFT_CATALOG_DIR")
        && !override_dir.trim().is_empty()
    {
        let dir = PathBuf::from(override_dir);
        let toml = fs::read(dir.join("launcher-catalog.toml"))?;
        let sig = fs::read(dir.join("launcher-catalog.toml.sig"))?;
        verify_signature(&toml, &sig, key)?;
        return Ok((toml, sig));
    }

    let remote = (|| -> Result<(Vec<u8>, Vec<u8>), String> {
        let toml = fetch_bytes(agent, CATALOG_URL, MAX_CATALOG_BYTES)?;
        let sig = fetch_bytes(agent, SIGNATURE_URL, MAX_SIGNATURE_BYTES)?;
        verify_signature(&toml, &sig, key)?;
        Ok((toml, sig))
    })();

    match remote {
        Ok((toml, sig)) => {
            let _ = fs::create_dir_all(cache);
            let _ = fs::write(&cached_toml, &toml);
            let _ = fs::write(&cached_sig, &sig);
            Ok((toml, sig))
        }
        Err(remote_err) => {
            if let (Ok(toml), Ok(sig)) = (fs::read(&cached_toml), fs::read(&cached_sig))
                && verify_signature(&toml, &sig, key).is_ok()
            {
                println!("cargo:warning=Could not fetch {CATALOG_URL} ({remote_err}); using verified local cache.");
                return Ok((toml, sig));
            }
            Err(format!("Failed to fetch signed catalog from {CATALOG_URL} ({remote_err}) and no verified local cache exists").into())
        }
    }
}

fn load_verified_icon(agent: &ureq::Agent, cache: &Path, app: &App) -> Result<Vec<u8>, Box<dyn Error>> {
    let icons_cache = cache.join("icons");
    let cached_icon = icons_cache.join(format!("{}.png", app.icon_sha256));
    if let Ok(bytes) = fs::read(&cached_icon)
        && sha256_hex(&bytes) == app.icon_sha256
    {
        return Ok(bytes);
    }

    if let Ok(override_dir) = env::var("ARTCRAFT_CATALOG_DIR")
        && !override_dir.trim().is_empty()
    {
        let candidate = PathBuf::from(override_dir).join("launcher-app-icons").join(format!("{}-{}.png", app.id, app.icon_sha256));
        if let Ok(bytes) = fs::read(&candidate)
            && sha256_hex(&bytes) == app.icon_sha256
        {
            return Ok(bytes);
        }
    }

    let bytes = fetch_bytes(agent, &app.icon_url, MAX_ICON_BYTES)?;
    if sha256_hex(&bytes) != app.icon_sha256 {
        return Err(format!("icon SHA-256 mismatch for {} from {}", app.id, app.icon_url).into());
    }
    let _ = fs::create_dir_all(&icons_cache);
    let _ = fs::write(&cached_icon, &bytes);
    Ok(bytes)
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=assets/launcher-catalog-public-key.pem");
    println!("cargo:rerun-if-changed=assets/courly-128.png");
    println!("cargo:rerun-if-changed=assets/app-icons");
    println!("cargo:rerun-if-changed=src/lobby_brand.rs");
    println!("cargo:rerun-if-env-changed=ARTCRAFT_CATALOG_DIR");
    println!("cargo:rerun-if-env-changed=ARTCRAFT_CATALOG_CACHE_DIR");
    // The override directory's catalog, signature and icons can change under an unchanged value.
    if let Ok(override_dir) = env::var("ARTCRAFT_CATALOG_DIR")
        && !override_dir.trim().is_empty()
    {
        println!("cargo:rerun-if-changed={override_dir}");
    }

    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR missing")?);
    let cache = cache_dir(&out);
    let key = VerifyingKey::from_public_key_pem(PUBLIC_KEY_PEM)?;
    let agent = build_agent();

    let (catalog_bytes, sig_bytes) = load_verified_catalog(&agent, &cache, &key)?;
    let catalog_text = std::str::from_utf8(&catalog_bytes)?;
    let manifest: Manifest = toml::from_str(catalog_text)?;

    fs::write(out.join("catalog.toml"), &catalog_bytes)?;
    fs::write(out.join("catalog.toml.sig"), &sig_bytes)?;

    let out_icons = out.join("app-icons");
    fs::create_dir_all(&out_icons)?;

    let kept_apps: Vec<&App> = manifest.apps.iter().filter(|app| !lobby_brand::is_excluded(&app.id)).collect();

    // Installer artwork uses the same verified catalog order, with no hard-coded app list.
    let installer_apps = kept_apps.iter().filter(|app| app.kind == "official").map(|app| app.id.as_str()).collect::<Vec<_>>().join("\n");
    fs::write(out.join("installer-apps.txt"), installer_apps)?;
    let mut apps = format!("pub const SUITE: [CraftApp; {}] = [\n", kept_apps.len() + 3);
    // Courly, Glintmotion and LocalVault are Soflution apps compiled alongside the suite.
    writeln!(
        apps,
        "CraftApp {{ id: \"courly\", name: \"Courly\", display_name: \"Courly\", tagline: \"Mail and calendar\", color: [12, 127, 125], ink_light: [12, 127, 125], ink_dark: [22, 179, 176], repo: \"Soflutionltd/courly\", former_repo: None, former_ids: &[], former_names: &[], kind: AppKind::Community, publisher: \"Soflution\", msi_publisher: Some(\"Soflution\"), bundle: Some(\"com.soflution.mail\"), former_bundles: &[], site: Some(\"https://github.com/Soflutionltd/courly\"), mac_team: Some(\"TB8CC687M3\"), mac_bundle_name: None }},"
    )?;
    writeln!(
        apps,
        "CraftApp {{ id: \"glintmotion\", name: \"Glintmotion\", display_name: \"Glintmotion\", tagline: \"Motion design studio\", color: [37, 150, 255], ink_light: [24, 118, 210], ink_dark: [96, 184, 255], repo: \"Soflutionltd/glintmotion\", former_repo: None, former_ids: &[], former_names: &[], kind: AppKind::Community, publisher: \"Soflution\", msi_publisher: Some(\"Soflution\"), bundle: Some(\"com.soflution.glintmotion\"), former_bundles: &[], site: Some(\"https://github.com/Soflutionltd/glintmotion\"), mac_team: Some(\"TB8CC687M3\"), mac_bundle_name: None }},"
    )?;
    writeln!(
        apps,
        "CraftApp {{ id: \"localvault\", name: \"LocalVault\", display_name: \"LocalVault\", tagline: \"Password manager\", color: [216, 198, 160], ink_light: [122, 97, 50], ink_dark: [228, 211, 174], repo: \"Soflutionltd/localvault\", former_repo: None, former_ids: &[], former_names: &[], kind: AppKind::Community, publisher: \"Soflution\", msi_publisher: Some(\"Soflution\"), bundle: Some(\"com.localvault.desktop\"), former_bundles: &[], site: Some(\"https://github.com/Soflutionltd/localvault\"), mac_team: Some(\"TB8CC687M3\"), mac_bundle_name: None }},"
    )?;
    fs::write(out_icons.join("courly.png"), include_bytes!("assets/courly-128.png"))?;
    fs::write(out_icons.join("glintmotion.png"), include_bytes!("assets/app-icons/glintmotion.png"))?;
    fs::write(out_icons.join("localvault.png"), include_bytes!("assets/app-icons/localvault.png"))?;
    let count = kept_apps.iter().filter(|a| a.details.is_some()).count() + 3;
    let mut details = format!("pub const DETAILS: [AppDetails; {count}] = [\n");
    writeln!(
        details,
        "AppDetails {{ id: \"courly\", headline: \"Fast desktop email and calendar built for heavy mailboxes\", about: \"Courly is Soflution's native desktop mail and calendar client written in Rust.\\n\\nConnect Exchange, Microsoft 365, Gmail, JMAP and IMAP accounts with instant local full-text search, deduplicated attachment storage and integrated calendar scheduling.\", platforms: \"macOS, Windows, Linux\", features: &[feature(\"Multi-provider sync\", \"Native Exchange, Microsoft 365, Gmail, JMAP and IMAP with unified inbox.\"), feature(\"Instant local search\", \"Search years of messages and attachments locally with zero lag.\"), feature(\"Built-in calendar\", \"Manage events, invitations and schedules right beside your mail.\")], shots: &[] }},"
    )?;
    writeln!(
        details,
        "AppDetails {{ id: \"glintmotion\", headline: \"Motion design in HTML with a fast local export engine\", about: \"Glintmotion is Soflution's motion design studio for creating animated videos, product demos and graphics with code and AI.\\n\\nPreview smoothly in real time and render crisp local exports without cloud queues or render limits.\", platforms: \"macOS\", features: &[feature(\"HTML & CSS motion\", \"Animate compositions with precision keyframes, typography and shaders.\"), feature(\"Fast local rendering\", \"Export production-ready videos directly on your machine with bundled FFmpeg.\"), feature(\"AI-ready workflow\", \"Generate, iterate and refine scenes collaboratively with built-in tooling.\")], shots: &[] }},"
    )?;
    writeln!(
        details,
        "AppDetails {{ id: \"localvault\", headline: \"Local-first password manager and passkey vault\", about: \"LocalVault is Soflution's encrypted desktop password manager with zero vendor lock-in.\\n\\nKeep passwords, passkeys, TOTP codes and notes encrypted locally with Argon2id + AES-256-GCM, optional cloud drive sync and browser autofill.\", platforms: \"macOS, Windows, Linux\", features: &[feature(\"Local-first encryption\", \"Your vault stays encrypted on your device with Argon2id and AES-256-GCM.\"), feature(\"Passwords, TOTP & passkeys\", \"Generate strong credentials, 2FA codes and passkeys with browser autofill.\"), feature(\"Own-cloud sync\", \"Sync encrypted vaults across devices through your own cloud drive.\")], shots: &[] }},"
    )?;
    let mut icons = String::from("fn bundled_app_icon_png(id: &str) -> Option<&'static [u8]> {\n    Some(match id {\n");
    writeln!(icons, "        \"courly\" => include_bytes!(concat!(env!(\"OUT_DIR\"), \"/app-icons/courly.png\")),")?;
    writeln!(icons, "        \"glintmotion\" => include_bytes!(concat!(env!(\"OUT_DIR\"), \"/app-icons/glintmotion.png\")),")?;
    writeln!(icons, "        \"localvault\" => include_bytes!(concat!(env!(\"OUT_DIR\"), \"/app-icons/localvault.png\")),")?;

    let local_icons_dir = Path::new("assets/app-icons");
    for app in kept_apps {
        let kind = match app.kind.as_str() {
            "official" => "Official",
            "community" => "Community",
            _ => return Err(format!("unknown app kind for {}", app.id).into()),
        };
        let icon_file = format!("{}.png", app.id);
        let local_icon = local_icons_dir.join(&icon_file);
        let icon_bytes = if local_icon.is_file() {
            println!("cargo:rerun-if-changed={}", local_icon.display());
            fs::read(&local_icon)?
        } else {
            load_verified_icon(&agent, &cache, app)?
        };
        fs::write(out_icons.join(&icon_file), &icon_bytes)?;
        writeln!(icons, "        {:?} => include_bytes!(concat!(env!(\"OUT_DIR\"), \"/app-icons/{icon_file}\")),", app.id)?;

        let display_name = lobby_brand::display_name(&app.id, &app.name);

        writeln!(
            apps,
            "CraftApp {{ id: {:?}, name: {:?}, display_name: {:?}, tagline: {:?}, color: {:?}, ink_light: {:?}, ink_dark: {:?}, repo: {:?}, former_repo: {}, former_ids: {}, former_names: {}, kind: AppKind::{kind}, publisher: {:?}, msi_publisher: {}, bundle: {}, former_bundles: {}, site: {}, mac_team: {}, mac_bundle_name: {} }},",
            app.id,
            app.name,
            display_name,
            app.tagline,
            app.color,
            app.ink_light,
            app.ink_dark,
            app.repo,
            optional(&app.former_repo),
            slice(&app.former_ids),
            slice(&app.former_names),
            app.publisher,
            optional(&app.msi_publisher),
            optional(&app.bundle),
            slice(&app.former_bundles),
            optional(&app.site),
            optional(&app.mac_team),
            optional(&app.mac_bundle_name)
        )?;
        if let Some(d) = &app.details {
            let headline = lobby_brand::rebrand_copy(&d.headline);
            let about = lobby_brand::rebrand_copy(&d.about);
            write!(
                details,
                "AppDetails {{ id: {:?}, headline: {:?}, about: {:?}, platforms: {:?}, features: &[",
                app.id, headline, about, d.platforms
            )?;
            for f in &d.features {
                let title = lobby_brand::rebrand_copy(&f.title);
                let text = lobby_brand::rebrand_copy(&f.text);
                write!(details, "feature({:?}, {:?}),", title, text)?;
            }
            write!(details, "], shots: &[")?;
            for s in &d.shots {
                let caption = lobby_brand::rebrand_copy(&s.caption);
                write!(details, "shot({:?}, {:?}),", s.key, caption)?;
            }
            writeln!(details, "] }},")?;
        }
    }
    apps.push_str("];\n");
    details.push_str("];\n");
    icons.push_str("        _ => return None,\n    })\n}\n");

    fs::write(out.join("catalog.rs"), apps)?;
    fs::write(out.join("details.rs"), details)?;
    fs::write(out.join("app_icons.rs"), icons)?;
    Ok(())
}
