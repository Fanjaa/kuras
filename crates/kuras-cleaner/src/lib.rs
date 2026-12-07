pub mod audit;

use audit::{AuditEntry, append_audit, default_audit_path};
use kuras_core::os::{OsProvider, disk_free, find_binary, run_command_full};
use kuras_core::safety::{SafetyContext, check_path};
use kuras_core::{CommandAction, Item, ItemKind, ScanReport, now_unix};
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
            if let Err(reason) = check_path(&item.path, ctx) {
                return ItemCleanResult {
                    id: item.id.clone(),
                    name: item.name.clone(),
                    path: item.path.clone(),
                    bytes: 0,
                    success: false,
                    action: "blocked".into(),
                    error: Some(format!("Diblokir oleh safety guard: {reason}")),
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

fn run_allowlisted_command(action: &CommandAction, extra_bins: &[PathBuf]) -> Result<(), String> {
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
}
