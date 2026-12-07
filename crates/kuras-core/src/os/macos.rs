use super::{OsProvider, disk_info, run_command};
use crate::format::{format_bytes, format_uptime, parse_size};
use crate::model::{CategoryId as C, Explainer, OsKind, Safety, StorageOverview, SwapInfo, VolumeInfo};
use crate::rules::CleanRule;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub struct MacOsProvider {
    home: PathBuf,
}

impl MacOsProvider {
    pub fn new(home: impl Into<PathBuf>) -> Self {
        Self { home: home.into() }
    }

    fn lib(&self) -> PathBuf {
        self.home.join("Library")
    }
}

/// Chromium-family browsers: (friendly name, folder below Caches / Application Support).
const CHROMIUM_BROWSERS: &[(&str, &str)] = &[
    ("Google Chrome", "Google/Chrome"),
    ("Brave", "BraveSoftware/Brave-Browser"),
    ("Microsoft Edge", "Microsoft Edge"),
    ("Chromium", "Chromium"),
    ("Vivaldi", "Vivaldi"),
    ("Arc", "Arc/User Data"),
    ("Opera", "com.operasoftware.Opera"),
];

impl OsProvider for MacOsProvider {
    fn os(&self) -> OsKind {
        OsKind::MacOs
    }

    fn home(&self) -> &Path {
        &self.home
    }

    fn library_dir(&self) -> PathBuf {
        self.lib()
    }

    fn walk_excludes(&self) -> Vec<PathBuf> {
        vec![self.lib(), self.home.join(".Trash")]
    }

