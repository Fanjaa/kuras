use crate::progress::ProgressTracker;
use crate::size::dir_size_and_mtime;
use kuras_core::os::OsProvider;
use kuras_core::safety::{SafetyContext, finalize_safety};
use kuras_core::{AppEntry, CategoryId, Item, Safety, make_id};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

struct RawApp {
    name: String,
    bundle_id: Option<String>,
    version: Option<String>,
    path: PathBuf,
    size: u64,
    modified: Option<i64>,
}

fn read_macos_plist(app_path: &Path) -> (Option<String>, Option<String>, Option<String>) {
    let plist_path = app_path.join("Contents/Info.plist");
    let Ok(val) = plist::Value::from_file(plist_path) else {
        return (None, None, None);
    };
    let Some(dict) = val.as_dictionary() else {
        return (None, None, None);
    };
    let get = |k: &str| dict.get(k).and_then(|v| v.as_string()).map(String::from);
    (
        get("CFBundleDisplayName").or_else(|| get("CFBundleName")),
        get("CFBundleIdentifier"),
        get("CFBundleShortVersionString"),
    )
}

fn normalize_key(s: &str) -> String {
    s.to_lowercase()
        .trim_end_matches(".app")
        .trim_end_matches(".plist")
        .trim_end_matches(".savedstate")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

struct RegAppInfo {
    reg_key: String,
    name: String,
    version: Option<String>,
    uninstall_command: String,
    estimated_bytes: u64,
}

#[allow(dead_code)]
fn parse_reg_query_uninstall(output: &str) -> Vec<RegAppInfo> {
    let mut results = Vec::new();
    let mut current_key = String::new();
    let mut name: Option<String> = None;
    let mut version: Option<String> = None;
    let mut uninstall: Option<String> = None;
    let mut system_component = false;
    let mut estimated_kb: u64 = 0;

    let flush = |results: &mut Vec<RegAppInfo>,
                 reg_key: &mut String,
                 name: &mut Option<String>,
                 version: &mut Option<String>,
                 uninstall: &mut Option<String>,
                 system_component: &mut bool,
                 estimated_kb: &mut u64| {
        if !*system_component
            && let (Some(n), Some(u)) = (name.take(), uninstall.take())
            && !n.trim().is_empty()
            && !u.trim().is_empty()
        {
            results.push(RegAppInfo {
                reg_key: std::mem::take(reg_key),
                name: n,
                version: version.take(),
                uninstall_command: u,
                estimated_bytes: estimated_kb.saturating_mul(1024),
            });
        }
        *name = None;
        *version = None;
        *uninstall = None;
        *system_component = false;
        *estimated_kb = 0;
    };

    for raw_line in output.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("HKEY_") {
            flush(
                &mut results,
                &mut current_key,
                &mut name,
                &mut version,
                &mut uninstall,
                &mut system_component,
                &mut estimated_kb,
            );
            current_key = line.to_string();
            continue;
        }
        let parts: Vec<&str> = line.splitn(3, "    ").collect();
        if parts.len() < 3 {
            continue;
        }
        let val_name = parts[0].trim();
        let val_data = parts[2].trim();
        match val_name {
            "DisplayName" => name = Some(val_data.to_string()),
            "DisplayVersion" => version = Some(val_data.to_string()),
            "UninstallString" => uninstall = Some(val_data.to_string()),
            "SystemComponent" => {
                system_component = val_data == "0x1" || val_data == "1";
            }
            "EstimatedSize" => {
                if let Some(hex) = val_data.strip_prefix("0x") {
                    estimated_kb = u64::from_str_radix(hex, 16).unwrap_or(0);
                } else {
                    estimated_kb = val_data.parse().unwrap_or(0);
                }
            }
            _ => {}
        }
    }
    flush(
        &mut results,
        &mut current_key,
        &mut name,
        &mut version,
        &mut uninstall,
        &mut system_component,
        &mut estimated_kb,
    );
    results
}

