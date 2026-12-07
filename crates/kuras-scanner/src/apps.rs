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
                format!("Sisa file di {root_label} — aplikasi induknya tidak ditemukan.")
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
        });
    }

    entries.sort_by(|a, b| b.total_bytes.cmp(&a.total_bytes));
    entries
}
