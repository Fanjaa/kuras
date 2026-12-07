//! Domain model shared by every Kuras crate and serialized 1:1 to the UI.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Safety classification of a cleanup candidate.
///
/// Ordering matters: `Safe < ReviewRequired < Protected`, so `max()` always
/// yields the *more cautious* label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Safety {
    /// Regenerable cache / build artifact. Eligible for "Select All Safe".
    Safe,
    /// Might matter to the user (downloads, large files, apps, active projects).
    /// Never selected automatically.
    ReviewRequired,
    /// Never offered for deletion.
    Protected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OsKind {
    MacOs,
    Windows,
    Linux,
}

impl OsKind {
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            OsKind::MacOs
        } else if cfg!(windows) {
            OsKind::Windows
        } else {
            OsKind::Linux
        }
    }

    pub fn file_manager(&self) -> &'static str {
        match self {
            OsKind::MacOs => "Finder",
            OsKind::Windows => "Explorer",
            OsKind::Linux => "File Manager",
        }
    }
}

/// Which screen / section of the app a category belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    /// "Smart Clean": universal junk for every user.
    System,
    /// "Documents & Files": downloads, installers, large files.
    Files,
    /// "Developer": containers, package caches, projects.
    Dev,
    /// "Apps": uninstaller & leftovers.
    Apps,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ScanScope {
    #[default]
    All,
    System,
    Files,
    Dev,
    Apps,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CategoryId {
    BrowserCache,
    AppCache,
    Logs,
    Trash,
    UpdaterLeftovers,
    TempFiles,
    WindowsUpdate,
    OldInstallers,
    OldDownloads,
    LargeFiles,
    MediaFiles,
    MusicCreation,
    PackageCaches,
    XcodeData,
    DevArtifacts,
    Docker,
    Apps,
}

impl CategoryId {
    pub const ALL: [CategoryId; 17] = [
        CategoryId::BrowserCache,
        CategoryId::AppCache,
        CategoryId::Logs,
        CategoryId::Trash,
        CategoryId::UpdaterLeftovers,
        CategoryId::TempFiles,
        CategoryId::WindowsUpdate,
        CategoryId::OldInstallers,
        CategoryId::OldDownloads,
        CategoryId::LargeFiles,
        CategoryId::MediaFiles,
        CategoryId::MusicCreation,
        CategoryId::PackageCaches,
        CategoryId::XcodeData,
        CategoryId::DevArtifacts,
        CategoryId::Docker,
        CategoryId::Apps,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            CategoryId::BrowserCache => "browser_cache",
            CategoryId::AppCache => "app_cache",
            CategoryId::Logs => "logs",
            CategoryId::Trash => "trash",
            CategoryId::UpdaterLeftovers => "updater_leftovers",
            CategoryId::TempFiles => "temp_files",
            CategoryId::WindowsUpdate => "windows_update",
            CategoryId::OldInstallers => "old_installers",
            CategoryId::OldDownloads => "old_downloads",
            CategoryId::LargeFiles => "large_files",
            CategoryId::MediaFiles => "media_files",
            CategoryId::MusicCreation => "music_creation",
            CategoryId::PackageCaches => "package_caches",
            CategoryId::XcodeData => "xcode_data",
            CategoryId::DevArtifacts => "dev_artifacts",
            CategoryId::Docker => "docker",
            CategoryId::Apps => "apps",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.as_str() == s)
    }

    pub fn group(&self) -> Group {
        use CategoryId::*;
        match self {
            BrowserCache | AppCache | Logs | Trash | UpdaterLeftovers | TempFiles | WindowsUpdate => {
                Group::System
            }
            OldInstallers | OldDownloads | LargeFiles | MediaFiles | MusicCreation => Group::Files,
            PackageCaches | XcodeData | DevArtifacts | Docker => Group::Dev,
            Apps => Group::Apps,
        }
    }

    /// Friendly name (Bahasa Indonesia, matches the UI).
    pub fn title(&self) -> &'static str {
        use CategoryId::*;
        match self {
            BrowserCache => "Cache Browser",
            AppCache => "Cache Aplikasi",
            Logs => "Log & Laporan Crash",
            Trash => "Trash / Recycle Bin",
            UpdaterLeftovers => "Sisa Updater Aplikasi",
            TempFiles => "File Sementara",
            WindowsUpdate => "Cache Windows Update",
            OldInstallers => "File Installer",
            OldDownloads => "Download Lama",
            LargeFiles => "File Besar",
            MediaFiles => "Media & Rekaman",
            MusicCreation => "Music Creation",
            PackageCaches => "Cache Package Manager",
            XcodeData => "Data Xcode & Simulator",
            DevArtifacts => "Artefak Proyek",
            Docker => "Docker",
            Apps => "Aplikasi & Sisa File",
        }
    }

    /// One sentence: "what is this and is it safe to delete?"
    pub fn description(&self) -> &'static str {
        use CategoryId::*;
        match self {
            BrowserCache => "Hanya folder Cache & Code Cache. Bookmark, password, cookie, riwayat, dan sesi login tidak disentuh.",
            AppCache => "File sementara yang dibuat ulang otomatis oleh aplikasi saat dibutuhkan.",
            Logs => "Catatan diagnostik lama. Tidak dibutuhkan untuk menjalankan aplikasi.",
            Trash => "File yang sudah Anda buang. Mengosongkan Trash bersifat permanen.",
            UpdaterLeftovers => "Paket update yang sudah terpasang namun filenya tertinggal.",
            TempFiles => "File sementara sistem & aplikasi yang aman dihapus.",
            WindowsUpdate => "Paket unduhan Windows Update yang sudah terpasang.",
            OldInstallers => "Installer (.dmg, .pkg, .exe, .msi, arsip) yang biasanya tak dibutuhkan setelah aplikasi terpasang.",
            OldDownloads => "File di Downloads yang lama tidak dibuka. Periksa dulu sebelum dihapus.",
            LargeFiles => "File di atas ambang ukuran. Bisa jadi penting, pilih sendiri yang tidak perlu.",
            MediaFiles => "Video besar, rekaman layar, foto besar, dan screenshot lama di luar library sistem.",
            MusicCreation => "Apple Loops & instrumen GarageBand/Logic. Bisa diunduh ulang dari Sound Library.",
            PackageCaches => "Cache unduhan npm, pnpm, yarn, pip, Homebrew, cargo, dan gradle. Bisa diunduh ulang bila perlu.",
            XcodeData => "DerivedData & cache simulator dibuat ulang saat build berikutnya.",
            DevArtifacts => "node_modules, target, dist, dan sejenisnya. Bisa di-install atau build ulang.",
            Docker => "Hanya Build Cache & image tak terpakai. Volume database & container aktif selalu dilindungi.",
            Apps => "Aplikasi beserta file pendukungnya. Hapus hanya yang benar-benar tidak dipakai.",
        }
    }
}