    fn rules(&self) -> Vec<CleanRule> {
        let h = &self.home;
        let l = self.lib();
        let caches = l.join("Caches");
        let support = l.join("Application Support");
        let mut r = Vec::new();

        // --- Trash ---
        r.push(
            CleanRule::children(C::Trash, h.join(".Trash"), Safety::Safe, "Sudah Anda buang ke Trash. Akan dihapus permanen.")
                .permanent_only(),
        );

        // --- Browser caches (Cache & Code Cache ONLY) ---
        let cache_reason = "Cache halaman web — dibuat ulang otomatis. Login, cookie, dan bookmark tetap aman.";
        let code_reason = "Cache JavaScript terkompilasi — dibuat ulang otomatis saat situs dibuka lagi.";
        for (name, dir) in CHROMIUM_BROWSERS {
            r.push(CleanRule::whole(C::BrowserCache, caches.join(dir).join("*").join("Cache"), Safety::Safe, cache_reason).label(*name));
            r.push(CleanRule::whole(C::BrowserCache, support.join(dir).join("*").join("Cache"), Safety::Safe, cache_reason).label(*name));
            r.push(CleanRule::whole(C::BrowserCache, support.join(dir).join("*").join("Code Cache"), Safety::Safe, code_reason).label(*name));
        }
        r.push(CleanRule::whole(C::BrowserCache, caches.join("com.apple.Safari"), Safety::Safe, cache_reason).label("Safari"));
        r.push(
            CleanRule::whole(C::BrowserCache, caches.join("Firefox/Profiles/*/cache2"), Safety::Safe, cache_reason).label("Firefox"),
        );

        // --- Updater leftovers ---
        let upd = "Sisa paket update yang sudah terpasang — aman dihapus.";
        r.push(CleanRule::whole(C::UpdaterLeftovers, caches.join("*.ShipIt"), Safety::Safe, upd));
        r.push(CleanRule::whole(C::UpdaterLeftovers, caches.join("*-updater"), Safety::Safe, upd));
        r.push(CleanRule::whole(C::UpdaterLeftovers, support.join("Caches/*-updater"), Safety::Safe, upd));
        r.push(CleanRule::whole(C::UpdaterLeftovers, caches.join("com.apple.SoftwareUpdate"), Safety::Safe, upd));

        // --- Package manager caches ---
        let pkg = |p: PathBuf, label: &str, reason: &str| CleanRule::whole(C::PackageCaches, p, Safety::Safe, reason).label(label);
        let dl = "Cache unduhan paket — diunduh ulang otomatis saat dibutuhkan.";
        r.push(pkg(caches.join("Homebrew"), "Homebrew", "Installer & bottle lama Homebrew — sama dengan `brew cleanup`."));
        r.push(pkg(h.join(".npm/_cacache"), "npm", dl));
        r.push(pkg(caches.join("Yarn"), "Yarn", dl));
        r.push(pkg(h.join(".yarn/berry/cache"), "Yarn Berry", dl));
        r.push(pkg(caches.join("pip"), "pip", dl));
        r.push(pkg(h.join(".cache/pip"), "pip", dl));
        r.push(pkg(caches.join("composer"), "Composer", dl));
        r.push(pkg(h.join(".composer/cache"), "Composer", dl));
        r.push(pkg(h.join(".cache/composer"), "Composer", dl));
        r.push(pkg(h.join(".cargo/registry/cache"), "Cargo registry (arsip)", dl));
        r.push(pkg(h.join(".cargo/registry/src"), "Cargo registry (sumber)", "Sumber crate yang diekstrak — dibuat ulang dari cache saat build."));
        r.push(pkg(h.join(".cargo/git/checkouts"), "Cargo git checkouts", dl));
        r.push(pkg(h.join(".gradle/caches"), "Gradle", dl));
        r.push(pkg(h.join(".gradle/wrapper/dists"), "Gradle wrapper", "Distribusi Gradle lama — diunduh ulang oleh wrapper bila perlu."));
        r.push(pkg(caches.join("CocoaPods"), "CocoaPods", dl));
        r.push(pkg(caches.join("go-build"), "Go build cache", "Cache kompilasi Go — sama dengan `go clean -cache`."));
        r.push(pkg(h.join("go/pkg/mod/cache"), "Go module cache", "Cache unduhan modul Go — diunduh ulang otomatis saat `go build`."));
        r.push(pkg(h.join(".bun/install/cache"), "Bun", dl));
        r.push(pkg(caches.join("uv"), "uv (Python)", dl));
        r.push(pkg(h.join(".cache/uv"), "uv (Python)", dl));
        r.push(pkg(caches.join("node-gyp"), "node-gyp", "Header Node.js untuk modul native — diunduh ulang bila perlu."));
        r.push(pkg(caches.join("deno"), "Deno", dl));
        r.push(pkg(caches.join("typescript"), "TypeScript", dl));
        r.push(
            CleanRule::whole(C::PackageCaches, caches.join("ms-playwright"), Safety::ReviewRequired, "Browser Playwright untuk testing — perlu `npx playwright install` lagi.")
                .label("Playwright browsers"),
        );
        r.push(
            CleanRule::whole(C::PackageCaches, h.join(".m2/repository"), Safety::ReviewRequired, "Repositori Maven lokal — build offline butuh unduh ulang.")
                .label("Maven"),
        );

        // --- Xcode ---
        r.push(CleanRule::children(C::XcodeData, l.join("Developer/Xcode/DerivedData"), Safety::Safe, "Hasil build Xcode — dibuat ulang saat build berikutnya.").label("DerivedData"));
        r.push(CleanRule::whole(C::XcodeData, l.join("Developer/CoreSimulator/Caches"), Safety::Safe, "Cache simulator iOS — dibuat ulang otomatis.").label("Simulator caches"));
        r.push(CleanRule::children(C::XcodeData, l.join("Developer/Xcode/iOS DeviceSupport"), Safety::ReviewRequired, "Simbol debug untuk versi iOS tertentu — diunduh ulang saat perangkat disambungkan."));
        r.push(CleanRule::children(C::XcodeData, l.join("Developer/Xcode/watchOS DeviceSupport"), Safety::ReviewRequired, "Simbol debug watchOS — diunduh ulang saat dibutuhkan."));
        r.push(CleanRule::children(C::XcodeData, l.join("Developer/Xcode/Archives"), Safety::ReviewRequired, "Arsip rilis aplikasi — simpan bila masih butuh dSYM untuk crash report."));

        // --- Logs & crash reports ---
        r.push(CleanRule::children(C::Logs, l.join("Logs"), Safety::Safe, "Log diagnostik aplikasi — tidak dibutuhkan untuk berjalan normal.").exclude(&["com.apple."]));
        r.push(CleanRule::children(C::Logs, caches.join("SentryCrash"), Safety::Safe, "Laporan crash yang tertunda — tidak dibutuhkan aplikasi."));

        // --- Generic app caches (last, so specific rules above win) ---
        r.push(
            CleanRule::children(C::AppCache, caches, Safety::Safe, "Cache aplikasi — dibuat ulang otomatis saat aplikasi dibuka.")
                .exclude(&["com.apple.", "cloudkit", "geoservices", "familycircle", "passkit", "storedownloadd"]),
        );
        r
    }

