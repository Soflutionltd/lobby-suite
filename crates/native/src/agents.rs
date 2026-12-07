//! AI agents and the Craft apps: one MCP entry for every client, and one switch per app.
//!
//! Lobby Suite writes the allowed apps and their CLIs into `ArtCraft/mcp/apps.json` (the list the
//! `craft-ai-mcp` gateway reads), and can add one stdio entry, `ArtCraft` → `craft-ai-mcp --stdio`,
//! to Claude Desktop, Claude Code, Cursor and LM Studio. Through that one entry an agent reaches
//! only the apps that are allowed here. Each app also stores an access level (full or read-only)
//! in `consent.json`; cutting one app rewrites the list without touching the others.
//!
//! A client configuration that does not parse is never overwritten, and entries other than ours
//! are kept.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use artcraft_launcher_core::protocol::{McpAgents, McpAppAccess, McpAppState, McpClient, McpClientState};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use artcraft_launcher_core::CraftApp;

/// The key our entry has in a client's `mcpServers`.
pub use artcraft_launcher_core::mcp_config::SERVER_KEY;
/// The app list and its folder override, from `craft-ai-agents` (the one place that reads and
/// writes them, for the launcher, the gateway and every app).
pub use craft_ai_agents::{APPS_FILE, DIR_ENV};
/// Per-app switches and access levels, beside [`APPS_FILE`].
pub const CONSENT_FILE: &str = "consent.json";
/// Largest client configuration read; anything bigger is not a configuration file.
const MAX_CONFIG_BYTES: u64 = 64 << 20;
const CONSENT_VERSION: u32 = 1;

