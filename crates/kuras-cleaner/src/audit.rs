use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const MAX_AUDIT_ENTRIES: usize = 100;
pub const MAX_AUDIT_BYTES: usize = 500 * 1024; // 500 KB

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub timestamp: i64,
    pub dry_run: bool,
    pub mode: String,
    pub items_count: usize,
    pub bytes_freed: u64,
    pub failed_count: usize,
}

pub fn default_audit_path() -> Option<PathBuf> {
    dirs::data_local_dir().map(|d| d.join("kuras").join("audit.json"))
}

/// Append an entry while enforcing `MAX_AUDIT_ENTRIES` (100) and `MAX_AUDIT_BYTES` (< 500 KB).
pub fn append_audit(path: &Path, entry: AuditEntry) -> std::io::Result<()> {
    let mut entries = read_audit(path);
    entries.push(entry);

    if entries.len() > MAX_AUDIT_ENTRIES {
        let drop_n = entries.len() - MAX_AUDIT_ENTRIES;
        entries.drain(0..drop_n);
    }

    let mut json = serde_json::to_vec(&entries).unwrap_or_default();
    while json.len() > MAX_AUDIT_BYTES && entries.len() > 1 {
        entries.remove(0);
        json = serde_json::to_vec(&entries).unwrap_or_default();
    }

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, json)
}

pub fn read_audit(path: &Path) -> Vec<AuditEntry> {
    let Ok(bytes) = std::fs::read(path) else {
        return vec![];
    };
    serde_json::from_slice(&bytes).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn audit_log_caps_at_100_entries_and_500kb() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("audit.json");
        for i in 0..150 {
            append_audit(
                &path,
                AuditEntry {
                    timestamp: i,
                    dry_run: false,
                    mode: "trash".into(),
                    items_count: 1,
                    bytes_freed: 1024,
                    failed_count: 0,
                },
            )
            .unwrap();
        }
        let entries = read_audit(&path);
        assert_eq!(entries.len(), MAX_AUDIT_ENTRIES);
        assert_eq!(entries.first().unwrap().timestamp, 50);
        assert!(std::fs::metadata(&path).unwrap().len() as usize <= MAX_AUDIT_BYTES);
    }
}
