//! Smart recommendation engine: produces plain-language, actionable advice
//! from a scan report. Never triggers any automatic cleanup.

use crate::format::{format_bytes, format_uptime};
use crate::model::{
    CategoryId, Recommendation, RecommendationAction, ScanReport, Severity,
};

const GB: u64 = 1_000_000_000;
const MB: u64 = 1_000_000;

pub fn generate(report: &ScanReport) -> Vec<Recommendation> {
    let mut recs = Vec::new();

    // 1. High swap memory (macOS VM growth)
    if let Some(swap) = &report.storage.swap
        && swap.used_bytes >= 4 * GB
    {
        let uptime_msg = report
            .storage
            .uptime_secs
            .map(|u| format!(" karena perangkat menyala {}", format_uptime(u)))
            .unwrap_or_default();
        recs.push(Recommendation {
            id: "swap-restart".into(),
            severity: if swap.used_bytes >= 10 * GB { Severity::Important } else { Severity::Suggestion },
            title: format!("Swap memory {} menumpuk", format_bytes(swap.used_bytes)),
            body: format!(
                "Swap memory membengkak{uptime_msg}. Restart perangkat untuk mengosongkannya — jangan hapus file VM secara manual."
            ),
            bytes: Some(swap.used_bytes),
            action: RecommendationAction::Advice,
        });
    }

    // 2. Docker reclaimable build cache / unused images (volumes protected)
    if let Some(docker) = &report.docker
        && docker.daemon_running
    {
        let safe_reclaim: u64 = docker
            .rows
            .iter()
            .filter(|r| !r.protected)
            .map(|r| r.reclaimable_bytes)
            .sum();
        if safe_reclaim >= 500 * MB {
            recs.push(Recommendation {
                id: "docker-prune".into(),
                severity: if safe_reclaim >= 5 * GB { Severity::Important } else { Severity::Suggestion },
                title: format!("Docker Build Cache & Image {} bisa dibersihkan", format_bytes(safe_reclaim)),
                body: "Aman dibersihkan tanpa menyentuh database volume atau container aktif Anda.".into(),
                bytes: Some(safe_reclaim),
                action: RecommendationAction::SelectSafe { category: CategoryId::Docker },
            });
        }
    }

    // 3. Total safe caches across System & Dev
    let safe_total = report.total_safe_bytes();
    if safe_total >= 500 * MB {
        let best_cat = report
            .categories
            .iter()
            .filter(|c| c.safe_bytes > 0)
            .max_by_key(|c| c.safe_bytes)
            .map(|c| c.id)
            .unwrap_or(CategoryId::AppCache);
        recs.push(Recommendation {
            id: "safe-caches".into(),
            severity: if safe_total >= 5 * GB { Severity::Important } else { Severity::Suggestion },
            title: format!("{} cache & artefak aman siap dibersihkan", format_bytes(safe_total)),
            body: "Item berlabel Safe adalah cache yang dapat dibuat ulang otomatis oleh sistem dan aplikasi.".into(),
            bytes: Some(safe_total),
            action: RecommendationAction::SelectSafe { category: best_cat },
        });
    }

    // 4. Old installers in Downloads
    if let Some(cat) = report.category(CategoryId::OldInstallers)
        && cat.total_bytes >= 200 * MB
    {
        recs.push(Recommendation {
            id: "old-installers".into(),
            severity: Severity::Suggestion,
            title: format!("{} file installer lama di Downloads ({})", cat.items.len(), format_bytes(cat.total_bytes)),
            body: "File .dmg, .pkg, .exe, atau arsip lama biasanya sudah tidak dibutuhkan setelah aplikasi terpasang.".into(),
            bytes: Some(cat.total_bytes),
            action: RecommendationAction::ReviewCategory { category: CategoryId::OldInstallers },
        });
    }

    // 5. Old dev projects
    if let Some(cat) = report.category(CategoryId::DevArtifacts)
        && cat.safe_bytes >= 500 * MB
    {
        let old_count = cat.items.iter().filter(|i| i.safety == crate::model::Safety::Safe).count();
        recs.push(Recommendation {
            id: "old-dev-projects".into(),
            severity: Severity::Suggestion,
            title: format!("{old_count} proyek lama menyimpan {} artefak build", format_bytes(cat.safe_bytes)),
            body: "Folder node_modules, target, atau vendor di proyek yang lama tidak disentuh aman dihapus dan bisa di-install ulang.".into(),
            bytes: Some(cat.safe_bytes),
            action: RecommendationAction::SelectSafe { category: CategoryId::DevArtifacts },
        });
    }

    // 6. Orphaned app leftovers
    let orphan_bytes: u64 = report.apps.iter().filter(|a| a.orphaned).map(|a| a.total_bytes).sum();
    if orphan_bytes >= 100 * MB {
        recs.push(Recommendation {
            id: "orphaned-leftovers".into(),
            severity: Severity::Info,
            title: format!("{} sisa aplikasi yang sudah dihapus", format_bytes(orphan_bytes)),
            body: "Folder pendukung dari aplikasi yang sudah tidak ada di Applications masih tertinggal.".into(),
            bytes: Some(orphan_bytes),
            action: RecommendationAction::ReviewCategory { category: CategoryId::Apps },
        });
    }

    recs.sort_by(|a, b| b.severity.cmp(&a.severity).then_with(|| b.bytes.cmp(&a.bytes)));
    recs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;
    use std::path::PathBuf;

    fn base_report() -> ScanReport {
        ScanReport {
            started_at: 0,
            duration_ms: 10,
            cancelled: false,
            os: OsKind::MacOs,
            home: PathBuf::from("/Users/dev"),
            storage: StorageOverview {
                os: OsKind::MacOs,
                os_version: "macOS 27.2".into(),
                disk: DiskInfo::default(),
                volumes: vec![],
                swap: Some(SwapInfo { total_bytes: 20 * GB, used_bytes: 16 * GB }),
                uptime_secs: Some(6 * 86_400),
                snapshots: vec![],
                explainers: vec![],
            },
            categories: vec![Category::new(
                CategoryId::OldInstallers,
                vec![Item::new_path(
                    CategoryId::OldInstallers,
                    "Docker.dmg",
                    PathBuf::from("/Users/dev/Downloads/Docker.dmg"),
                    600 * MB,
                    None,
                    Safety::ReviewRequired,
                    "Installer",
                )],
            )],
            apps: vec![],
            docker: None,
            home_breakdown: vec![],
            recommendations: vec![],
            warnings: vec![],
        }
    }

    #[test]
    fn recommends_restart_for_large_swap_and_installer_review() {
        let recs = generate(&base_report());
        assert!(recs.iter().any(|r| r.id == "swap-restart" && r.body.contains("Restart")));
        assert!(recs.iter().any(|r| r.id == "old-installers"));
    }
}