/// The app list's folder: [`DIR_ENV`], otherwise `ArtCraft/mcp` in the per-user local
/// configuration folder (beside the AI layer's `ArtCraft/ai`).
pub fn mcp_dir() -> Option<PathBuf> {
    craft_ai_agents::agents_dir()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ConsentFile {
    version: u32,
    #[serde(default)]
    apps: BTreeMap<String, ConsentApp>,
}

impl Default for ConsentFile {
    fn default() -> Self {
        Self { version: CONSENT_VERSION, apps: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ConsentApp {
    enabled: bool,
    #[serde(default)]
    access: ConsentAccess,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum ConsentAccess {
    #[default]
    Full,
    ReadOnly,
}

impl From<ConsentAccess> for McpAppAccess {
    fn from(value: ConsentAccess) -> Self {
        match value {
            ConsentAccess::Full => McpAppAccess::Full,
            ConsentAccess::ReadOnly => McpAppAccess::ReadOnly,
        }
    }
}

impl From<McpAppAccess> for ConsentAccess {
    fn from(value: McpAppAccess) -> Self {
        match value {
            McpAppAccess::Full => ConsentAccess::Full,
            McpAppAccess::ReadOnly => ConsentAccess::ReadOnly,
        }
    }
}

impl From<ConsentAccess> for craft_ai_agents::AppAccess {
    fn from(value: ConsentAccess) -> Self {
        match value {
            ConsentAccess::Full => craft_ai_agents::AppAccess::Full,
            ConsentAccess::ReadOnly => craft_ai_agents::AppAccess::ReadOnly,
        }
    }
}

fn read_consent(dir: &Path) -> ConsentFile {
    let path = dir.join(CONSENT_FILE);
    let Ok(bytes) = std::fs::read(&path) else {
        return ConsentFile { version: CONSENT_VERSION, apps: BTreeMap::new() };
    };
    match serde_json::from_slice::<ConsentFile>(&bytes) {
        Ok(c) if c.version == CONSENT_VERSION => c,
        _ => ConsentFile { version: CONSENT_VERSION, apps: BTreeMap::new() },
    }
}

fn write_consent(dir: &Path, consent: &ConsentFile) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("couldn't create {} ({e})", dir.display()))?;
    let path = dir.join(CONSENT_FILE);
    let text = serde_json::to_string_pretty(consent).map_err(|e| e.to_string())?;
    crate::paths::write_atomic(&path, text.as_bytes())
}

/// Seed consent from an existing `apps.json` written by the old global switch (every listed app
/// stays allowed with full access).
fn migrate_consent_from_apps(dir: &Path, consent: &mut ConsentFile) {
    if !consent.apps.is_empty() {
        return;
    }
    let Ok(Some((apps, _))) = craft_ai_agents::load(dir) else {
        return;
    };
    for app in apps {
        consent.apps.insert(app.id, ConsentApp { enabled: true, access: ConsentAccess::Full });
    }
}

/// The app list for allowed apps in `services`: each with a CLI, started as plain `<cli> mcp`.
fn app_entries(services: &[InstalledApp], consent: &ConsentFile) -> Vec<craft_ai_agents::AppEntry> {
    services
        .iter()
        .filter_map(|s| {
            let row = consent.apps.get(&s.id)?;
            if !row.enabled {
                return None;
            }
            let cli = s.cli_path.as_ref().filter(|p| p.is_absolute())?;
            Some(craft_ai_agents::AppEntry {
                id: s.id.clone(),
                name: s.name.clone(),
                command: cli.clone(),
                args: vec!["mcp".to_string()],
                access: row.access.into(),
            })
        })
        .collect()
}

/// Whether any app is allowed: the app list exists in `dir`.
pub fn enabled(dir: &Path) -> bool {
    craft_ai_agents::switched_on_in(dir)
}

/// Write (or refresh) the gateway's app list from consent, or remove it when nothing is allowed.
pub fn write_apps(dir: &Path, services: &[InstalledApp]) -> Result<(), String> {
    let mut consent = read_consent(dir);
    migrate_consent_from_apps(dir, &mut consent);
    let _ = write_consent(dir, &consent);
    let entries = app_entries(services, &consent);
    if entries.is_empty() {
        return remove_apps(dir);
    }
    craft_ai_agents::write(dir, &entries)
}

/// Remove the app list in `dir`. A missing list is fine.
pub fn remove_apps(dir: &Path) -> Result<(), String> {
    craft_ai_agents::remove(dir)
}

/// Every client the launcher can add the entry to.
pub const CLIENTS: [McpClient; 4] = [McpClient::ClaudeDesktop, McpClient::ClaudeCode, McpClient::Cursor, McpClient::LmStudio];

/// Where `client` keeps its MCP servers on this machine, and the folder whose presence shows the
/// client is installed.
pub fn client_paths(client: McpClient) -> Option<(PathBuf, PathBuf)> {
    let home = dirs::home_dir()?;
    Some(match client {
        McpClient::ClaudeDesktop => {
            let dir = claude_desktop_dir(dirs::config_dir()?, std::env::var_os("LOCALAPPDATA").map(PathBuf::from).as_deref());
            (dir.join("claude_desktop_config.json"), dir)
        }
        McpClient::ClaudeCode => (home.join(".claude.json"), home.join(".claude")),
        McpClient::Cursor => (home.join(".cursor").join("mcp.json"), home.join(".cursor")),
        McpClient::LmStudio => (home.join(".lmstudio").join("mcp.json"), home.join(".lmstudio")),
    })
}

/// Claude Desktop's settings folder, where it reads `claude_desktop_config.json`, best first:
/// 1. `%LOCALAPPDATA%\Claude-Data\<install>` (newest first): current Windows versions keep their
///    data there, outside the Microsoft Store package, and say so in that folder's README.
/// 2. `<config>/Claude` (`%APPDATA%\Claude`): the classic installer, and every other platform.
/// 3. `%LOCALAPPDATA%\Packages\Claude_<id>\LocalCache\Roaming\Claude`: older Store versions, where
///    Windows redirects the package's `%APPDATA%`. A folder whose data has moved on holds a
///    `.user-data-left.*` marker and is skipped.
///
/// `local_appdata` is `None` outside Windows. With nothing found, the classic folder (not installed).
fn claude_desktop_dir(config: PathBuf, local_appdata: Option<&Path>) -> PathBuf {
    let subdirs = |dir: PathBuf| -> Vec<PathBuf> {
        std::fs::read_dir(dir).map(|it| it.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()).unwrap_or_default()
    };
    if let Some(local) = local_appdata {
        let mut data = subdirs(local.join("Claude-Data"));
        // Newest first; the name breaks ties so the choice is stable.
        data.sort_by_key(|d| (std::cmp::Reverse(std::fs::metadata(d).and_then(|m| m.modified()).ok()), d.clone()));
        if let Some(d) = data.into_iter().next() {
            return d;
        }
    }
    let classic = config.join("Claude");
    if classic.is_dir() {
        return classic;
    }
    let moved = |d: &Path| {
        std::fs::read_dir(d).map(|it| it.flatten().any(|e| e.file_name().to_string_lossy().starts_with(".user-data-left."))).unwrap_or(false)
    };
    let mut packaged: Vec<PathBuf> = local_appdata
        .map(|local| subdirs(local.join("Packages")))
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("Claude_")))
        .map(|p| p.join("LocalCache").join("Roaming").join("Claude"))
        .filter(|d| d.is_dir() && !moved(d))
        .collect();
    packaged.sort();
    packaged.into_iter().next().unwrap_or(classic)
}

/// A client's display name.
pub fn client_name(client: McpClient) -> &'static str {
    match client {
        McpClient::ClaudeDesktop => "Claude Desktop",
        McpClient::ClaudeCode => "Claude Code",
        McpClient::Cursor => "Cursor",
        McpClient::LmStudio => "LM Studio",
    }
}

