//! Hardcoded safety blocklist.
//!
//! Every path is checked here **twice**: once by the scanner before it is ever
//! offered to the user, and once more by the cleaner right before deletion.
//! Nothing in this module can be configured at runtime.
//!
//! Matching is done on a normalized, lower-cased, `/`-separated string so the
//! same rules work for macOS, Windows and Linux paths (and are unit-testable on
//! any host).

use crate::model::{OsKind, Safety};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct SafetyContext {
    pub home: PathBuf,
    pub os: OsKind,
}

impl SafetyContext {
    pub fn new(home: impl Into<PathBuf>, os: OsKind) -> Self {
        Self { home: home.into(), os }
    }

    pub fn current() -> Self {
        Self::new(dirs::home_dir().unwrap_or_else(|| PathBuf::from("/")), OsKind::current())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, thiserror::Error)]
#[serde(tag = "kind", content = "detail", rename_all = "snake_case")]
pub enum BlockReason {
    #[error("path must be absolute")]
    NotAbsolute,
    #[error("path contains '..'")]
    ParentTraversal,
    #[error("root or top-level folder")]
    Root,
    #[error("core operating system path: {0}")]
    SystemPath(String),
    #[error("personal root folder cannot be deleted as a whole: {0}")]
    PersonalRoot(String),
    #[error("credentials / secrets: {0}")]
    Credentials(String),
    #[error("browser private data (only Cache & Code Cache are allowed)")]
    BrowserPrivateData,
    #[error("local database: {0}")]
    Database(String),
    #[error("Docker volumes / VM disk: {0}")]
    DockerData(String),
    #[error("personal library or synced storage: {0}")]
    PersonalLibrary(String),
    #[error("version control data: {0}")]
    VersionControl(String),
    #[error("symlink target cannot be deleted directly")]
    SymlinkTarget,
    #[error("reparse point cannot be deleted")]
    ReparsePoint,
    #[error("symlink escapes allowed root: {0}")]
    SymlinkEscape(String),
    #[error("UNC / network path is not supported: {0}")]
    NetworkPath(String),
}

/// Normalize a path to a lower-case, forward-slash string without trailing slash.
/// Strips Windows extended-length prefixes (`\\?\` and `\\?\UNC\`) so rules
/// cannot be bypassed via `\\?\C:\Windows\...`.
pub fn normalize(path: &Path) -> String {
    let mut s = path.to_string_lossy().replace('\\', "/").to_lowercase();
    if let Some(rest) = s.strip_prefix("//?/unc/") {
        s = format!("//{rest}");
    } else if let Some(rest) = s.strip_prefix("//?/") {
        s = rest.to_string();
    }
    while s.contains("//") && !s.starts_with("//") {
        s = s.replace("//", "/");
    }
    while s.len() > 1 && s.ends_with('/') && !(s.len() == 3 && s.as_bytes()[1] == b':') {
        s.pop();
    }
    s
}

