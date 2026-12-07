use jwalk::WalkDir;
use std::fs::Metadata;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// Actual disk bytes used by a file (handles sparse files on Unix).
pub fn file_disk_bytes(meta: &Metadata) -> u64 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let blocks = meta.blocks();
        if blocks > 0 {
            return blocks * 512;
        }
    }
    meta.len()
}

/// Fast, streaming directory size calculation without retaining file lists.
/// Returns `(total_bytes, latest_mtime_unix)`.
pub fn dir_size_and_mtime(path: &Path, cancel: &AtomicBool) -> (u64, Option<i64>) {
    if cancel.load(Ordering::Relaxed) {
        return (0, None);
    }
    let meta = match std::fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return (0, None),
    };
    let mut latest = meta.modified().ok().and_then(kuras_core::system_time_to_unix);
    if meta.is_file() {
        return (file_disk_bytes(&meta), latest);
    }
    if meta.file_type().is_symlink() {
        return (0, latest);
    }

    let mut total: u64 = 0;
    // Use Serialism inside jwalk because outer scan already parallelizes across items.
    // This keeps thread count bounded and memory usage minimal.
    for entry in WalkDir::new(path)
        .follow_links(false)
        .skip_hidden(false)
        .parallelism(jwalk::Parallelism::Serial)
    {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let Ok(e) = entry else { continue };
        if e.file_type().is_symlink() {
            continue;
        }
        if e.file_type().is_file()
            && let Ok(m) = e.metadata()
        {
            total = total.saturating_add(file_disk_bytes(&m));
            if let Some(t) = m.modified().ok().and_then(kuras_core::system_time_to_unix) {
                latest = Some(latest.map_or(t, |prev| prev.max(t)));
            }
        }
    }
    (total, latest)
}