/// Read a client configuration: `Ok(None)` when it does not exist yet. A file that is not a JSON
/// object is an error, so it is never replaced.
fn read_config(path: &Path) -> Result<Option<Map<String, Value>>, String> {
    let meta = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("couldn't read {} ({e})", path.display())),
    };
    if !meta.is_file() || meta.len() > MAX_CONFIG_BYTES {
        return Err(format!("{} is not a configuration file the launcher can change", path.display()));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("couldn't read {} ({e})", path.display()))?;
    // An empty file is a fresh configuration.
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(Some(Map::new()));
    }
    match serde_json::from_slice::<Value>(&bytes) {
        Ok(Value::Object(m)) => Ok(Some(m)),
        Ok(_) | Err(_) => Err(format!("{} is not valid JSON; the launcher leaves it unchanged", path.display())),
    }
}

/// Whether this is the uncustomized entry for the launcher's stable gateway copy.
/// A matching filename alone is not ownership: preserve other paths and client options.
fn ours(entry: &Value, gateway: &Path) -> bool {
    let Value::Object(e) = entry else {
        return false;
    };
    let command_is_gateway = e.get("command").and_then(Value::as_str).is_some_and(|c| Path::new(c).is_absolute() && Path::new(c) == gateway);
    let no_env = match e.get("env") {
        None => true,
        Some(Value::Object(env)) => env.is_empty(),
        Some(_) => false,
    };
    let no_custom_options = e.keys().all(|k| matches!(k.as_str(), "command" | "args" | "env"));
    command_is_gateway && e.get("args") == Some(&json!(["--stdio"])) && no_env && no_custom_options
}

/// Whether `config` holds our entry (not merely some entry named [`SERVER_KEY`]).
pub fn registered(config: &Path, gateway: &Path) -> bool {
    matches!(read_config(config), Ok(Some(m)) if m.get("mcpServers").and_then(|s| s.get(SERVER_KEY)).is_some_and(|e| ours(e, gateway)))
}

/// Add (or update) our entry in the client configuration at `config`, starting `gateway`.
/// Everything else in the file is kept. An entry named [`SERVER_KEY`] that the launcher did not
/// write is an error, so a person's own configuration is never replaced.
pub fn register(config: &Path, gateway: &Path) -> Result<(), String> {
    let mut root = read_config(config)?.unwrap_or_default();
    let servers = root.entry("mcpServers").or_insert_with(|| Value::Object(Map::new()));
    let Value::Object(servers) = servers else {
        return Err(format!("`mcpServers` in {} is not an object; the launcher leaves it unchanged", config.display()));
    };
    if servers.get(SERVER_KEY).is_some_and(|e| !ours(e, gateway)) {
        return Err(format!(
            "{} already has its own `{SERVER_KEY}` entry; the launcher leaves it unchanged. Rename or remove it to add the launcher's",
            config.display()
        ));
    }
    servers.insert(SERVER_KEY.to_string(), json!({"command": gateway.to_string_lossy(), "args": ["--stdio"]}));
    let text = serde_json::to_string_pretty(&Value::Object(root)).map_err(|e| e.to_string())?;
    crate::paths::write_atomic(config, text.as_bytes())
}

