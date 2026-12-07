pub mod audit;

use audit::{AuditEntry, append_audit, default_audit_path};
use kuras_core::os::{OsProvider, disk_free, find_binary, run_command_full};
use kuras_core::safety::{SafetyContext, check_path_fs};
use kuras_core::{
    CategoryId, CommandAction, Item, ItemKind, Safety, ScanReport, capture_identity, now_unix,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CleanMode {
    #[default]
    Trash,
    Permanent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanRequest {
    pub item_ids: Vec<String>,
    pub mode: CleanMode,
    pub dry_run: bool,
    /// Must be true to permanently delete non-`permanent_only` items.
    pub allow_permanent: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemCleanResult {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub bytes: u64,
    pub success: bool,
    pub action: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanReport {
    pub dry_run: bool,
    pub mode: CleanMode,
    pub items_cleaned: usize,
    pub items_failed: usize,
    pub bytes_freed: u64,
    pub disk_free_before: u64,
    pub disk_free_after: u64,
    pub results: Vec<ItemCleanResult>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreviewStatus {
    Ready,
    ChangedSinceScan,
    Missing,
    Blocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewItem {
    pub id: String,
    pub category: CategoryId,
    pub name: String,
    pub path: PathBuf,
    pub bytes: u64,
    pub safety: Safety,
    pub permanent_only: bool,
    pub status: PreviewStatus,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanupPreviewReport {
    pub mode: CleanMode,
    pub total_items: usize,
    pub ready_count: usize,
    pub safe_count: usize,
    pub review_count: usize,
    pub changed_count: usize,
    pub blocked_count: usize,
    pub missing_count: usize,
    pub total_bytes: u64,
    pub ready_bytes: u64,
    pub items: Vec<PreviewItem>,
}

fn verify_path_target(item: &Item, ctx: &SafetyContext) -> (PreviewStatus, Option<String>) {
    if let Err(reason) = check_path_fs(&item.path, ctx) {
        return (PreviewStatus::Blocked, Some(format!("Diblokir oleh safety guard: {reason}")));
    }

    match std::fs::symlink_metadata(&item.path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return (PreviewStatus::Missing, Some("File atau folder sudah tidak ada di disk.".into()));
        }
        Err(e) => {
            return (PreviewStatus::Blocked, Some(format!("Tidak dapat mengakses target: {e}")));
        }
        Ok(_) => {}
    }

    if let Some(expected) = &item.identity {
        let Some(current) = capture_identity(&item.path) else {
            return (
                PreviewStatus::Blocked,
                Some("Target berubah menjadi symlink atau tidak dapat dibaca.".into()),
            );
        };
        let inode_changed = expected.dev.is_some()
            && (current.dev != expected.dev || current.ino != expected.ino);
        let type_changed = current.is_dir != expected.is_dir;
        let file_changed = !current.is_dir
            && (current.size != expected.size || current.modified != expected.modified);
        let dir_changed = current.is_dir && current.modified != expected.modified;

        if inode_changed || type_changed || file_changed || dir_changed {
            return (
                PreviewStatus::ChangedSinceScan,
                Some("Target berubah sejak pemindaian terakhir. Silakan scan ulang.".into()),
            );
        }
    }

    (PreviewStatus::Ready, None)
}

/// Read-only validation & summary for Cleanup Preview modal before execution.
pub fn preview_cleanup(
    report: &ScanReport,
    req: &CleanRequest,
    provider: &dyn OsProvider,
) -> CleanupPreviewReport {
    let ctx = provider.safety_context();
    let seen_req: HashSet<&str> = req.item_ids.iter().map(String::as_str).collect();

    let mut items = Vec::with_capacity(seen_req.len());
    let mut ready_count = 0usize;
    let mut safe_count = 0usize;
    let mut review_count = 0usize;
    let mut changed_count = 0usize;
    let mut blocked_count = 0usize;
    let mut missing_count = 0usize;
    let mut total_bytes = 0u64;
    let mut ready_bytes = 0u64;

    for id in seen_req {
        let Some(item) = report.find_item(id) else {
            blocked_count += 1;
            items.push(PreviewItem {
                id: id.to_string(),
                category: CategoryId::TempFiles,
                name: "Unknown".into(),
                path: PathBuf::new(),
                bytes: 0,
                safety: Safety::Protected,
                permanent_only: false,
                status: PreviewStatus::Blocked,
                reason: Some("Item tidak ditemukan di hasil pemindaian aktif.".into()),
            });
            continue;
        };

        total_bytes = total_bytes.saturating_add(item.size);
        match item.safety {
            Safety::Safe => safe_count += 1,
            Safety::ReviewRequired => review_count += 1,
            Safety::Protected => {}
        }

        let (status, reason) = match &item.kind {
            ItemKind::Path => verify_path_target(item, &ctx),
            ItemKind::Command { action } => {
                if matches!(
                    action,
                    CommandAction::DockerBuilderPrune
                        | CommandAction::DockerImagePrune
                        | CommandAction::DockerRemoveImage(_)
                        | CommandAction::DockerRemoveContainer(_)
                ) {
                    match ensure_local_docker_context(&provider.extra_bin_dirs()) {
                        Ok(()) => (PreviewStatus::Ready, None),
                        Err(e) => (PreviewStatus::Blocked, Some(e)),
                    }
                } else {
                    (PreviewStatus::Ready, None)
                }
            }
        };

        match status {
            PreviewStatus::Ready => {
                ready_count += 1;
                ready_bytes = ready_bytes.saturating_add(item.size);
            }
            PreviewStatus::ChangedSinceScan => changed_count += 1,
            PreviewStatus::Blocked => blocked_count += 1,
            PreviewStatus::Missing => missing_count += 1,
        }

        items.push(PreviewItem {
            id: item.id.clone(),
            category: item.category,
            name: item.name.clone(),
            path: item.path.clone(),
            bytes: item.size,
            safety: item.safety,
            permanent_only: item.permanent_only,
            status,
            reason,
        });
    }

    CleanupPreviewReport {
        mode: req.mode,
        total_items: items.len(),
        ready_count,
        safe_count,
        review_count,
        changed_count,
        blocked_count,
        missing_count,
        total_bytes,
        ready_bytes,
        items,
    }
}

pub fn execute_clean(
    report: &ScanReport,
    req: &CleanRequest,
    provider: &dyn OsProvider,
) -> CleanReport {
    let ctx = provider.safety_context();
    let extra_bins = provider.extra_bin_dirs();
    let disk_free_before = disk_free(&report.home);
    let mut results = Vec::new();
    let mut bytes_freed: u64 = 0;
    let mut items_cleaned: usize = 0;
    let mut items_failed: usize = 0;

    let seen_req: HashSet<&str> = req.item_ids.iter().map(String::as_str).collect();

    for id in seen_req {
        let Some(item) = report.find_item(id) else {
            items_failed += 1;
            results.push(ItemCleanResult {
                id: id.to_string(),
                name: "Unknown".into(),
                path: PathBuf::new(),
                bytes: 0,
                success: false,
                action: "rejected".into(),
                error: Some("Item tidak ditemukan di hasil pemindaian aktif.".into()),
            });
            continue;
        };

        let res = clean_one(item, req, &ctx, &extra_bins);
        if res.success {
            items_cleaned += 1;
            bytes_freed = bytes_freed.saturating_add(res.bytes);
        } else {
            items_failed += 1;
        }
        results.push(res);
    }

    let disk_free_after = if req.dry_run {
        disk_free_before
    } else {
        disk_free(&report.home)
    };

    if !req.dry_run
        && let Some(audit_path) = default_audit_path()
    {
        let _ = append_audit(
            &audit_path,
            AuditEntry {
                timestamp: now_unix(),
                dry_run: req.dry_run,
                mode: match req.mode {
                    CleanMode::Trash => "trash".into(),
                    CleanMode::Permanent => "permanent".into(),
                },
                items_count: items_cleaned,
                bytes_freed,
                failed_count: items_failed,
            },
        );
    }

    CleanReport {
        dry_run: req.dry_run,
        mode: req.mode,
        items_cleaned,
        items_failed,
        bytes_freed,
        disk_free_before,
        disk_free_after,
        results,
    }
}

fn clean_one(
    item: &Item,
    req: &CleanRequest,
    ctx: &SafetyContext,
    extra_bins: &[PathBuf],
) -> ItemCleanResult {
    match &item.kind {
        ItemKind::Path => {
            let (status, reason) = verify_path_target(item, ctx);
            if status != PreviewStatus::Ready {
                return ItemCleanResult {
                    id: item.id.clone(),
                    name: item.name.clone(),
                    path: item.path.clone(),
                    bytes: 0,
                    success: false,
                    action: match status {
                        PreviewStatus::ChangedSinceScan => "changed_since_scan".into(),
                        PreviewStatus::Missing => "missing".into(),
                        _ => "blocked".into(),
                    },
                    error: reason,
                };
            }

            let use_permanent = item.permanent_only || req.mode == CleanMode::Permanent;
            if use_permanent && !item.permanent_only && !req.allow_permanent {
                return ItemCleanResult {
                    id: item.id.clone(),
                    name: item.name.clone(),
                    path: item.path.clone(),
                    bytes: 0,
                    success: false,
                    action: "rejected".into(),
                    error: Some("Hapus permanen membutuhkan konfirmasi eksplisit.".into()),
                };
            }

            let action_label = if req.dry_run {
                if use_permanent { "dry-run (permanent)" } else { "dry-run (trash)" }
            } else if use_permanent {
                "permanent"
            } else {
                "trash"
            };

            if req.dry_run {
                return ItemCleanResult {
                    id: item.id.clone(),
                    name: item.name.clone(),
                    path: item.path.clone(),
                    bytes: item.size,
                    success: true,
                    action: action_label.into(),
                    error: None,
                };
            }

            let res = if use_permanent {
                remove_permanently(&item.path)
            } else {
                trash::delete(&item.path).map_err(|e| std::io::Error::other(e.to_string()))
            };

            match res {
                Ok(()) => ItemCleanResult {
                    id: item.id.clone(),
                    name: item.name.clone(),
                    path: item.path.clone(),
                    bytes: item.size,
                    success: true,
                    action: action_label.into(),
                    error: None,
                },
                Err(e) => ItemCleanResult {
                    id: item.id.clone(),
                    name: item.name.clone(),
                    path: item.path.clone(),
                    bytes: 0,
                    success: false,
                    action: action_label.into(),
                    error: Some(e.to_string()),
                },
            }
        }
        ItemKind::Command { action } => {
            if req.dry_run {
                return ItemCleanResult {
                    id: item.id.clone(),
                    name: item.name.clone(),
                    path: item.path.clone(),
                    bytes: item.size,
                    success: true,
                    action: format!("dry-run ({})", action.display()),
                    error: None,
                };
            }
            match run_allowlisted_command(action, extra_bins) {
                Ok(()) => ItemCleanResult {
                    id: item.id.clone(),
                    name: item.name.clone(),
                    path: item.path.clone(),
                    bytes: item.size,
                    success: true,
                    action: action.display(),
                    error: None,
                },
                Err(e) => ItemCleanResult {
                    id: item.id.clone(),
                    name: item.name.clone(),
                    path: item.path.clone(),
                    bytes: 0,
                    success: false,
                    action: action.display(),
                    error: Some(e),
                },
            }
        }
    }
}

fn remove_permanently(path: &Path) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    if meta.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    }
}

fn is_valid_docker_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('-')
        && id.len() <= 128
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

fn ensure_local_docker_context(extra_bins: &[PathBuf]) -> Result<(), String> {
    let Some(bin) = find_binary("docker", extra_bins) else {
        return Err("docker tidak ditemukan".into());
    };
    let out = run_command_full(&bin, &["context", "show"], Duration::from_secs(5))
        .map_err(|e| e.to_string())?;
    if !out.success {
        return Ok(());
    }
    let ctx_name = out.stdout.trim();
    if ctx_name.is_empty() || matches!(ctx_name, "default" | "desktop-linux" | "orbstack" | "colima") {
        return Ok(());
    }
    Err(format!(
        "Docker context '{ctx_name}' bukan context lokal default; cleanup dinonaktifkan demi keamanan."
    ))
}

fn run_allowlisted_command(action: &CommandAction, extra_bins: &[PathBuf]) -> Result<(), String> {
    if matches!(
        action,
        CommandAction::DockerBuilderPrune
            | CommandAction::DockerImagePrune
            | CommandAction::DockerRemoveImage(_)
            | CommandAction::DockerRemoveContainer(_)
    ) {
        ensure_local_docker_context(extra_bins)?;
    }
    let (bin_name, args): (&str, Vec<&str>) = match action {
        CommandAction::DockerBuilderPrune => ("docker", vec!["builder", "prune", "-f"]),
        CommandAction::DockerImagePrune => ("docker", vec!["image", "prune", "-a", "-f"]),
        CommandAction::DockerRemoveImage(id) => {
            if !is_valid_docker_id(id) {
                return Err("ID image Docker tidak valid.".into());
            }
            ("docker", vec!["rmi", id.as_str()])
        }
        CommandAction::DockerRemoveContainer(id) => {
            if !is_valid_docker_id(id) {
                return Err("ID container Docker tidak valid.".into());
            }
            ("docker", vec!["rm", id.as_str()])
        }
        CommandAction::PnpmStorePrune => ("pnpm", vec!["store", "prune"]),
        CommandAction::EmptyRecycleBin => {
            #[cfg(windows)]
            {
                use windows_sys::Win32::UI::Shell::{
                    SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHEmptyRecycleBinW,
                };
                let hr = unsafe {
                    SHEmptyRecycleBinW(
                        std::ptr::null_mut(),
                        std::ptr::null(),
                        SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
                    )
                };
                return if hr == 0 {
                    Ok(())
                } else {
                    Err(format!("Gagal mengosongkan Recycle Bin (HRESULT: 0x{hr:08x})"))
                };
            }
            #[cfg(not(windows))]
            {
                return Err("EmptyRecycleBin hanya tersedia di Windows.".into());
            }
        }
    };
    let bin = find_binary(bin_name, extra_bins).ok_or_else(|| format!("{bin_name} tidak ditemukan"))?;
    let out = run_command_full(&bin, &args, Duration::from_secs(60)).map_err(|e| e.to_string())?;
    if out.success {
        Ok(())
    } else {
        Err(if out.stderr.trim().is_empty() { "Perintah gagal".into() } else { out.stderr.trim().to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kuras_core::os::GenericProvider;
    use kuras_core::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn dry_run_does_not_delete_and_permanent_requires_opt_in() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("cache_dir");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("a.bin"), vec![1u8; 4096]).unwrap();

        let item = Item::new_path(
            CategoryId::AppCache,
            "cache_dir",
            target.clone(),
            4096,
            None,
            Safety::Safe,
            "Cache",
        );
        let id = item.id.clone();
        let provider = GenericProvider::new(dir.path());
        let report = ScanReport {
            started_at: 0,
            duration_ms: 1,
            cancelled: false,
            os: OsKind::Linux,
            home: dir.path().to_path_buf(),
            storage: provider.storage_overview(),
            categories: vec![Category::new(CategoryId::AppCache, vec![item])],
            apps: vec![],
            docker: None,
            home_breakdown: vec![],
            recommendations: vec![],
            warnings: vec![],
        };

        // 1. Dry-run keeps file intact
        let dry = execute_clean(
            &report,
            &CleanRequest {
                item_ids: vec![id.clone()],
                mode: CleanMode::Trash,
                dry_run: true,
                allow_permanent: false,
            },
            &provider,
        );
        assert_eq!(dry.items_cleaned, 1);
        assert_eq!(dry.bytes_freed, 4096);
        assert!(target.exists());

        // 2. Permanent without allow_permanent is rejected
        let rejected = execute_clean(
            &report,
            &CleanRequest {
                item_ids: vec![id.clone()],
                mode: CleanMode::Permanent,
                dry_run: false,
                allow_permanent: false,
            },
            &provider,
        );
        assert_eq!(rejected.items_failed, 1);
        assert!(target.exists());

        // 3. Permanent with allow_permanent removes it
        let ok = execute_clean(
            &report,
            &CleanRequest {
                item_ids: vec![id],
                mode: CleanMode::Permanent,
                dry_run: false,
                allow_permanent: true,
            },
            &provider,
        );
        assert_eq!(ok.items_cleaned, 1);
        assert!(!target.exists());
    }

    #[test]
    fn cleaner_blocks_protected_path_even_if_forged_in_report() {
        let dir = tempdir().unwrap();
        let ssh = dir.path().join(".ssh");
        fs::create_dir_all(&ssh).unwrap();
        let forged = Item::new_path(CategoryId::AppCache, ".ssh", ssh.clone(), 100, None, Safety::Safe, "x");
        let id = forged.id.clone();
        let provider = GenericProvider::new(dir.path());
        let report = ScanReport {
            started_at: 0,
            duration_ms: 1,
            cancelled: false,
            os: OsKind::Linux,
            home: dir.path().to_path_buf(),
            storage: provider.storage_overview(),
            categories: vec![Category::new(CategoryId::AppCache, vec![forged])],
            apps: vec![],
            docker: None,
            home_breakdown: vec![],
            recommendations: vec![],
            warnings: vec![],
        };
        let res = execute_clean(
            &report,
            &CleanRequest {
                item_ids: vec![id],
                mode: CleanMode::Permanent,
                dry_run: false,
                allow_permanent: true,
            },
            &provider,
        );
        assert_eq!(res.items_failed, 1);
        assert!(ssh.exists());
    }

    #[test]
    fn cleaner_skips_toctou_changed_file() {
        let dir = tempdir().unwrap();
        let cache = dir.path().join(".cache/kuras-toctou");
        fs::create_dir_all(&cache).unwrap();
        let target = cache.join("blob.bin");
        fs::write(&target, b"original").unwrap();

        let item = Item::new_path(
            CategoryId::AppCache,
            "blob.bin",
            target.clone(),
            8,
            None,
            Safety::Safe,
            "cache",
        );
        let id = item.id.clone();
        let provider = GenericProvider::new(dir.path());
        let report = ScanReport {
            started_at: 0,
            duration_ms: 1,
            cancelled: false,
            os: OsKind::Linux,
            home: dir.path().to_path_buf(),
            storage: provider.storage_overview(),
            categories: vec![Category::new(CategoryId::AppCache, vec![item])],
            apps: vec![],
            docker: None,
            home_breakdown: vec![],
            recommendations: vec![],
            warnings: vec![],
        };

        // Mutate file content/size after scan (simulating TOCTOU race)
        fs::write(&target, b"modified-by-user-after-scan").unwrap();

        let preview = preview_cleanup(
            &report,
            &CleanRequest {
                item_ids: vec![id.clone()],
                mode: CleanMode::Permanent,
                dry_run: true,
                allow_permanent: false,
            },
            &provider,
        );
        assert_eq!(preview.changed_count, 1);
        assert_eq!(preview.ready_count, 0);

        let res = execute_clean(
            &report,
            &CleanRequest {
                item_ids: vec![id],
                mode: CleanMode::Permanent,
                dry_run: false,
                allow_permanent: true,
            },
            &provider,
        );
        assert_eq!(res.items_cleaned, 0);
        assert_eq!(res.items_failed, 1);
        assert_eq!(res.results[0].action, "changed_since_scan");
        assert!(target.exists());
    }

    #[cfg(unix)]
    #[test]
    fn cleaner_rejects_symlink_target_and_escape() {
        use std::os::unix::fs::symlink;

        let dir = tempdir().unwrap();
        let outside = tempdir().unwrap();
        let secret = outside.path().join("secret.txt");
        fs::write(&secret, b"important").unwrap();

        let cache = dir.path().join(".cache");
        fs::create_dir_all(&cache).unwrap();
        let link_file = cache.join("link.bin");
        symlink(&secret, &link_file).unwrap();

        let link_dir = cache.join("escape_dir");
        symlink(outside.path(), &link_dir).unwrap();
        let escaped_target = link_dir.join("secret.txt");

        let item1 = Item::new_path(CategoryId::AppCache, "link.bin", link_file, 9, None, Safety::Safe, "x");
        let item2 = Item::new_path(CategoryId::AppCache, "secret.txt", escaped_target, 9, None, Safety::Safe, "x");
        let id1 = item1.id.clone();
        let id2 = item2.id.clone();

        let provider = GenericProvider::new(dir.path());
        let report = ScanReport {
            started_at: 0,
            duration_ms: 1,
            cancelled: false,
            os: OsKind::Linux,
            home: dir.path().to_path_buf(),
            storage: provider.storage_overview(),
            categories: vec![Category::new(CategoryId::AppCache, vec![item1, item2])],
            apps: vec![],
            docker: None,
            home_breakdown: vec![],
            recommendations: vec![],
            warnings: vec![],
        };

        let preview = preview_cleanup(
            &report,
            &CleanRequest {
                item_ids: vec![id1.clone(), id2.clone()],
                mode: CleanMode::Permanent,
                dry_run: true,
                allow_permanent: false,
            },
            &provider,
        );
        assert_eq!(preview.blocked_count, 2);
        assert_eq!(preview.ready_count, 0);

        let res = execute_clean(
            &report,
            &CleanRequest {
                item_ids: vec![id1, id2],
                mode: CleanMode::Permanent,
                dry_run: false,
                allow_permanent: true,
            },
            &provider,
        );
        assert_eq!(res.items_failed, 2);
        assert!(secret.exists());
    }

    #[test]
    fn cleaner_preserves_parent_with_unselected_siblings() {
        let dir = tempdir().unwrap();
        let cache = dir.path().join(".cache/my-app");
        fs::create_dir_all(&cache).unwrap();
        let selected = cache.join("old.bin");
        let unselected = cache.join("keep.bin");
        fs::write(&selected, b"abc").unwrap();
        fs::write(&unselected, b"xyz").unwrap();

        let item = Item::new_path(CategoryId::AppCache, "old.bin", selected.clone(), 3, None, Safety::Safe, "x");
        let id = item.id.clone();
        let provider = GenericProvider::new(dir.path());
        let report = ScanReport {
            started_at: 0,
            duration_ms: 1,
            cancelled: false,
            os: OsKind::Linux,
            home: dir.path().to_path_buf(),
            storage: provider.storage_overview(),
            categories: vec![Category::new(CategoryId::AppCache, vec![item])],
            apps: vec![],
            docker: None,
            home_breakdown: vec![],
            recommendations: vec![],
            warnings: vec![],
        };

        let res = execute_clean(
            &report,
            &CleanRequest {
                item_ids: vec![id],
                mode: CleanMode::Permanent,
                dry_run: false,
                allow_permanent: true,
            },
            &provider,
        );
        assert_eq!(res.items_cleaned, 1);
        assert!(!selected.exists());
        assert!(cache.exists());
        assert!(unselected.exists());
    }

    #[test]
    fn cleaner_deduplicates_ids_and_handles_partial_failure_or_moved_file() {
        let dir = tempdir().unwrap();
        let cache = dir.path().join(".cache/kuras-part");
        fs::create_dir_all(&cache).unwrap();
        let good = cache.join("good.tmp");
        let moved = cache.join("moved.tmp");
        fs::write(&good, b"12345").unwrap();
        fs::write(&moved, b"67890").unwrap();

        let item_good = Item::new_path(CategoryId::AppCache, "good.tmp", good.clone(), 5, None, Safety::Safe, "x");
        let item_moved = Item::new_path(CategoryId::AppCache, "moved.tmp", moved.clone(), 5, None, Safety::Safe, "x");
        let id_good = item_good.id.clone();
        let id_moved = item_moved.id.clone();

        // Simulate file moved/removed after scan
        fs::remove_file(&moved).unwrap();

        let provider = GenericProvider::new(dir.path());
        let report = ScanReport {
            started_at: 0,
            duration_ms: 1,
            cancelled: false,
            os: OsKind::Linux,
            home: dir.path().to_path_buf(),
            storage: provider.storage_overview(),
            categories: vec![Category::new(CategoryId::AppCache, vec![item_good, item_moved])],
            apps: vec![],
            docker: None,
            home_breakdown: vec![],
            recommendations: vec![],
            warnings: vec![],
        };

        // Pass duplicate id_good + moved item + arbitrary unknown ID
        let res = execute_clean(
            &report,
            &CleanRequest {
                item_ids: vec![id_good.clone(), id_good, id_moved, "arbitrary-unknown-id".into()],
                mode: CleanMode::Permanent,
                dry_run: false,
                allow_permanent: true,
            },
            &provider,
        );
        assert_eq!(res.items_cleaned, 1);
        assert_eq!(res.items_failed, 2);
        assert!(!good.exists());
    }
}