#[cfg(windows)]
fn scan_windows_registry_apps() -> Vec<RegAppInfo> {
    const KEYS: &[&str] = &[
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    let mut out = Vec::new();
    for key in KEYS {
        if let Ok(res) = std::process::Command::new("reg")
            .args(["query", key, "/s"])
            .output()
            && res.status.success()
        {
            let text = String::from_utf8_lossy(&res.stdout);
            out.extend(parse_reg_query_uninstall(&text));
        }
    }
    out
}

#[cfg(not(windows))]
fn scan_windows_registry_apps() -> Vec<RegAppInfo> {
    Vec::new()
}

pub fn scan_apps(
    provider: &dyn OsProvider,
    ctx: &SafetyContext,
    cancel: &AtomicBool,
    tracker: &ProgressTracker,
) -> Vec<AppEntry> {
    let mut app_paths = Vec::new();
    for root in provider.app_roots() {
        let Ok(rd) = std::fs::read_dir(&root) else { continue };
        for entry in rd.flatten() {
            let p = entry.path();
            if cfg!(target_os = "macos") {
                if p.extension().and_then(|e| e.to_str()) == Some("app") {
                    app_paths.push(p);
                }
            } else if p.is_dir() {
                app_paths.push(p);
            }
        }
    }

    let raw_apps: Vec<RawApp> = app_paths
        .into_par_iter()
        .filter_map(|p| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            if finalize_safety(Safety::ReviewRequired, &p, ctx).is_none() {
                return None;
            }
            let (plist_name, bundle_id, version) = if cfg!(target_os = "macos") {
                read_macos_plist(&p)
            } else {
                (None, None, None)
            };
            let fallback_name = p
                .file_stem()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let name = plist_name.unwrap_or(fallback_name);
            let (size, modified) = dir_size_and_mtime(&p, cancel);
            tracker.emit("apps", "Memindai aplikasi terpasang", 0.85, Some(&name), false);
            Some(RawApp { name, bundle_id, version, path: p, size, modified })
        })
        .collect();

    // Index installed apps by normalized name and normalized bundle_id
    let mut app_by_key: HashMap<String, usize> = HashMap::new();
    let mut entries: Vec<AppEntry> = Vec::with_capacity(raw_apps.len());
    for (idx, a) in raw_apps.into_iter().enumerate() {
        let name_key = normalize_key(&a.name);
        if !name_key.is_empty() {
            app_by_key.insert(name_key, idx);
        }
        if let Some(bid) = &a.bundle_id {
            app_by_key.insert(normalize_key(bid), idx);
            if let Some(last) = bid.split('.').next_back() {
                app_by_key.entry(normalize_key(last)).or_insert(idx);
            }
        }
        let app_item = Item::new_path(
            CategoryId::Apps,
            a.name.clone(),
            a.path.clone(),
            a.size,
            a.modified,
            Safety::ReviewRequired,
            "Aplikasi terpasang. Menghapusnya memindahkan aplikasi ke Trash.",
        );
        let id = make_id(CategoryId::Apps, &a.path.to_string_lossy());
        entries.push(AppEntry {
            id,
            name: a.name,
            bundle_id: a.bundle_id,
            version: a.version,
            app: Some(app_item),
            leftovers: vec![],
            total_bytes: a.size,
            orphaned: false,
            has_uninstaller: false,
            uninstall_command: None,
        });
    }

    for reg_app in scan_windows_registry_apps() {
        let name_key = normalize_key(&reg_app.name);
        if name_key.is_empty() {
            continue;
        }
        if let Some(&idx) = app_by_key.get(&name_key) {
            entries[idx].has_uninstaller = true;
            entries[idx].uninstall_command = Some(reg_app.uninstall_command);
            if entries[idx].version.is_none() {
                entries[idx].version = reg_app.version;
            }
            continue;
        }
        let idx = entries.len();
        app_by_key.insert(name_key, idx);
        entries.push(AppEntry {
            id: make_id(CategoryId::Apps, &format!("reg:{}", reg_app.reg_key)),
            name: reg_app.name,
            bundle_id: None,
            version: reg_app.version,
            app: None,
            leftovers: vec![],
            total_bytes: reg_app.estimated_bytes,
            orphaned: false,
            has_uninstaller: true,
            uninstall_command: Some(reg_app.uninstall_command),
        });
    }

    // Scan leftover roots
    let mut leftover_candidates: Vec<(PathBuf, String, &'static str)> = Vec::new();
    for (root, root_label) in provider.leftover_roots() {
        let Ok(rd) = std::fs::read_dir(&root) else { continue };
        for entry in rd.flatten() {
            let p = entry.path();
            let fname = entry.file_name().to_string_lossy().into_owned();
            let lower = fname.to_lowercase();
            if lower.starts_with("com.apple.") || lower.starts_with("group.com.apple.") || lower.starts_with("microsoft") {
                continue;
            }
            if finalize_safety(Safety::ReviewRequired, &p, ctx).is_none() {
                continue;
            }
            leftover_candidates.push((p, fname, root_label));
        }
    }

    let leftovers_computed: Vec<(Option<usize>, String, Item)> = leftover_candidates
        .into_par_iter()
        .filter_map(|(p, fname, root_label)| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let (size, modified) = dir_size_and_mtime(&p, cancel);
            if size < 100_000 {
                return None;
            }
            let key = normalize_key(&fname);
            let matched = app_by_key.get(&key).copied().or_else(|| {
                fname
                    .split('.')
                    .next_back()
                    .and_then(|last| app_by_key.get(&normalize_key(last)).copied())
            });
            let reason = if matched.is_some() {
                format!("File pendukung di {root_label}.")
            } else {
                format!("Sisa file di {root_label}, aplikasi induknya tidak ditemukan.")
            };
            let item = Item::new_path(
                CategoryId::Apps,
                format!("{fname} ({root_label})"),
                p,
                size,
                modified,
                Safety::ReviewRequired,
                reason,
            );
            Some((matched, fname, item))
        })
        .collect();

    let mut orphans: HashMap<String, Vec<Item>> = HashMap::new();
    let mut used_ids: HashSet<String> = HashSet::new();
    for (matched, fname, item) in leftovers_computed {
        if !used_ids.insert(item.id.clone()) {
            continue;
        }
        if let Some(idx) = matched {
            entries[idx].total_bytes += item.size;
            entries[idx].leftovers.push(item);
        } else {
            orphans.entry(fname).or_default().push(item);
        }
    }

    for (name, items) in orphans {
        let total_bytes: u64 = items.iter().map(|i| i.size).sum();
        if total_bytes < 5_000_000 {
            continue;
        }
        entries.push(AppEntry {
            id: make_id(CategoryId::Apps, &format!("orphan:{name}")),
            name,
            bundle_id: None,
            version: None,
            app: None,
            leftovers: items,
            total_bytes,
            orphaned: true,
            has_uninstaller: false,
            uninstall_command: None,
        });
    }

    entries.sort_by(|a, b| b.total_bytes.cmp(&a.total_bytes));
    entries
}

#[cfg(test)]
mod tests {
    use super::parse_reg_query_uninstall;

    #[test]
    fn parses_windows_uninstall_registry_output() {
        let sample = "\
HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Git_is1
    DisplayName    REG_SZ    Git
    DisplayVersion    REG_SZ    2.47.0
    UninstallString    REG_SZ    \"C:\\Program Files\\Git\\unins000.exe\"
    EstimatedSize    REG_DWORD    0x40000

HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\SysHidden
    DisplayName    REG_SZ    Hidden Component
    UninstallString    REG_SZ    msiexec /X{123}
    SystemComponent    REG_DWORD    0x1
";
        let apps = parse_reg_query_uninstall(sample);
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].name, "Git");
        assert_eq!(apps[0].version.as_deref(), Some("2.47.0"));
        assert_eq!(apps[0].estimated_bytes, 0x40000 * 1024);
    }
}