/// Remove our entry from the client configuration at `config`. Nothing to do when the file or
/// our entry is missing; an entry named [`SERVER_KEY`] the launcher did not write is kept.
pub fn unregister(config: &Path, gateway: &Path) -> Result<(), String> {
    let Some(mut root) = read_config(config)? else {
        return Ok(());
    };
    let removed = match root.get_mut("mcpServers") {
        Some(Value::Object(servers)) if servers.get(SERVER_KEY).is_some_and(|e| ours(e, gateway)) => servers.remove(SERVER_KEY).is_some(),
        _ => false,
    };
    if !removed {
        return Ok(());
    }
    let text = serde_json::to_string_pretty(&Value::Object(root)).map_err(|e| e.to_string())?;
    crate::paths::write_atomic(config, text.as_bytes())
}

/// An installed Craft app, with the CLI beside it that serves MCP (`<app>-cli mcp`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledApp {
    /// The app id (`wordcraft`), stable across versions.
    pub id: String,
    /// Display name (`WordCraft`).
    pub name: String,
    /// The detected main executable; the CLI lives beside it.
    pub location: String,
    /// The `-cli` binary. `None` when detection found the app but no CLI beside it.
    pub cli_path: Option<PathBuf>,
}

/// Every installed Craft app, in suite order. `detect` decides what is installed (the backend
/// passes its own detection, which tests keep off the host); this adds the CLI each app serves
/// MCP from.
pub fn installed_apps(detect: impl Fn(&CraftApp) -> Option<artcraft_launcher_core::Installed>) -> Vec<InstalledApp> {
    artcraft_launcher_core::SUITE
        .iter()
        .filter_map(|app| {
            let installed = detect(app)?;
            Some(InstalledApp {
                id: app.id.to_string(),
                name: app.name.to_string(),
                location: installed.location.clone(),
                cli_path: cli_path_for(&installed.location, app),
            })
        })
        .collect()
}