/// Allowlisted shell actions. The cleaner maps these to argv itself, so the
/// UI can never inject arbitrary commands.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "target", rename_all = "snake_case")]
pub enum CommandAction {
    /// `docker builder prune -f`
    DockerBuilderPrune,
    /// `docker image prune -a -f` (never touches volumes or containers)
    DockerImagePrune,
    /// `docker rmi <image_id>`
    DockerRemoveImage(String),
    /// `docker rm <container_id>` (stopped containers only)
    DockerRemoveContainer(String),
    /// `pnpm store prune`
    PnpmStorePrune,
    /// Empty the Windows Recycle Bin via the OS trash API.
    EmptyRecycleBin,
}

impl CommandAction {
    pub fn display(&self) -> String {
        match self {
            CommandAction::DockerBuilderPrune => "docker builder prune -f".into(),
            CommandAction::DockerImagePrune => "docker image prune -a -f".into(),
            CommandAction::DockerRemoveImage(id) => format!("docker rmi {id}"),
            CommandAction::DockerRemoveContainer(id) => format!("docker rm {id}"),
            CommandAction::PnpmStorePrune => "pnpm store prune".into(),
            CommandAction::EmptyRecycleBin => "Empty Recycle Bin".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ItemKind {
    /// A file or directory that will be trashed / deleted.
    Path,
    /// An allowlisted command (Docker prune, pnpm store prune, ...).
    Command { action: CommandAction },
}

/// Extra context for developer project artifacts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub project_name: String,
    pub project_path: PathBuf,
    /// e.g. "node_modules", "target"
    pub artifact: String,
    /// "Node.js", "Rust", ...
    pub ecosystem: String,
    /// Unix seconds of the most recent activity in the project.
    pub last_activity: Option<i64>,
    pub age_days: Option<u32>,
    pub active: bool,
}

/// Snapshot of filesystem identity captured at scan time for TOCTOU verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileIdentity {
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dev: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ino: Option<u64>,
}

/// Capture filesystem identity without following symlinks.
pub fn capture_identity(path: &Path) -> Option<FileIdentity> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if meta.file_type().is_symlink() {
        return None;
    }
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64);
    #[cfg(unix)]
    let (dev, ino) = {
        use std::os::unix::fs::MetadataExt;
        (Some(meta.dev()), Some(meta.ino()))
    };
    #[cfg(not(unix))]
    let (dev, ino) = (None, None);

    Some(FileIdentity {
        is_dir: meta.is_dir(),
        size: meta.len(),
        modified,
        dev,
        ino,
    })
}

