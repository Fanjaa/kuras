use crate::progress::ProgressTracker;
use crate::size::{dir_size_and_mtime, file_disk_bytes};
use jwalk::WalkDir;
use kuras_core::classifier::classify_download;
use kuras_core::format::format_bytes;
use kuras_core::safety::{SafetyContext, finalize_safety};
use kuras_core::{CategoryId, FolderUsage, Item, Safety, now_unix};
use rayon::prelude::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const LARGE_FILE_THRESHOLD: u64 = 100 * 1000 * 1000; // 100 MB
const MAX_LARGE_FILES: usize = 100;

pub fn scan_downloads(
    downloads_dir: &Path,
    ctx: &SafetyContext,
    cancel: &AtomicBool,
    tracker: &ProgressTracker,
) -> Vec<Item> {
    let Ok(rd) = std::fs::read_dir(downloads_dir) else { return vec![] };
    let entries: Vec<_> = rd.flatten().collect();
    let now = now_unix();

    entries
        .into_par_iter()
        .filter_map(|e| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let path = e.path();
            let fname = e.file_name().to_string_lossy().into_owned();
            if fname.starts_with('.') {
                return None;
            }
            let Ok(ft) = e.file_type() else { return None };
            if ft.is_symlink() {
                return None;
            }
            let (size, modified) = dir_size_and_mtime(&path, cancel);
            if size < 100_000 {
                return None;
            }
            let (cat, base_safety, reason) =
                classify_download(&fname, ft.is_dir(), modified, now, 90)?;
            let safety = finalize_safety(base_safety, &path, ctx)?;
            tracker.add_found(1, size);
            tracker.emit("files", "Memindai Downloads & installer", 0.65, Some(&fname), false);
            Some(Item::new_path(cat, fname, path, size, modified, safety, reason))
        })
        .collect()
}

pub fn scan_home_and_large_files(
    home: &Path,
    excludes: &[PathBuf],
    ctx: &SafetyContext,
    cancel: &AtomicBool,
    tracker: &ProgressTracker,
) -> (Vec<FolderUsage>, Vec<Item>) {
    let exclude_set: HashSet<PathBuf> = excludes.iter().cloned().collect();
    let Ok(rd) = std::fs::read_dir(home) else {
        return (vec![], vec![]);
    };
    let top_entries: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| !exclude_set.contains(p))
        .collect();

    // 1. Top-level folder breakdown in $HOME
    let mut breakdown: Vec<FolderUsage> = top_entries
        .par_iter()
        .filter_map(|p| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let name = p.file_name()?.to_string_lossy().into_owned();
            let (bytes, _) = dir_size_and_mtime(p, cancel);
            if bytes < 10_000_000 {
                return None;
            }
            tracker.emit("files", "Menghitung ukuran folder Home", 0.72, Some(&name), false);
            Some(FolderUsage { name, path: p.clone(), bytes })
        })
        .collect();
    breakdown.sort_by(|a, b| b.bytes.cmp(&a.bytes));

    // 2. Large files (> 100 MB) across Home (skipping Library, .Trash, .git, node_modules, target)
    let mut large: Vec<Item> = Vec::new();
    for root in &top_entries {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let Ok(meta) = std::fs::symlink_metadata(root) else { continue };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_file() {
            let sz = file_disk_bytes(&meta);
            if sz >= LARGE_FILE_THRESHOLD
                && let Some(safety) = finalize_safety(Safety::ReviewRequired, root, ctx)
            {
                let name = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let mtime = meta.modified().ok().and_then(kuras_core::system_time_to_unix);
                large.push(Item::new_path(
                    CategoryId::LargeFiles,
                    name,
                    root.clone(),
                    sz,
                    mtime,
                    safety,
                    format!("File besar ({}). Pastikan sudah tidak diperlukan sebelum dihapus.", format_bytes(sz)),
                ));
            }
            continue;
        }

        for entry in WalkDir::new(root)
            .follow_links(false)
            .skip_hidden(false)
            .parallelism(jwalk::Parallelism::Serial)
            .process_read_dir(|_depth, _path, _state, children| {
                children.retain(|res| {
                    let Ok(e) = res else { return false };
                    let name = e.file_name.to_string_lossy();
                    !matches!(name.as_ref(), ".git" | "node_modules" | "target" | ".Trash")
                });
            })
        {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let Ok(e) = entry else { continue };
            if !e.file_type().is_file() {
                continue;
            }
            let Ok(m) = e.metadata() else { continue };
            let sz = file_disk_bytes(&m);
            if sz < LARGE_FILE_THRESHOLD {
                continue;
            }
            let path = e.path();
            let Some(safety) = finalize_safety(Safety::ReviewRequired, &path, ctx) else {
                continue;
            };
            let name = e.file_name().to_string_lossy().into_owned();
            let mtime = m.modified().ok().and_then(kuras_core::system_time_to_unix);
            tracker.add_found(1, sz);
            tracker.emit("files", "Mencari file besar (>100 MB)", 0.78, Some(&name), false);
            large.push(Item::new_path(
                CategoryId::LargeFiles,
                name,
                path,
                sz,
                mtime,
                safety,
                format!("File besar ({}). Pastikan sudah tidak diperlukan sebelum dihapus.", format_bytes(sz)),
            ));
        }
    }

    large.sort_by(|a, b| b.size.cmp(&a.size));
    large.truncate(MAX_LARGE_FILES);

    (breakdown, large)
}