/// The `-cli` binary beside a detected main executable, under any name the app has shipped as
/// (current first), with or without `.exe`.
fn cli_path_for(location: &str, app: &CraftApp) -> Option<PathBuf> {
    let dir = Path::new(location).parent()?;
    for stem in app.stems() {
        for ext in ["", ".exe"] {
            let candidate = dir.join(format!("{stem}-cli{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Names another `craft-ai-mcp` than the one beside the launcher (development, tests).
pub const GATEWAY_PATH_ENV: &str = "ARTCRAFT_LAUNCHER_GATEWAY_PATH";

/// The `craft-ai-mcp` gateway the launcher ships beside itself, or [`GATEWAY_PATH_ENV`].
pub fn locate_gateway() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os(GATEWAY_PATH_ENV).filter(|p| !p.is_empty()) {
        let p = PathBuf::from(p);
        return p.is_file().then_some(p);
    }
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    ["craft-ai-mcp.exe", "craft-ai-mcp"].into_iter().map(|n| dir.join(n)).find(|p| p.is_file())
}

/// The folder in [`mcp_dir`] that holds the gateway copy clients start.
pub const GATEWAY_DIR: &str = "bin";

/// Where the gateway copy lives in `dir`.
pub fn gateway_copy(dir: &Path) -> PathBuf {
    dir.join(GATEWAY_DIR).join(format!("craft-ai-mcp{}", std::env::consts::EXE_SUFFIX))
}

/// Copy the shipped gateway `src` into `dir`, so client configurations name a path that stays
/// valid: not one inside an AppImage mount that goes away when the launcher quits, a Flatpak
/// sandbox path host clients can't run, or a folder an update or a move replaces. An existing
/// copy of the same size that is not older than `src` is kept. A copy a client is running can't
/// be replaced on Windows; then the existing copy is used and refreshed later.
pub fn install_gateway(src: &Path, dir: &Path) -> Result<PathBuf, String> {
    let dest = gateway_copy(dir);
    let current = match (std::fs::metadata(src), std::fs::metadata(&dest)) {
        // Same size: compare the bytes (a shipped build can keep an older timestamp).
        (Ok(a), Ok(b)) => a.len() == b.len() && matches!((std::fs::read(src), std::fs::read(&dest)), (Ok(x), Ok(y)) if x == y),
        (Err(e), _) => return Err(format!("couldn't read the Craft gateway at {} ({e})", src.display())),
        _ => false,
    };
    if !current {
        let bytes = std::fs::read(src).map_err(|e| format!("couldn't read the Craft gateway at {} ({e})", src.display()))?;
        match crate::paths::write_atomic(&dest, &bytes) {
            Ok(()) => {}
            // A client still running the old copy keeps it busy on Windows: keep using it.
            Err(_) if dest.is_file() => {}
            Err(e) => return Err(e),
        }
    }
    // Also for a copy with the right bytes: one that lost its execute bit couldn't be started.
    make_executable(&dest)?;
    Ok(dest)
}

/// Make the gateway copy executable for everyone who may run it (`0755`) when it isn't already.
#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(path).map_err(|e| format!("couldn't read {} ({e})", path.display()))?.permissions().mode();
    if mode & 0o111 == 0o111 {
        return Ok(());
    }
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("couldn't make {} executable ({e})", path.display()))
}

/// Windows has no execute bit.
#[cfg(not(unix))]
fn make_executable(_path: &Path) -> Result<(), String> {
    Ok(())
}

/// Serialises every change to the app list and the gateway copy. Detection refreshes them on a
/// background thread while Settings may be turning agents off; without this, a refresh that
/// read "on" just before the switch could write the list back after it was removed.
static LOCK: Mutex<()> = Mutex::new(());

fn lock() -> MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What Settings shows. While any app is allowed, the app list and the gateway copy are refreshed
/// first, so an app installed (or a gateway updated) since then is used too; a failed refresh
/// keeps the previous ones.
pub fn state(services: &[InstalledApp]) -> McpAgents {
    let flag_on = flag_on();
    let dir = mcp_dir();
    let (on, apps) = {
        let _guard = lock();
        let mut consent = dir.as_deref().map(read_consent).unwrap_or_default();
        if let Some(d) = dir.as_deref() {
            migrate_consent_from_apps(d, &mut consent);
        }
        if flag_on && let Some(d) = &dir {
            let _ = write_apps(d, services);
            if let Some(src) = locate_gateway() {
                let _ = install_gateway(&src, d);
            }
            consent = read_consent(d);
        }
        let apps: Vec<McpAppState> = services
            .iter()
            .filter(|s| s.cli_path.as_ref().is_some_and(|p| p.is_absolute()))
            .map(|s| {
                let row = consent.apps.get(&s.id);
                McpAppState {
                    id: s.id.clone(),
                    name: s.name.clone(),
                    enabled: row.is_some_and(|r| r.enabled),
                    access: row.map(|r| r.access.into()).unwrap_or_default(),
                }
            })
            .collect();
        let on = flag_on && apps.iter().any(|a| a.enabled) && dir.as_deref().is_some_and(enabled);
        (on, apps)
    };
    let clients = CLIENTS
        .iter()
        .map(|c| {
            let paths = client_paths(*c);
            McpClientState {
                client: *c,
                name: client_name(*c).to_string(),
                installed: paths.as_ref().is_some_and(|(config, folder)| folder.is_dir() || config.is_file()),
                added: paths.as_ref().is_some_and(|(config, _)| dir.as_deref().is_some_and(|d| registered(config, &gateway_copy(d)))),
                restartable: restartable(*c),
            }
        })
        .collect();
    let gateway = dir.as_deref().filter(|_| on).map(gateway_copy).filter(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned());
    McpAgents { flag_on, gateway_found: locate_gateway().is_some(), enabled: on, apps, clients, gateway }
}

/// Whether the `AI-MCP` feature flag is on (`ArtCraft/flags.toml`, `CRAFT_FLAGS`).
pub fn flag_on() -> bool {
    craft_flags::load().enabled(&craft_flags::AI_MCP)
}

const NO_FLAG: &str = "the AI-MCP feature flag is off (ArtCraft/flags.toml or CRAFT_FLAGS)";

const NO_GATEWAY: &str = "the Craft gateway (craft-ai-mcp) is not installed beside the launcher";

/// Allow or cut one app for agents. Rewrites `apps.json` so a running gateway picks up the change.
pub fn set_app(id: &str, enabled_flag: bool, services: &[InstalledApp]) -> Result<(), String> {
    if !services.iter().any(|s| s.id == id && s.cli_path.as_ref().is_some_and(|p| p.is_absolute())) {
        return Err(format!("no installed Craft app `{id}` with an MCP CLI"));
    }
    let dir = mcp_dir().ok_or("couldn't find the per-user configuration folder")?;
    let _guard = lock();
    if enabled_flag && !flag_on() {
        return Err(NO_FLAG.into());
    }
    let mut consent = read_consent(&dir);
    migrate_consent_from_apps(&dir, &mut consent);
    let access = consent.apps.get(id).map(|a| a.access).unwrap_or_default();
    consent.apps.insert(id.to_string(), ConsentApp { enabled: enabled_flag, access });
    write_consent(&dir, &consent)?;
    if enabled_flag {
        let src = locate_gateway().ok_or(NO_GATEWAY)?;
        install_gateway(&src, &dir)?;
    }
    write_apps(&dir, services)
}

/// Change how far agents may use an allowed app.
pub fn set_app_access(id: &str, access: McpAppAccess, services: &[InstalledApp]) -> Result<(), String> {
    if !services.iter().any(|s| s.id == id && s.cli_path.as_ref().is_some_and(|p| p.is_absolute())) {
        return Err(format!("no installed Craft app `{id}` with an MCP CLI"));
    }
    let dir = mcp_dir().ok_or("couldn't find the per-user configuration folder")?;
    let _guard = lock();
    if !flag_on() {
        return Err(NO_FLAG.into());
    }
    let mut consent = read_consent(&dir);
    migrate_consent_from_apps(&dir, &mut consent);
    let enabled_flag = consent.apps.get(id).is_some_and(|a| a.enabled);
    consent.apps.insert(id.to_string(), ConsentApp { enabled: enabled_flag, access: access.into() });
    write_consent(&dir, &consent)?;
    write_apps(&dir, services)
}

/// Add the gateway entry to `client`, or remove it. Adding needs at least one app allowed; the
/// entry names the gateway copy in [`mcp_dir`].
pub fn set_client(client: McpClient, added: bool) -> Result<(), String> {
    let (config, _) = client_paths(client).ok_or("couldn't find the home folder")?;
    let dir = mcp_dir().ok_or("couldn't find the per-user configuration folder")?;
    if !added {
        return unregister(&config, &gateway_copy(&dir));
    }
    if !flag_on() {
        return Err(NO_FLAG.into());
    }
    let _guard = lock();
    if !enabled(&dir) {
        return Err("allow at least one Craft app under Settings › AI agents first".into());
    }
    let copy = gateway_copy(&dir);
    let gateway = match locate_gateway() {
        Some(src) => install_gateway(&src, &dir)?,
        None if copy.is_file() => copy,
        None => return Err(NO_GATEWAY.into()),
    };
    register(&config, &gateway)
}

/// Whether the launcher can restart `client` here: Claude Desktop on Windows and macOS. The other
/// clients are left to the person (Claude Code runs in their terminal sessions).
pub fn restartable(client: McpClient) -> bool {
    client == McpClient::ClaudeDesktop && (cfg!(windows) || cfg!(target_os = "macos"))
}

/// Quit `client` and start it again, so it loads the entry just added.
pub fn restart_client(client: McpClient) -> Result<(), String> {
    if !restartable(client) {
        return Err(format!("the launcher can't restart {} here; restart it yourself", client_name(client)));
    }
    crate::process::restart_claude_desktop()
}

#[cfg(test)]
#[path = "agents_tests.rs"]
mod tests;