    fn app_roots(&self) -> Vec<PathBuf> {
        vec![PathBuf::from("/Applications"), self.home.join("Applications")]
    }

    fn leftover_roots(&self) -> Vec<(PathBuf, &'static str)> {
        let l = self.lib();
        vec![
            (l.join("Application Support"), "Application Support"),
            (l.join("Caches"), "Caches"),
            (l.join("Preferences"), "Preferences"),
            (l.join("HTTPStorages"), "HTTPStorages"),
            (l.join("Containers"), "Containers"),
            (l.join("Group Containers"), "Group Containers"),
            (l.join("Saved Application State"), "Saved State"),
            (l.join("WebKit"), "WebKit"),
            (l.join("Logs"), "Logs"),
            (l.join("Caches/SentryCrash"), "SentryCrash"),
            (l.join("Application Scripts"), "Application Scripts"),
        ]
    }

    fn docker_disk_images(&self) -> Vec<PathBuf> {
        let base = self.lib().join("Containers/com.docker.docker/Data/vms/0/data");
        vec![base.join("Docker.raw"), base.join("Docker.qcow2")]
    }

    fn pnpm_store_dirs(&self) -> Vec<PathBuf> {
        vec![self.lib().join("pnpm/store"), self.home.join(".local/share/pnpm/store"), self.home.join(".pnpm-store")]
    }

    fn music_creation_dirs(&self) -> Vec<(PathBuf, &'static str)> {
        vec![
            (PathBuf::from("/Library/Application Support/GarageBand"), "GarageBand instruments"),
            (PathBuf::from("/Library/Application Support/Logic"), "Logic Pro content"),
            (PathBuf::from("/Library/Audio/Apple Loops"), "Apple Loops"),
            (PathBuf::from("/Library/Audio/Impulse Responses"), "Impulse Responses"),
        ]
    }

    fn extra_bin_dirs(&self) -> Vec<PathBuf> {
        vec![
            PathBuf::from("/opt/homebrew/bin"),
            PathBuf::from("/usr/local/bin"),
            PathBuf::from("/Applications/Docker.app/Contents/Resources/bin"),
            PathBuf::from("/Applications/OrbStack.app/Contents/MacOS/xbin"),
            self.home.join(".docker/bin"),
            self.home.join(".orbstack/bin"),
            self.lib().join("pnpm"),
            self.home.join(".local/share/pnpm"),
            self.home.join(".volta/bin"),
            self.home.join(".bun/bin"),
        ]
    }

    fn storage_overview(&self) -> StorageOverview {
        let t = Duration::from_secs(5);
        let disk = disk_info(Path::new("/"));
        let os_version = run_command(Path::new("/usr/bin/sw_vers"), &["-productVersion"], t)
            .map(|s| format!("macOS {}", s.trim()))
            .unwrap_or_else(|| "macOS".into());
        let swap = run_command(Path::new("/usr/sbin/sysctl"), &["vm.swapusage"], t).and_then(|s| parse_swapusage(&s));
        let uptime_secs = run_command(Path::new("/usr/sbin/sysctl"), &["-n", "kern.boottime"], t)
            .and_then(|s| parse_boottime(&s))
            .map(|boot| (crate::model::now_unix() - boot).max(0) as u64);
        let volumes = run_command(Path::new("/usr/sbin/diskutil"), &["apfs", "list", "-plist"], Duration::from_secs(10))
            .map(|s| parse_apfs_plist(s.as_bytes()))
            .unwrap_or_default();
        let snapshots = run_command(Path::new("/usr/bin/tmutil"), &["listlocalsnapshots", "/"], t)
            .map(|s| parse_snapshots(&s))
            .unwrap_or_default();
        let explainers = macos_explainers(swap.as_ref(), uptime_secs, &snapshots);
        StorageOverview { os: OsKind::MacOs, os_version, disk, volumes, swap, uptime_secs, snapshots, explainers }
    }
}