fn has_drive(n: &str) -> bool {
    let b = n.as_bytes();
    b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

fn is_absolute(n: &str) -> bool {
    n.starts_with('/') || (has_drive(n) && n[2..].starts_with('/'))
}

/// Path without the drive letter (`c:/windows` -> `/windows`).
fn drive_relative(n: &str) -> &str {
    if has_drive(n) { &n[2..] } else { n }
}

fn starts_with_dir(n: &str, prefix: &str) -> bool {
    n == prefix || (n.starts_with(prefix) && n.as_bytes().get(prefix.len()) == Some(&b'/'))
}

/// macOS / Linux core paths.
const UNIX_SYSTEM_PREFIXES: &[&str] = &[
    "/system",
    "/system/volumes/vm",
    "/bin",
    "/sbin",
    "/usr",
    "/etc",
    "/dev",
    "/boot",
    "/proc",
    "/private/etc",
    "/private/var/db",
    "/private/var/vm",
    "/private/var/root",
    "/var/db",
    "/var/vm",
    "/var/lib",
    "/library/keychains",
    "/library/apple",
    "/library/extensions",
    "/library/launchdaemons",
    "/library/security",
    "/opt/homebrew/var",
    "/opt/homebrew/cellar",
];

/// Windows core paths (drive-relative).
const WINDOWS_SYSTEM_PREFIXES: &[&str] = &[
    "/windows",
    "/program files",
    "/program files (x86)",
    "/programdata",
    "/system volume information",
    "/recovery",
    "/boot",
    "/pagefile.sys",
    "/hiberfil.sys",
    "/swapfile.sys",
];

/// Narrow exceptions inside Windows system folders that are well-known caches.
const WINDOWS_ALLOWED_INSIDE_SYSTEM: &[&str] = &["/windows/softwaredistribution/download", "/windows/temp"];

/// Folders directly in $HOME that may never be deleted as a whole.
const PERSONAL_ROOTS: &[&str] = &[
    "documents",
    "desktop",
    "downloads",
    "pictures",
    "movies",
    "music",
    "videos",
    "library",
    "appdata",
    "applications",
    "public",
    "onedrive",
    "dropbox",
    "google drive",
    "icloud drive",
    "creative cloud files",
];

/// Personal folders whose *contents* are always at least `ReviewRequired`.
const PERSONAL_CONTENT_ROOTS: &[&str] = &[
    "documents", "desktop", "downloads", "pictures", "movies", "music", "videos", "onedrive", "dropbox",
];

const CREDENTIAL_DIRS: &[&str] = &[
    ".ssh",
    ".gnupg",
    ".gpg",
    ".aws",
    ".azure",
    ".kube",
    ".password-store",
    ".docker",
    "keychains",
    "1password",
    ".config/gcloud",
];

const CREDENTIAL_FILES: &[&str] = &[
    "id_rsa",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
    "known_hosts",
    "authorized_keys",
    ".netrc",
    ".npmrc",
    ".pypirc",
    ".pgpass",
    ".git-credentials",
    "credentials",
    "credentials.json",
];

const CREDENTIAL_EXTS: &[&str] = &[
    ".pem", ".key", ".p12", ".pfx", ".kdbx", ".ovpn", ".keychain", ".keychain-db", ".gpg", ".asc",
];

const DATABASE_EXTS: &[&str] = &[
    ".sqlite", ".sqlite3", ".sqlite-wal", ".sqlite-shm", ".db", ".db-wal", ".db-shm", ".realm", ".mdb",
    ".accdb", ".ibd", ".frm", ".rdb", ".aof",
];

const DATABASE_DIRS: &[&str] = &[
    "postgres", "postgresql", "pgdata", "mysql", "mariadb", "mongodb", "mongo", "redis", "dbngin", "couchdb",
    "elasticsearch",
];

const DOCKER_MARKERS: &[&str] = &[
    "docker.raw",
    "docker.qcow2",
    "com.docker.docker",
    "ext4.vhdx",
    "docker_data.vhdx",
    ".orbstack",
    ".colima",
    ".lima",
    "podman",
];

/// Components that mark personal libraries / synced stores.
const PERSONAL_LIBRARY_DIRS: &[&str] = &[
    "mobile documents",
    "cloudstorage",
    "messages",
    "mail",
    "cookies",
    "accounts",
    "calendars",
    "addressbook",
    "passes",
];

const PERSONAL_LIBRARY_SUFFIXES: &[&str] = &[".photoslibrary", ".musiclibrary", ".tvlibrary", ".aplibrary", ".photolibrary"];

const BROWSER_MARKERS: &[&str] = &[
    "/google/chrome",
    "/chromium",
    "/bravesoftware",
    "/microsoft edge",
    "/microsoft/edge",
    "/firefox",
    "/mozilla",
    "/safari",
    "com.apple.safari",
    "/arc/",
    "/vivaldi",
    "/opera",
    "com.operasoftware",
];

const BROWSER_CACHE_COMPONENTS: &[&str] = &["cache", "code cache", "cache2", "cache_data"];

const BROWSER_PRIVATE_COMPONENTS: &[&str] = &[
    "cookies",
    "login data",
    "login data for account",
    "history",
    "bookmarks",
    "web data",
    "local storage",
    "session storage",
    "sessions",
    "indexeddb",
    "key4.db",
    "logins.json",
    "places.sqlite",
    "cookies.sqlite",
    "preferences",
    "secure preferences",
    "local state",
    "extensions",
];

/// Check whether `path` may ever be offered for deletion / deleted.
pub fn check_path(path: &Path, ctx: &SafetyContext) -> Result<(), BlockReason> {
    let n = normalize(path);
    if n.starts_with("//") {
        return Err(BlockReason::NetworkPath(n));
    }
    if n.is_empty() || !is_absolute(&n) {
        return Err(BlockReason::NotAbsolute);
    }
    let comps: Vec<&str> = n.split('/').filter(|c| !c.is_empty()).collect();
    if comps.iter().any(|c| *c == "..") {
        return Err(BlockReason::ParentTraversal);
    }
    let depth = if has_drive(&n) { comps.len().saturating_sub(1) } else { comps.len() };
    if depth <= 1 {
        return Err(BlockReason::Root);
    }

    // --- home directory itself, its ancestors, and personal root folders ---
    let home = normalize(&ctx.home);
    if !home.is_empty() && home != "/" {
        if n == home || starts_with_dir(&home, &n) {
            return Err(BlockReason::PersonalRoot(n));
        }
        if let Some(rest) = n.strip_prefix(&home).and_then(|r| r.strip_prefix('/'))
            && !rest.contains('/')
            && PERSONAL_ROOTS.contains(&rest)
        {
            return Err(BlockReason::PersonalRoot(rest.to_string()));
        }
    }

    // --- OS core paths ---
    let rel = drive_relative(&n);
    let windows_exception =
        has_drive(&n) && WINDOWS_ALLOWED_INSIDE_SYSTEM.iter().any(|p| starts_with_dir(rel, p));
    if has_drive(&n) {
        if !windows_exception && WINDOWS_SYSTEM_PREFIXES.iter().any(|p| starts_with_dir(rel, p)) {
            return Err(BlockReason::SystemPath(n));
        }
    } else if UNIX_SYSTEM_PREFIXES.iter().any(|p| starts_with_dir(&n, p)) {
        return Err(BlockReason::SystemPath(n));
    }
    if n.contains("/library/containers/com.apple.") || n.contains("/library/group containers/group.com.apple.") {
        return Err(BlockReason::SystemPath(n));
    }
    if n.ends_with("/kuras.app")
        || n.contains("/kuras.app/")
        || comps.contains(&"com.user.kuras")
        || comps.last().copied() == Some("kuras.exe")
    {
        return Err(BlockReason::SystemPath(n));
    }

    // --- credentials & secrets ---
    for dir in CREDENTIAL_DIRS {
        if dir.contains('/') {
            if n.contains(&format!("/{dir}")) {
                return Err(BlockReason::Credentials(dir.to_string()));
            }
        } else if comps.contains(dir) {
            return Err(BlockReason::Credentials(dir.to_string()));
        }
    }
    let leaf = *comps.last().unwrap_or(&"");
    if leaf == ".env" || leaf.starts_with(".env.") || CREDENTIAL_FILES.contains(&leaf) {
        return Err(BlockReason::Credentials(leaf.to_string()));
    }
    if CREDENTIAL_EXTS.iter().any(|e| leaf.ends_with(e)) {
        return Err(BlockReason::Credentials(leaf.to_string()));
    }

    // --- version control ---
    if comps.iter().any(|c| *c == ".git" || *c == ".svn" || *c == ".hg") {
        return Err(BlockReason::VersionControl(leaf.to_string()));
    }

    // --- Docker volumes & VM disks ---
    if let Some(m) = DOCKER_MARKERS.iter().find(|m| comps.contains(m)) {
        return Err(BlockReason::DockerData(m.to_string()));
    }
    if n.contains("/docker/volumes") || n.contains("/var/lib/docker") {
        return Err(BlockReason::DockerData("volumes".into()));
    }

    // --- local databases ---
    if DATABASE_EXTS.iter().any(|e| leaf.ends_with(e)) {
        return Err(BlockReason::Database(leaf.to_string()));
    }
    if let Some(c) = comps.iter().find(|c| {
        DATABASE_DIRS.contains(c) || c.starts_with("postgresql@") || c.starts_with("mysql@")
    }) {
        return Err(BlockReason::Database(c.to_string()));
    }

    // --- personal libraries / synced storage ---
    if let Some(c) = comps.iter().find(|c| PERSONAL_LIBRARY_SUFFIXES.iter().any(|s| c.ends_with(s))) {
        return Err(BlockReason::PersonalLibrary(c.to_string()));
    }
    if let Some(lib_idx) = comps.iter().position(|c| *c == "library")
        && let Some(c) = comps[lib_idx + 1..].iter().find(|c| PERSONAL_LIBRARY_DIRS.contains(c))
    {
        return Err(BlockReason::PersonalLibrary(c.to_string()));
    }

    // --- browsers: Cache & Code Cache only ---
    let probe = format!("{n}/");
    if BROWSER_MARKERS.iter().any(|m| probe.contains(m)) {
        if comps.iter().any(|c| BROWSER_PRIVATE_COMPONENTS.contains(c)) {
            return Err(BlockReason::BrowserPrivateData);
        }
        let under_os_cache = !home.is_empty() && starts_with_dir(&n, &format!("{home}/library/caches"));
        let has_cache_component = comps.iter().any(|c| BROWSER_CACHE_COMPONENTS.contains(c));
        if !(under_os_cache || has_cache_component) {
            return Err(BlockReason::BrowserPrivateData);
        }
    }

    Ok(())
}

pub fn is_blocked(path: &Path, ctx: &SafetyContext) -> bool {
    check_path(path, ctx).is_err()
}

/// Filesystem-aware safety check: enforces `check_path`, rejects symlinks/reparse
/// points, and verifies the canonicalized parent does not escape `ctx.home` or
/// point into any protected location.
pub fn check_path_fs(path: &Path, ctx: &SafetyContext) -> Result<(), BlockReason> {
    check_path(path, ctx)?;

    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            return Err(BlockReason::SymlinkTarget);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
            if (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
                return Err(BlockReason::ReparsePoint);
            }
        }
    }

    if let (Some(parent), Some(name)) = (path.parent(), path.file_name())
        && let Ok(canon_parent) = std::fs::canonicalize(parent)
    {
        let canon_target = canon_parent.join(name);
        if let Err(e) = check_path(&canon_target, ctx) {
            return Err(BlockReason::SymlinkEscape(e.to_string()));
        }
        let n_orig = normalize(path);
        let n_home = normalize(&ctx.home);
        if !n_home.is_empty() && n_home != "/" && starts_with_dir(&n_orig, &n_home)
            && let Ok(canon_home) = std::fs::canonicalize(&ctx.home)
            && !canon_parent.starts_with(&canon_home)
        {
            return Err(BlockReason::SymlinkEscape(canon_parent.display().to_string()));
        }
    }

    Ok(())
}