/// A single cleanup candidate shown as one row in the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// Stable id (hash of category + path / action).
    pub id: String,
    pub category: CategoryId,
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    /// Unix seconds.
    pub modified: Option<i64>,
    pub safety: Safety,
    /// One human sentence explaining why it's safe / why to check it.
    pub reason: String,
    pub kind: ItemKind,
    /// Item can only be removed permanently (e.g. it's already inside Trash).
    #[serde(default)]
    pub permanent_only: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<ProjectInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<FileIdentity>,
}

impl Item {
    pub fn new_path(
        category: CategoryId,
        name: impl Into<String>,
        path: PathBuf,
        size: u64,
        modified: Option<i64>,
        safety: Safety,
        reason: impl Into<String>,
    ) -> Self {
        let id = make_id(category, &path.to_string_lossy());
        let identity = capture_identity(&path);
        Item {
            id,
            category,
            name: name.into(),
            path,
            size,
            modified,
            safety,
            reason: reason.into(),
            kind: ItemKind::Path,
            permanent_only: false,
            project: None,
            identity,
        }
    }

    pub fn new_command(
        category: CategoryId,
        name: impl Into<String>,
        action: CommandAction,
        anchor: PathBuf,
        size: u64,
        safety: Safety,
        reason: impl Into<String>,
    ) -> Self {
        let id = make_id(category, &action.display());
        Item {
            id,
            category,
            name: name.into(),
            path: anchor,
            size,
            modified: None,
            safety,
            reason: reason.into(),
            kind: ItemKind::Command { action },
            permanent_only: false,
            project: None,
            identity: None,
        }
    }
}

