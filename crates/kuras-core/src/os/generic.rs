use super::{OsProvider, disk_info};
use crate::model::{CategoryId as C, Explainer, OsKind, Safety, StorageOverview};
use crate::rules::CleanRule;
use std::path::{Path, PathBuf};

pub struct GenericProvider {
    home: PathBuf,
}

impl GenericProvider {
    pub fn new(home: impl Into<PathBuf>) -> Self {
        Self { home: home.into() }
    }
}

impl OsProvider for GenericProvider {
    fn os(&self) -> OsKind {
        OsKind::Linux
    }

    fn home(&self) -> &Path {
        &self.home
    }

    fn library_dir(&self) -> PathBuf {
        self.home.join(".local/share")
    }

    fn rules(&self) -> Vec<CleanRule> {
        let h = &self.home;
        let cache = h.join(".cache");
        let dl = "Cache unduhan paket — diunduh ulang otomatis saat dibutuhkan.";
        vec![
            CleanRule::whole(C::BrowserCache, cache.join("google-chrome/*/Cache"), Safety::Safe, "Cache halaman web — aman dihapus.").label("Google Chrome"),
            CleanRule::whole(C::BrowserCache, cache.join("BraveSoftware/Brave-Browser/*/Cache"), Safety::Safe, "Cache halaman web — aman dihapus.").label("Brave"),
            CleanRule::whole(C::BrowserCache, cache.join("mozilla/firefox/*/cache2"), Safety::Safe, "Cache halaman web — aman dihapus.").label("Firefox"),
            CleanRule::whole(C::PackageCaches, h.join(".npm/_cacache"), Safety::Safe, dl).label("npm"),
            CleanRule::whole(C::PackageCaches, cache.join("pip"), Safety::Safe, dl).label("pip"),
            CleanRule::whole(C::PackageCaches, h.join(".cargo/registry/cache"), Safety::Safe, dl).label("Cargo registry"),
            CleanRule::whole(C::PackageCaches, h.join(".gradle/caches"), Safety::Safe, dl).label("Gradle"),
        ]
    }

    fn app_roots(&self) -> Vec<PathBuf> {
        vec![]
    }

    fn leftover_roots(&self) -> Vec<(PathBuf, &'static str)> {
        vec![]
    }

    fn docker_disk_images(&self) -> Vec<PathBuf> {
        vec![]
    }

    fn pnpm_store_dirs(&self) -> Vec<PathBuf> {
        vec![self.home.join(".local/share/pnpm/store")]
    }

    fn extra_bin_dirs(&self) -> Vec<PathBuf> {
        vec![self.home.join(".local/bin"), self.home.join(".local/share/pnpm")]
    }

    fn storage_overview(&self) -> StorageOverview {
        StorageOverview {
            os: OsKind::Linux,
            os_version: "Linux".into(),
            disk: disk_info(&self.home),
            volumes: vec![],
            swap: None,
            uptime_secs: None,
            snapshots: vec![],
            explainers: vec![Explainer {
                title: "Cache & Build Artifacts".into(),
                body: "Sebagian besar cache aplikasi dan package manager tersimpan di ~/.cache dan folder dotfile.".into(),
            }],
        }
    }
}