pub fn scan_music_creation(
    dirs: &[(PathBuf, &'static str)],
    ctx: &SafetyContext,
    cancel: &AtomicBool,
    tracker: &ProgressTracker,
) -> Vec<Item> {
    dirs.par_iter()
        .filter_map(|(path, label)| {
            if cancel.load(Ordering::Relaxed) || !path.exists() {
                return None;
            }
            let (size, mtime) = dir_size_and_mtime(path, cancel);
            if size < 10_000_000 {
                return None;
            }
            let safety = finalize_safety(Safety::ReviewRequired, path, ctx)?;
            tracker.add_found(1, size);
            Some(Item::new_path(
                CategoryId::MusicCreation,
                *label,
                path.clone(),
                size,
                mtime,
                safety,
                "Konten audio GarageBand/Logic. Bisa diunduh ulang lewat Sound Library jika diperlukan.",
            ))
        })
        .collect()
}

fn is_video_ext(lower: &str) -> bool {
    matches!(
        lower.rsplit('.').next(),
        Some("mp4" | "mov" | "mkv" | "avi" | "webm" | "m4v")
    )
}

fn is_image_ext(lower: &str) -> bool {
    matches!(
        lower.rsplit('.').next(),
        Some("png" | "jpg" | "jpeg" | "heic" | "webp" | "gif" | "bmp" | "raw" | "cr2" | "nef" | "arw")
    )
}

fn is_screenshot_name(lower: &str) -> bool {
    lower.starts_with("screenshot")
        || lower.starts_with("screen shot")
        || lower.starts_with("screen recording")
        || lower.starts_with("tangkapan layar")
        || lower.starts_with("rekaman layar")
        || lower.starts_with("capture")
}

/// Cross-platform media discovery: large videos/recordings, large photos, and old screenshots
/// outside Apple Photos / personal libraries.
pub fn scan_media_files(
    home: &Path,
    ctx: &SafetyContext,
    cancel: &AtomicBool,
    tracker: &ProgressTracker,
) -> Vec<Item> {
    const VIDEO_MIN: u64 = 20 * 1000 * 1000; // 20 MB
    const IMAGE_MIN: u64 = 5 * 1000 * 1000; // 5 MB
    const SCREENSHOT_OLD_SECS: i64 = 30 * 86_400;
    const MAX_MEDIA: usize = 100;

    let now = now_unix();
    let roots = [
        home.join("Desktop"),
        home.join("Downloads"),
        home.join("Movies"),
        home.join("Videos"),
        home.join("Pictures"),
    ];

    let mut media = Vec::new();
    for root in roots {
        if cancel.load(Ordering::Relaxed) || !root.exists() {
            continue;
        }
        for entry in WalkDir::new(&root)
            .max_depth(4)
            .follow_links(false)
            .skip_hidden(true)
            .parallelism(jwalk::Parallelism::Serial)
            .process_read_dir(|_depth, _path, _state, children| {
                children.retain(|res| {
                    let Ok(e) = res else { return false };
                    let name = e.file_name.to_string_lossy().to_lowercase();
                    !name.ends_with(".photoslibrary")
                        && !name.ends_with(".musiclibrary")
                        && !matches!(name.as_str(), ".git" | "node_modules" | "target")
                });
            })
        {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let Ok(e) = entry else { continue };
            if !e.file_type().is_file() {
                continue;
            }
            let name = e.file_name().to_string_lossy().into_owned();
            let lower = name.to_lowercase();
            let is_vid = is_video_ext(&lower);
            let is_img = is_image_ext(&lower);
            if !is_vid && !is_img {
                continue;
            }

            let Ok(m) = e.metadata() else { continue };
            let sz = file_disk_bytes(&m);
            let mtime = m.modified().ok().and_then(kuras_core::system_time_to_unix);
            let age_secs = mtime.map(|t| (now - t).max(0)).unwrap_or(0);
            let screenshot = is_screenshot_name(&lower);

            let reason = if is_vid && sz >= VIDEO_MIN {
                format!("Video / rekaman layar ({}). Periksa sebelum dihapus.", format_bytes(sz))
            } else if screenshot && age_secs >= SCREENSHOT_OLD_SECS && sz >= 50_000 {
                "Screenshot / rekaman lama (>30 hari). Periksa apakah masih dibutuhkan.".into()
            } else if is_img && sz >= IMAGE_MIN {
                format!("Foto / gambar berukuran besar ({}). Periksa sebelum dihapus.", format_bytes(sz))
            } else {
                continue;
            };

            let path = e.path();
            let Some(safety) = finalize_safety(Safety::ReviewRequired, &path, ctx) else {
                continue;
            };
            tracker.add_found(1, sz);
            media.push(Item::new_path(
                CategoryId::MediaFiles,
                name,
                path,
                sz,
                mtime,
                safety,
                reason,
            ));
        }
    }

    media.sort_by(|a, b| b.size.cmp(&a.size));
    media.truncate(MAX_MEDIA);
    media
}