/// FNV-1a 64-bit — tiny, deterministic, dependency-free.
pub fn make_id(category: CategoryId, key: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in category.as_str().bytes().chain([b':']).chain(key.bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    pub id: CategoryId,
    pub group: Group,
    pub title: String,
    pub description: String,
    pub items: Vec<Item>,
    pub total_bytes: u64,
    pub safe_bytes: u64,
}

impl Category {
    pub fn new(id: CategoryId, mut items: Vec<Item>) -> Self {
        items.sort_by(|a, b| b.size.cmp(&a.size));
        let mut c = Category {
            id,
            group: id.group(),
            title: id.title().to_string(),
            description: id.description().to_string(),
            items,
            total_bytes: 0,
            safe_bytes: 0,
        };
        c.recompute();
        c
    }

    pub fn recompute(&mut self) {
        self.total_bytes = self.items.iter().map(|i| i.size).sum();
        self.safe_bytes = self
            .items
            .iter()
            .filter(|i| i.safety == Safety::Safe)
            .map(|i| i.size)
            .sum();
    }
}

// ---------------------------------------------------------------------------
// Storage overview
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiskInfo {
    pub mount_point: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VolumeInfo {
    pub name: String,
    /// APFS role: "System", "Data", "VM", "Preboot", "Recovery", "Update", ...
    pub role: String,
    pub used_bytes: u64,
    pub explanation: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SwapInfo {
    pub total_bytes: u64,
    pub used_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Explainer {
    pub title: String,
    pub body: String,
}

/// Usage of a top-level folder inside the home directory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderUsage {
    pub name: String,
    pub path: PathBuf,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageOverview {
    pub os: OsKind,
    pub os_version: String,
    pub disk: DiskInfo,
    pub volumes: Vec<VolumeInfo>,
    pub swap: Option<SwapInfo>,
    pub uptime_secs: Option<u64>,
    pub snapshots: Vec<String>,
    pub explainers: Vec<Explainer>,
}

// ---------------------------------------------------------------------------
// Docker
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockerUsageRow {
    /// "Images", "Containers", "Local Volumes", "Build Cache"
    pub kind: String,
    pub total_count: u64,
    pub active: u64,
    pub size_bytes: u64,
    pub reclaimable_bytes: u64,
    pub protected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockerImageEntry {
    pub id: String,
    pub repository: String,
    pub tag: String,
    pub size_bytes: u64,
    pub created_since: String,
    pub in_use: bool,
    pub item_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockerContainerEntry {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub running: bool,
    pub size_bytes: u64,
    pub item_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockerVolumeEntry {
    pub name: String,
    pub driver: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockerInfo {
    pub cli_found: bool,
    pub daemon_running: bool,
    pub message: Option<String>,
    pub rows: Vec<DockerUsageRow>,
    pub images: Vec<DockerImageEntry>,
    pub containers: Vec<DockerContainerEntry>,
    pub volumes: Vec<DockerVolumeEntry>,
    pub disk_image_path: Option<PathBuf>,
    /// Bytes actually allocated on disk (sparse file aware).
    pub disk_image_allocated: Option<u64>,
    /// Apparent (maximum) size of the disk image.
    pub disk_image_apparent: Option<u64>,
}

// ---------------------------------------------------------------------------
// Apps
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub bundle_id: Option<String>,
    pub version: Option<String>,
    /// The application bundle itself (None for orphaned leftovers).
    pub app: Option<Item>,
    pub leftovers: Vec<Item>,
    pub total_bytes: u64,
    pub orphaned: bool,
    #[serde(default)]
    pub has_uninstaller: bool,
    /// Kept in Rust memory only; never serialized to or accepted from the UI.
    #[serde(skip)]
    pub uninstall_command: Option<String>,
}

// ---------------------------------------------------------------------------
// Recommendations
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Suggestion,
    Important,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RecommendationAction {
    /// Advice only (e.g. restart the Mac). Kuras never does this itself.
    Advice,
    /// Navigate to and filter the given category.
    ReviewCategory { category: CategoryId },
    /// Select the Safe items of a category (user still has to confirm).
    SelectSafe { category: CategoryId },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recommendation {
    pub id: String,
    pub severity: Severity,
    pub title: String,
    pub body: String,
    pub bytes: Option<u64>,
    pub action: RecommendationAction,
}

// ---------------------------------------------------------------------------
// Scan report
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanReport {
    pub started_at: i64,
    pub duration_ms: u64,
    #[serde(default)]
    pub cancelled: bool,
    pub os: OsKind,
    pub home: PathBuf,
    pub storage: StorageOverview,
    pub categories: Vec<Category>,
    pub apps: Vec<AppEntry>,
    pub docker: Option<DockerInfo>,
    pub home_breakdown: Vec<FolderUsage>,
    pub recommendations: Vec<Recommendation>,
    /// Paths that could not be read (permission denied, ...), truncated.
    pub warnings: Vec<String>,
}

impl ScanReport {
    pub fn category(&self, id: CategoryId) -> Option<&Category> {
        self.categories.iter().find(|c| c.id == id)
    }

    /// Every cleanable item in the report (categories + apps).
    pub fn all_items(&self) -> impl Iterator<Item = &Item> {
        self.categories.iter().flat_map(|c| c.items.iter()).chain(
            self.apps
                .iter()
                .flat_map(|a| a.app.iter().chain(a.leftovers.iter())),
        )
    }

    pub fn find_item(&self, id: &str) -> Option<&Item> {
        self.all_items().find(|i| i.id == id)
    }

    pub fn total_safe_bytes(&self) -> u64 {
        self.all_items()
            .filter(|i| i.safety == Safety::Safe)
            .map(|i| i.size)
            .sum()
    }

    /// Remove items (by id) after a successful clean and recompute totals.
    pub fn remove_items(&mut self, ids: &std::collections::HashSet<String>) {
        for c in &mut self.categories {
            c.items.retain(|i| !ids.contains(&i.id));
            c.recompute();
        }
        for a in &mut self.apps {
            if a.app.as_ref().is_some_and(|i| ids.contains(&i.id)) {
                a.app = None;
            }
            a.leftovers.retain(|i| !ids.contains(&i.id));
            a.total_bytes = a.app.iter().chain(a.leftovers.iter()).map(|i| i.size).sum();
        }
        self.apps.retain(|a| a.app.is_some() || !a.leftovers.is_empty());
    }
}

/// Progress event emitted while scanning.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScanProgress {
    pub phase: String,
    pub label: String,
    /// 0.0 ..= 1.0 over the whole scan.
    pub fraction: f32,
    pub items_found: u64,
    pub bytes_found: u64,
    pub current_path: Option<String>,
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn system_time_to_unix(t: std::time::SystemTime) -> Option<i64> {
    t.duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safety_ordering_is_cautious() {
        assert_eq!(Safety::Safe.max(Safety::ReviewRequired), Safety::ReviewRequired);
        assert_eq!(Safety::ReviewRequired.max(Safety::Protected), Safety::Protected);
    }

    #[test]
    fn ids_are_stable_and_distinct() {
        let a = make_id(CategoryId::Logs, "/a");
        assert_eq!(a, make_id(CategoryId::Logs, "/a"));
        assert_ne!(a, make_id(CategoryId::AppCache, "/a"));
        assert_ne!(a, make_id(CategoryId::Logs, "/b"));
    }

    #[test]
    fn category_parse_roundtrip() {
        for c in CategoryId::ALL {
            assert_eq!(CategoryId::parse(c.as_str()), Some(c));
        }
    }
}