/// `vm.swapusage: total = 17408.00M  used = 16181.50M  free = 1226.50M  (encrypted)`
pub fn parse_swapusage(s: &str) -> Option<SwapInfo> {
    let grab = |key: &str| -> Option<u64> {
        let idx = s.find(key)?;
        let rest = s[idx + key.len()..].trim_start().strip_prefix('=')?.trim_start();
        parse_size(rest.split_whitespace().next()?)
    };
    Some(SwapInfo { total_bytes: grab("total")?, used_bytes: grab("used")? })
}

/// `{ sec = 1796134951, usec = 435332 } Tue Dec  1 21:22:31 2026`
pub fn parse_boottime(s: &str) -> Option<i64> {
    let idx = s.find("sec =")?;
    s[idx + 5..].trim_start().split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

pub fn parse_snapshots(s: &str) -> Vec<String> {
    s.lines().map(str::trim).filter(|l| l.starts_with("com.apple")).map(String::from).collect()
}

fn role_explanation(role: &str) -> &'static str {
    match role {
        "System" => "macOS itu sendiri — read-only & disegel Apple. Tidak bisa dan tidak perlu dikurangi.",
        "Data" => "Semua aplikasi, dokumen, cache, dan pengaturan Anda.",
        "VM" => "Swap memory & sleepimage. Membengkak saat RAM penuh; dikosongkan otomatis saat restart.",
        "Preboot" => "File boot & kernel cache yang dibutuhkan untuk menyalakan Mac.",
        "Recovery" => "macOS Recovery untuk perbaikan & instal ulang.",
        "Update" => "Area staging pembaruan macOS.",
        "xART" | "Hardware" | "iSCPreboot" => "Data firmware Apple Silicon.",
        _ => "Volume APFS tambahan.",
    }
}

/// Parse `diskutil apfs list -plist` and return the volumes of the boot container.
pub fn parse_apfs_plist(bytes: &[u8]) -> Vec<VolumeInfo> {
    let Ok(root) = plist::Value::from_reader(std::io::Cursor::new(bytes)) else {
        return vec![];
    };
    let Some(containers) = root.as_dictionary().and_then(|d| d.get("Containers")).and_then(|c| c.as_array()) else {
        return vec![];
    };
    let roles_of = |v: &plist::Value| -> Vec<String> {
        v.as_dictionary()
            .and_then(|d| d.get("Roles"))
            .and_then(|r| r.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_string().map(String::from)).collect())
            .unwrap_or_default()
    };
    // Boot container = the one holding a System-role volume (largest wins).
    let boot = containers
        .iter()
        .filter(|c| {
            c.as_dictionary()
                .and_then(|d| d.get("Volumes"))
                .and_then(|v| v.as_array())
                .is_some_and(|vols| vols.iter().any(|v| roles_of(v).iter().any(|r| r == "System")))
        })
        .max_by_key(|c| {
            c.as_dictionary()
                .and_then(|d| d.get("CapacityCeiling"))
                .and_then(|v| v.as_unsigned_integer())
                .unwrap_or(0)
        });
    let Some(vols) = boot.and_then(|c| c.as_dictionary()).and_then(|d| d.get("Volumes")).and_then(|v| v.as_array()) else {
        return vec![];
    };
    let mut out: Vec<VolumeInfo> = vols
        .iter()
        .filter_map(|v| {
            let d = v.as_dictionary()?;
            let name = d.get("Name")?.as_string()?.to_string();
            let used = d.get("CapacityInUse").and_then(|x| x.as_unsigned_integer()).unwrap_or(0);
            let role = roles_of(v).into_iter().next().unwrap_or_default();
            let role_label = if role.is_empty() { "—".to_string() } else { role.clone() };
            Some(VolumeInfo { name, explanation: role_explanation(&role).into(), role: role_label, used_bytes: used })
        })
        .collect();
    out.sort_by(|a, b| b.used_bytes.cmp(&a.used_bytes));
    out
}

