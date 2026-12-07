pub mod apps;
pub mod dev_projects;
pub mod docker;
pub mod large_files;
pub mod progress;
pub mod rules_scan;
pub mod size;

use kuras_core::os::{OsProvider, current_provider, find_binary};
use kuras_core::recommend;
use kuras_core::{
    Category, CategoryId, CommandAction, Item, Safety, ScanReport, now_unix,
};
use progress::{ProgressCallback, ProgressTracker};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

pub struct ScanOptions {
    pub cancel: Arc<AtomicBool>,
    pub on_progress: Option<ProgressCallback>,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            cancel: Arc::new(AtomicBool::new(false)),
            on_progress: None,
        }
    }
}

/// Bounded thread pool: `min(num_cpus / 2, 4)` so UI and OS stay responsive.
fn build_pool() -> rayon::ThreadPool {
    let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let threads = (cpus / 2).clamp(1, 4);
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("build rayon pool")
}

pub fn scan_system(opts: ScanOptions) -> ScanReport {
    let provider = current_provider();
    scan_with_provider(provider.as_ref(), opts)
}

pub fn scan_with_provider(provider: &dyn OsProvider, opts: ScanOptions) -> ScanReport {
    let t0 = Instant::now();
    let started_at = now_unix();
    let tracker = ProgressTracker::new(opts.on_progress, opts.cancel.clone());
    let ctx = provider.safety_context();

    tracker.emit("storage", "Membaca informasi disk & OS", 0.05, None, true);
    let storage = provider.storage_overview();

    let pool = build_pool();
    let (mut all_items, apps, docker_info, home_breakdown) = pool.install(|| {
        tracker.emit("rules", "Memindai cache browser, sistem & package manager", 0.15, None, true);
        let rules = provider.rules();
        let mut items = rules_scan::scan_rules(&rules, &ctx, &opts.cancel, &tracker);

        // pnpm store (command-based prune so content-addressable links stay intact)
        let pnpm_dirs = provider.pnpm_store_dirs();
        let pnpm_bytes: u64 = pnpm_dirs
            .iter()
            .filter(|d| d.exists())
            .map(|d| size::dir_size_and_mtime(d, &opts.cancel).0)
            .sum();
        if pnpm_bytes > 50_000_000 && find_binary("pnpm", &provider.extra_bin_dirs()).is_some()
            && let Some(anchor) = pnpm_dirs.into_iter().find(|d| d.exists())
        {
            items.push(Item::new_command(
                CategoryId::PackageCaches,
                "pnpm store (paket tak terpakai)",
                CommandAction::PnpmStorePrune,
                anchor,
                pnpm_bytes,
                Safety::Safe,
                "Menjalankan `pnpm store prune` untuk menghapus paket yatim di store.",
            ));
        }

        if !tracker.is_cancelled() {
            tracker.emit("dev", "Memindai artefak proyek developer", 0.45, None, true);
            let dev_items = dev_projects::scan_dev_projects(
                provider.home(),
                &provider.walk_excludes(),
                &ctx,
                &opts.cancel,
                &tracker,
            );
            items.extend(dev_items);
        }

        let mut home_breakdown = Vec::new();
        if !tracker.is_cancelled() {
            tracker.emit("files", "Memindai Downloads & file besar", 0.65, None, true);
            items.extend(large_files::scan_downloads(
                &provider.downloads_dir(),
                &ctx,
                &opts.cancel,
                &tracker,
            ));
            let (hb, large) = large_files::scan_home_and_large_files(
                provider.home(),
                &provider.walk_excludes(),
                &ctx,
                &opts.cancel,
                &tracker,
            );
            home_breakdown = hb;
            items.extend(large);
            items.extend(large_files::scan_music_creation(
                &provider.music_creation_dirs(),
                &ctx,
                &opts.cancel,
                &tracker,
            ));
        }

        let apps = if !tracker.is_cancelled() {
            tracker.emit("apps", "Memindai aplikasi & sisa file", 0.85, None, true);
            apps::scan_apps(provider, &ctx, &opts.cancel, &tracker)
        } else {
            vec![]
        };

        let docker_info = if !tracker.is_cancelled() {
            tracker.emit("docker", "Memeriksa Docker", 0.94, None, true);
            let (di, docker_items) = docker::scan_docker(provider);
            items.extend(docker_items);
            Some(di)
        } else {
            None
        };

        (items, apps, docker_info, home_breakdown)
    });

    // Group items into categories
    let mut by_cat: BTreeMap<CategoryId, Vec<Item>> = BTreeMap::new();
    for item in all_items.drain(..) {
        by_cat.entry(item.category).or_default().push(item);
    }
    let categories: Vec<Category> = CategoryId::ALL
        .into_iter()
        .filter_map(|id| by_cat.remove(&id).map(|items| Category::new(id, items)))
        .collect();

    let mut warnings = Vec::new();
    if cfg!(target_os = "macos") {
        let safari_dir = provider.home().join("Library/Safari");
        if safari_dir.exists() && std::fs::read_dir(&safari_dir).is_err() {
            warnings.push("Full Disk Access belum aktif: beberapa folder sistem seperti Safari tidak dapat dipindai.".into());
        }
    }

    let cancelled = tracker.is_cancelled();
    let mut report = ScanReport {
        started_at,
        duration_ms: t0.elapsed().as_millis() as u64,
        cancelled,
        os: provider.os(),
        home: provider.home().to_path_buf(),
        storage,
        categories,
        apps,
        docker: docker_info,
        home_breakdown,
        recommendations: vec![],
        warnings,
    };
    report.recommendations = recommend::generate(&report);
    tracker.emit(
        if cancelled { "cancelled" } else { "done" },
        if cancelled { "Pemindaian dibatalkan" } else { "Pemindaian selesai" },
        1.0,
        None,
        true,
    );
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use kuras_core::os::GenericProvider;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn scans_temp_home_and_respects_cancel() {
        let dir = tempdir().unwrap();
        let cache = dir.path().join(".npm/_cacache");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join("blob"), vec![1u8; 64 * 1024]).unwrap();

        let provider = GenericProvider::new(dir.path());
        let report = scan_with_provider(&provider, ScanOptions::default());
        let pkg = report.category(CategoryId::PackageCaches).unwrap();
        assert!(pkg.safe_bytes >= 64 * 1024);

        // Cancelled scan returns quickly
        let cancel = Arc::new(AtomicBool::new(true));
        let cancelled = scan_with_provider(&provider, ScanOptions { cancel, on_progress: None });
        assert!(cancelled.categories.is_empty());
    }
}