/// Minimum safety label implied by *where* a path lives, regardless of rule.
pub fn safety_floor(path: &Path, ctx: &SafetyContext) -> Safety {
    if is_blocked(path, ctx) {
        return Safety::Protected;
    }
    let n = normalize(path);
    let home = normalize(&ctx.home);
    if let Some(rest) = n.strip_prefix(&home).and_then(|r| r.strip_prefix('/')) {
        let top = rest.split('/').next().unwrap_or("");
        if PERSONAL_CONTENT_ROOTS.contains(&top) {
            return Safety::ReviewRequired;
        }
    }
    if starts_with_dir(drive_relative(&n), "/applications") {
        return Safety::ReviewRequired;
    }
    Safety::Safe
}

/// Combine a rule's label with the location floor. `None` = never offer.
pub fn finalize_safety(rule: Safety, path: &Path, ctx: &SafetyContext) -> Option<Safety> {
    match rule.max(safety_floor(path, ctx)) {
        Safety::Protected => None,
        s => Some(s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mac() -> SafetyContext {
        SafetyContext::new("/Users/dev", OsKind::MacOs)
    }
    fn win() -> SafetyContext {
        SafetyContext::new(r"C:\Users\dev", OsKind::Windows)
    }
    fn blocked(p: &str, c: &SafetyContext) -> bool {
        is_blocked(Path::new(p), c)
    }

    #[test]
    fn blocks_relative_and_traversal() {
        assert_eq!(check_path(Path::new("Library/Caches"), &mac()), Err(BlockReason::NotAbsolute));
        assert_eq!(
            check_path(Path::new("/Users/dev/Library/Caches/../../.ssh"), &mac()),
            Err(BlockReason::ParentTraversal)
        );
    }

    #[test]
    fn blocks_roots_and_home() {
        let c = mac();
        for p in ["/", "/Users", "/Users/dev", "/Users/dev/", "/Applications", "/tmp"] {
            assert!(blocked(p, &c), "{p} should be blocked");
        }
        for p in ["/Users/dev/Documents", "/Users/dev/Downloads", "/Users/dev/Library", "/Users/dev/Desktop"] {
            assert!(matches!(check_path(Path::new(p), &c), Err(BlockReason::PersonalRoot(_))), "{p}");
        }
    }

    #[test]
    fn blocks_os_core() {
        let c = mac();
        for p in [
            "/System/Library/Caches",
            "/System/Volumes/VM/swapfile0",
            "/usr/local/lib",
            "/private/var/vm/sleepimage",
            "/Library/Keychains/System.keychain",
        ] {
            assert!(matches!(check_path(Path::new(p), &c), Err(BlockReason::SystemPath(_))), "{p}");
        }
        let w = win();
        for p in [r"C:\Windows\System32", r"C:\Program Files\App", r"D:\Windows\WinSxS", r"C:\pagefile.sys"] {
            assert!(
                matches!(check_path(Path::new(p), &w), Err(BlockReason::SystemPath(_) | BlockReason::Root)),
                "{p}"
            );
        }
    }

    #[test]
    fn allows_windows_update_cache_exception() {
        let w = win();
        assert!(!blocked(r"C:\Windows\SoftwareDistribution\Download\abc", &w));
        assert!(!blocked(r"C:\Windows\Temp\x.tmp", &w));
        assert!(blocked(r"C:\Windows\SoftwareDistribution\DataStore", &w));
    }

    #[test]
    fn blocks_credentials() {
        let c = mac();
        for p in [
            "/Users/dev/.ssh",
            "/Users/dev/.ssh/id_ed25519",
            "/Users/dev/.gnupg/pubring.kbx",
            "/Users/dev/Library/Keychains/login.keychain-db",
            "/Users/dev/code/app/.env",
            "/Users/dev/code/app/.env.production",
            "/Users/dev/.aws/credentials",
            "/Users/dev/certs/server.pem",
            "/Users/dev/.npmrc",
        ] {
            assert!(matches!(check_path(Path::new(p), &c), Err(BlockReason::Credentials(_))), "{p}");
        }
    }

    #[test]
    fn blocks_docker_volumes() {
        let c = mac();
        for p in [
            "/Users/dev/Library/Containers/com.docker.docker/Data/vms/0/data/Docker.raw",
            "/Users/dev/Library/Containers/com.docker.docker",
            "/Users/dev/.orbstack/data",
        ] {
            assert!(matches!(check_path(Path::new(p), &c), Err(BlockReason::DockerData(_))), "{p}");
        }
        assert!(blocked(r"C:\Users\dev\AppData\Local\Docker\wsl\disk\docker_data.vhdx", &win()));
    }

    #[test]
    fn blocks_databases() {
        let c = mac();
        for p in [
            "/Users/dev/Documents/app/data.sqlite",
            "/Users/dev/Downloads/backup.db",
            "/Users/dev/Library/Application Support/Postgres/var-16",
            "/Users/dev/Library/Application Support/DBngin",
        ] {
            assert!(matches!(check_path(Path::new(p), &c), Err(BlockReason::Database(_))), "{p}");
        }
    }

    #[test]
    fn browser_only_cache_allowed() {
        let c = mac();
        // allowed
        for p in [
            "/Users/dev/Library/Caches/Google/Chrome/Default/Cache",
            "/Users/dev/Library/Application Support/Google/Chrome/Default/Code Cache",
            "/Users/dev/Library/Application Support/BraveSoftware/Brave-Browser/Profile 1/Code Cache",
            "/Users/dev/Library/Caches/com.apple.Safari",
            "/Users/dev/Library/Caches/Firefox/Profiles/abc.default/cache2",
        ] {
            assert!(!blocked(p, &c), "{p} should be allowed");
        }
        // blocked
        for p in [
            "/Users/dev/Library/Application Support/Google/Chrome/Default",
            "/Users/dev/Library/Application Support/Google/Chrome/Default/Cookies",
            "/Users/dev/Library/Application Support/Google/Chrome/Default/Login Data",
            "/Users/dev/Library/Application Support/Google/Chrome/Default/History",
            "/Users/dev/Library/Application Support/Google/Chrome/Default/Bookmarks",
            "/Users/dev/Library/Application Support/Microsoft Edge/Default/Local Storage",
            "/Users/dev/Library/Safari/Bookmarks.plist",
        ] {
            assert!(blocked(p, &c), "{p} should be blocked");
        }
        let w = win();
        assert!(!blocked(r"C:\Users\dev\AppData\Local\Google\Chrome\User Data\Default\Cache", &w));
        assert!(blocked(r"C:\Users\dev\AppData\Local\Google\Chrome\User Data\Default\Network\Cookies", &w));
    }

    #[test]
    fn blocks_personal_libraries_and_vcs() {
        let c = mac();
        assert!(blocked("/Users/dev/Pictures/Photos Library.photoslibrary/originals", &c));
        assert!(blocked("/Users/dev/Library/Mobile Documents/com~apple~CloudDocs/a.pdf", &c));
        assert!(blocked("/Users/dev/Library/Messages/Attachments", &c));
        assert!(blocked("/Users/dev/code/app/.git/objects/pack/big.pack", &c));
    }

    #[test]
    fn allows_typical_cleanables() {
        let c = mac();
        for p in [
            "/Users/dev/Library/Caches/com.spotify.client",
            "/Users/dev/Library/Logs/DiagnosticReports/a.ips",
            "/Users/dev/code/web/node_modules",
            "/Users/dev/code/rs/target",
            "/Users/dev/.npm/_cacache",
            "/Users/dev/Downloads/Installer.dmg",
            "/Applications/Some App.app",
        ] {
            assert!(!blocked(p, &c), "{p} should be allowed");
        }
    }

    #[test]
    fn personal_content_is_review_required() {
        let c = mac();
        assert_eq!(safety_floor(Path::new("/Users/dev/Downloads/a.dmg"), &c), Safety::ReviewRequired);
        assert_eq!(safety_floor(Path::new("/Users/dev/Documents/code/x/node_modules"), &c), Safety::ReviewRequired);
        assert_eq!(safety_floor(Path::new("/Applications/Foo.app"), &c), Safety::ReviewRequired);
        assert_eq!(safety_floor(Path::new("/Users/dev/Library/Caches/foo"), &c), Safety::Safe);
        assert_eq!(finalize_safety(Safety::Safe, Path::new("/Users/dev/.ssh"), &c), None);
        assert_eq!(
            finalize_safety(Safety::Safe, Path::new("/Users/dev/Downloads/a.zip"), &c),
            Some(Safety::ReviewRequired)
        );
    }

    #[test]
    fn blocks_unc_and_windows_long_paths() {
        let w = win();
        for p in [
            r"\\server\share\file.txt",
            "//server/share/file.txt",
            r"\\?\UNC\server\share\file.txt",
        ] {
            assert!(matches!(check_path(Path::new(p), &w), Err(BlockReason::NetworkPath(_))), "{p}");
        }
        assert!(matches!(
            check_path(Path::new(r"\\?\C:\Windows\System32\drivers\etc\hosts"), &w),
            Err(BlockReason::SystemPath(_))
        ));
        assert!(check_path(Path::new(r"\\?\C:\Users\dev\AppData\Local\Temp\cache.tmp"), &w).is_ok());
    }

    #[test]
    fn blocks_self_app_and_data() {
        let c = mac();
        let w = win();
        assert!(blocked("/Applications/Kuras.app", &c));
        assert!(blocked("/Users/dev/Library/Application Support/com.user.kuras", &c));
        assert!(blocked("/Users/dev/Library/Caches/com.user.kuras", &c));
        assert!(blocked(r"C:\Users\dev\AppData\Local\Programs\Kuras\Kuras.exe", &w));
        assert!(!blocked("/Users/dev/Projects/kuras/target", &c));
    }
}