pub fn macos_explainers(swap: Option<&SwapInfo>, uptime: Option<u64>, snapshots: &[String]) -> Vec<Explainer> {
    let mut v = vec![Explainer {
        title: "Kenapa \u{201c}System Data\u{201d} besar?".into(),
        body: "System Data adalah kategori sisa di System Settings: cache, log, swap (VM), snapshot Time Machine lokal, file sementara, dan data aplikasi. Kuras memecahnya menjadi kelompok yang bisa Anda periksa satu per satu.".into(),
    }];

    let (swap_title, swap_body) = match (swap, uptime) {
        (Some(s), Some(u)) if s.used_bytes >= 4 * 1_000_000_000 => (
            format!("Swap memory sedang tinggi ({})", format_bytes(s.used_bytes)),
            format!(
                "Volume sistem macOS ukurannya tetap (read-only). Yang membengkak adalah volume VM karena swap memory terpakai {} setelah perangkat menyala {}. Restart Mac untuk mengosongkannya — jangan hapus file VM manual.",
                format_bytes(s.used_bytes),
                format_uptime(u)
            ),
        ),
        (Some(s), _) => (
            "Volume macOS & Swap (VM) normal".into(),
            format!(
                "Volume sistem macOS disegel read-only oleh Apple. Swap memory di volume VM saat ini hanya {} (normal) dan dikelola otomatis oleh macOS.",
                format_bytes(s.used_bytes)
            ),
        ),
        _ => (
            "Tentang volume \u{201c}macOS\u{201d} & VM".into(),
            "Volume sistem macOS disegel read-only dan ukurannya tetap. Jika kategori macOS terlihat membesar, biasanya berasal dari volume VM (swap memory) yang otomatis kosong saat restart.".into(),
        ),
    };
    v.push(Explainer { title: swap_title, body: swap_body });

    v.push(Explainer {
        title: "Kenapa \u{201c}Documents\u{201d} di Settings terlihat besar?".into(),
        body: "Di pengaturan Storage Apple, \u{201c}Documents\u{201d} menghitung semua file di folder Home di luar ~/Library — termasuk Downloads, Movies, proyek coding, dan folder dotfile (.npm, .cargo, .docker). Rinciannya ada di menu Documents & Files.".into(),
    });
    if !snapshots.is_empty() {
        v.push(Explainer {
            title: format!("{} snapshot Time Machine lokal", snapshots.len()),
            body: "Snapshot lokal memakan ruang sementara dan dihapus otomatis oleh macOS saat ruang dibutuhkan. Kuras tidak menghapusnya.".into(),
        });
    }
    v.push(Explainer {
        title: "Ruang \u{201c}purgeable\u{201d}".into(),
        body: "macOS menyimpan sebagian ruang sebagai purgeable (salinan iCloud, cache sistem) dan melepasnya otomatis saat dibutuhkan, sehingga angka ruang kosong bisa sedikit berbeda dengan Finder.".into(),
    });
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sysctl_outputs() {
        let s = parse_swapusage("vm.swapusage: total = 17408.00M  used = 16181.50M  free = 1226.50M  (encrypted)").unwrap();
        assert_eq!(s.total_bytes, 17408 * 1024 * 1024);
        assert!(s.used_bytes > 16_000 * 1024 * 1024);
        assert_eq!(parse_boottime("{ sec = 1796134951, usec = 435332 } Tue Dec  1 21:22:31 2026"), Some(1796134951));
    }

    #[test]
    fn parses_snapshots() {
        let s = "Snapshots for disk /:\ncom.apple.TimeMachine.2026-12-01-101010.local\ncom.apple.TimeMachine.2026-12-02-101010.local\n";
        assert_eq!(parse_snapshots(s).len(), 2);
    }

    #[test]
    fn parses_apfs_plist() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict><key>Containers</key><array><dict>
<key>CapacityCeiling</key><integer>245107195904</integer>
<key>Volumes</key><array>
 <dict><key>Name</key><string>Macintosh HD</string><key>CapacityInUse</key><integer>12000000000</integer><key>Roles</key><array><string>System</string></array></dict>
 <dict><key>Name</key><string>Data</string><key>CapacityInUse</key><integer>150000000000</integer><key>Roles</key><array><string>Data</string></array></dict>
 <dict><key>Name</key><string>VM</string><key>CapacityInUse</key><integer>20000000000</integer><key>Roles</key><array><string>VM</string></array></dict>
</array></dict></array></dict></plist>"#;
        let v = parse_apfs_plist(xml.as_bytes());
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].role, "Data");
        assert_eq!(v[1].role, "VM");
        assert!(v[1].explanation.contains("restart"));
    }

    #[test]
    fn rules_never_target_protected_paths() {
        let p = MacOsProvider::new("/Users/dev");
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
