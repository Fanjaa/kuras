use super::{OsProvider, disk_info};
use crate::model::{CategoryId as C, Explainer, OsKind, Safety, StorageOverview};
use crate::rules::CleanRule;
use std::path::{Path, PathBuf};

pub struct WindowsProvider {
    home: PathBuf,
}

impl WindowsProvider {
    pub fn new(home: impl Into<PathBuf>) -> Self {
        Self { home: home.into() }
    }

    fn local(&self) -> PathBuf {
        self.home.join("AppData").join("Local")
    }

    fn roaming(&self) -> PathBuf {
        self.home.join("AppData").join("Roaming")
    }

    fn system_drive(&self) -> PathBuf {
        let s = self.home.to_string_lossy();
        if s.len() >= 2 && s.as_bytes()[1] == b':' {
            PathBuf::from(format!("{}\\", &s[..2]))
        } else {
            PathBuf::from("C:\\")
        }
    }
}

const CHROMIUM_WIN: &[(&str, &str)] = &[
    ("Google Chrome", "Google/Chrome/User Data"),
    ("Microsoft Edge", "Microsoft/Edge/User Data"),
    ("Brave", "BraveSoftware/Brave-Browser/User Data"),
    ("Vivaldi", "Vivaldi/User Data"),
    ("Chromium", "Chromium/User Data"),
];

impl OsProvider for WindowsProvider {
    fn os(&self) -> OsKind {
        OsKind::Windows
    }

    fn home(&self) -> &Path {
        &self.home
    }

    fn library_dir(&self) -> PathBuf {
        self.home.join("AppData")
    }

    fn rules(&self) -> Vec<CleanRule> {
        let h = &self.home;
        let local = self.local();
        let roaming = self.roaming();
        let sys = self.system_drive();
        let mut r = Vec::new();

        // --- Browser caches (Cache & Code Cache ONLY) ---
        let cache_reason = "Cache halaman web — dibuat ulang otomatis. Login, cookie, dan bookmark tetap aman.";
        let code_reason = "Cache JavaScript terkompilasi — dibuat ulang otomatis saat situs dibuka lagi.";
        for (name, dir) in CHROMIUM_WIN {
            let base = local.join(dir);
            r.push(CleanRule::whole(C::BrowserCache, base.join("*").join("Cache"), Safety::Safe, cache_reason).label(*name));
            r.push(CleanRule::whole(C::BrowserCache, base.join("*").join("Code Cache"), Safety::Safe, code_reason).label(*name));
        }
        r.push(
            CleanRule::whole(
                C::BrowserCache,
                local.join("Mozilla/Firefox/Profiles/*/cache2"),
                Safety::Safe,
                cache_reason,
            )
            .label("Firefox"),
        );

        // --- Temp files & Windows Update ---
        r.push(
            CleanRule::children(C::TempFiles, local.join("Temp"), Safety::Safe, "File sementara aplikasi — aman dihapus jika tidak sedang dipakai.")
                .min_age(1),
        );
        r.push(
            CleanRule::children(
                C::TempFiles,
                sys.join("Windows").join("Temp"),
                Safety::Safe,
                "File sementara Windows — aman dihapus jika tidak sedang dipakai.",
            )
            .min_age(1),
        );
        r.push(
            CleanRule::children(
                C::WindowsUpdate,
                sys.join("Windows/SoftwareDistribution/Download"),
                Safety::Safe,
                "Paket unduhan Windows Update yang sudah terpasang.",
            )
            .min_age(3),
        );

        // --- Crash dumps & Logs ---
        r.push(CleanRule::children(C::Logs, local.join("CrashDumps"), Safety::Safe, "Laporan crash aplikasi — aman dihapus."));

        // --- Updater leftovers ---
        let upd = "Sisa paket update yang sudah terpasang — aman dihapus.";
        r.push(CleanRule::whole(C::UpdaterLeftovers, local.join("*-updater"), Safety::Safe, upd));
        r.push(CleanRule::whole(C::UpdaterLeftovers, local.join("SquirrelTemp"), Safety::Safe, upd));

        // --- Package manager caches ---
        let dl = "Cache unduhan paket — diunduh ulang otomatis saat dibutuhkan.";
        let pkg = |p: PathBuf, label: &str, reason: &str| CleanRule::whole(C::PackageCaches, p, Safety::Safe, reason).label(label);
        r.push(pkg(local.join("npm-cache"), "npm", dl));
        r.push(pkg(roaming.join("npm-cache"), "npm", dl));
        r.push(pkg(local.join("Yarn/Cache"), "Yarn", dl));
        r.push(pkg(local.join("pip/Cache"), "pip", dl));
        r.push(pkg(local.join("Composer/cache"), "Composer", dl));
        r.push(pkg(h.join(".cargo/registry/cache"), "Cargo registry (arsip)", dl));
        r.push(pkg(h.join(".cargo/registry/src"), "Cargo registry (sumber)", "Sumber crate yang diekstrak — dibuat ulang dari cache saat build."));
        r.push(pkg(h.join(".gradle/caches"), "Gradle", dl));
        r.push(pkg(local.join("uv/cache"), "uv (Python)", dl));
        r.push(pkg(local.join("NuGet/v3-cache"), "NuGet", dl));

        r
    }

    fn app_roots(&self) -> Vec<PathBuf> {
        vec![self.local().join("Programs")]
    }

    fn leftover_roots(&self) -> Vec<(PathBuf, &'static str)> {
        vec![
            (self.local(), "AppData\\Local"),
            (self.roaming(), "AppData\\Roaming"),
        ]
    }

    fn docker_disk_images(&self) -> Vec<PathBuf> {
        vec![self.local().join("Docker/wsl/disk/docker_data.vhdx")]
    }

    fn pnpm_store_dirs(&self) -> Vec<PathBuf> {
        vec![self.local().join("pnpm/store"), self.home.join(".pnpm-store")]
    }

    fn extra_bin_dirs(&self) -> Vec<PathBuf> {
        vec![
            PathBuf::from(r"C:\Program Files\Docker\Docker\resources\bin"),
            self.local().join("pnpm"),
        ]
    }

    fn storage_overview(&self) -> StorageOverview {
        let sys = self.system_drive();
        let disk = disk_info(&sys);
        let explainers = vec![
            Explainer {
                title: "File Sementara & Windows Update".into(),
                body: "Windows menyimpan file instalasi update lama di SoftwareDistribution\\Download dan file sementara di AppData\\Local\\Temp.".into(),
            },
            Explainer {
                title: "Recycle Bin".into(),
                body: "File yang sudah dibuang masih memakan ruang disk sampai Recycle Bin dikosongkan.".into(),
            },
        ];
        StorageOverview {
            os: OsKind::Windows,
            os_version: "Windows".into(),
            disk,
            volumes: vec![],
            swap: None,
            uptime_secs: None,
            snapshots: vec![],
            explainers,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_rules_pass_safety_check() {
        let p = WindowsProvider::new(r"C:\Users\dev");
        let ctx = p.safety_context();
        for rule in p.rules() {
            let probe = PathBuf::from(rule.pattern.to_string_lossy().replace('*', "Default"));
            assert!(
                crate::safety::check_path(&probe, &ctx).is_ok(),
                "rule pattern {:?} is blocked",
                rule.pattern
            );
        }
    }
}
