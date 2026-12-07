//! Classifier: decides category, safety label, and rule-based project marker
//! detection across all major languages & frameworks.

use crate::format::{format_age, format_bytes};
use crate::model::{CategoryId, Safety};

pub const DAY: i64 = 86_400;

pub fn age_days(modified: Option<i64>, now: i64) -> Option<u32> {
    modified.map(|m| ((now - m).max(0) / DAY) as u32)
}

const INSTALLER_EXTS: &[(&str, &str)] = &[
    (".dmg", "Disk image installer"),
    (".pkg", "Paket installer macOS"),
    (".mpkg", "Paket installer macOS"),
    (".exe", "Installer Windows"),
    (".msi", "Installer Windows"),
    (".msix", "Installer Windows"),
    (".appx", "Installer Windows"),
    (".iso", "Image disk"),
    (".zip", "Arsip"),
    (".7z", "Arsip"),
    (".rar", "Arsip"),
    (".tar", "Arsip"),
    (".tar.gz", "Arsip"),
    (".tgz", "Arsip"),
    (".tar.xz", "Arsip"),
    (".tar.bz2", "Arsip"),
    (".tar.zst", "Arsip"),
    (".xip", "Arsip Xcode"),
];

/// Returns the human label of the installer/archive type, if any.
pub fn installer_kind(file_name: &str) -> Option<&'static str> {
    let n = file_name.to_lowercase();
    INSTALLER_EXTS.iter().find(|(ext, _)| n.ends_with(ext)).map(|(_, l)| *l)
}

pub fn is_installer(file_name: &str) -> bool {
    installer_kind(file_name).is_some()
}

/// Classify a top-level entry in `~/Downloads`.
///
/// Returns `None` when the entry is recent and not an installer (i.e. not
/// worth suggesting). Downloads are **always** `ReviewRequired`.
pub fn classify_download(
    file_name: &str,
    is_dir: bool,
    modified: Option<i64>,
    now: i64,
    old_days: u32,
) -> Option<(CategoryId, Safety, String)> {
    let age = age_days(modified, now);
    let age_txt = modified.map(|m| format_age(now - m)).unwrap_or_else(|| "waktu tidak diketahui".into());
    if !is_dir && let Some(kind) = installer_kind(file_name) {
        let reason = if kind == "Arsip" {
            format!("{kind} yang diunduh {age_txt} lalu — biasanya isinya sudah diekstrak.")
        } else {
            format!("{kind} yang diunduh {age_txt} lalu — tidak dibutuhkan lagi setelah aplikasi terpasang.")
        };
        return Some((CategoryId::OldInstallers, Safety::ReviewRequired, reason));
    }
    match age {
        Some(d) if d >= old_days => Some((
            CategoryId::OldDownloads,
            Safety::ReviewRequired,
            format!("Tidak diubah selama {age_txt}. Periksa dulu apakah masih Anda butuhkan."),
        )),
        _ => None,
    }
}

/// Developer artifact folder recognized from its name + project markers in the parent folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactMatch {
    pub artifact: &'static str,
    pub ecosystem: &'static str,
    pub reinstall_hint: &'static str,
    /// When true, the scanner must verify `CMakeCache.txt` exists inside the artifact folder.
    pub requires_cmake_cache: bool,
}

fn m(artifact: &'static str, ecosystem: &'static str, reinstall_hint: &'static str) -> Option<ArtifactMatch> {
    Some(ArtifactMatch { artifact, ecosystem, reinstall_hint, requires_cmake_cache: false })
}

/// Detect whether `dir_name` (lower-cased) inside a project folder with `siblings`
/// (lower-cased entry names) is a regenerable build/dependency artifact.
///
/// An artifact is **only** matched if its required project marker exists in `siblings`.
pub fn detect_artifact(dir_name: &str, siblings: &[String]) -> Option<ArtifactMatch> {
    let has = |f: &str| siblings.iter().any(|s| s == f);
    let has_any = |fs: &[&str]| fs.iter().any(|f| has(f));
    let has_prefix = |p: &str| siblings.iter().any(|s| s.starts_with(p));
    let has_ext = |e: &str| siblings.iter().any(|s| s.ends_with(e));

    // --- JS / TS (Node, Vue, Nuxt, Next, React, Svelte, Astro) ---
    if has("package.json") {
        let js_eco = if has_prefix("next.config.") {
            "Next.js"
        } else if has_prefix("nuxt.config.") {
            "Nuxt"
        } else if has_prefix("astro.config.") {
            "Astro"
        } else if has_prefix("svelte.config.") {
            "SvelteKit"
        } else if has_prefix("vite.config.") {
            "Vue / Vite"
        } else {
            "Node.js"
        };
        match dir_name {
            "node_modules" => return m("node_modules", js_eco, "npm/pnpm/yarn install"),
            ".next" => return m(".next", "Next.js", "next build"),
            ".nuxt" => return m(".nuxt", "Nuxt", "nuxt build"),
            ".output" => return m(".output", "Nuxt", "nuxt build"),
            ".svelte-kit" => return m(".svelte-kit", "SvelteKit", "vite build"),
            ".astro" => return m(".astro", "Astro", "astro build"),
            ".turbo" => return m(".turbo", "Turborepo", "turbo run build"),
            ".parcel-cache" => return m(".parcel-cache", "Parcel", "parcel build"),
            "dist" => return m("dist", js_eco, "npm run build"),
            "build" => return m("build", js_eco, "npm run build"),
            _ => {}
        }
    }

    // --- PHP / Laravel / Symfony ---
    if has("composer.json") && dir_name == "vendor" {
        let eco = if has("artisan") {
            "Laravel"
        } else if has("symfony.lock") {
            "Symfony"
        } else {
            "PHP"
        };
        return m("vendor", eco, "composer install");
    }

    // --- Rust ---
    if has("cargo.toml") && dir_name == "target" {
        return m("target", "Rust", "cargo build");
    }

    // --- Python ---
    if has_any(&["pyproject.toml", "requirements.txt", "setup.py", "pipfile"]) {
        match dir_name {
            ".venv" | "venv" => return m(".venv", "Python", "pip install -r requirements.txt"),
            "__pycache__" => return m("__pycache__", "Python", "dibuat ulang saat python dijalankan"),
            ".pytest_cache" => return m(".pytest_cache", "Python", "pytest"),
            ".mypy_cache" => return m(".mypy_cache", "Python", "mypy"),
            ".ruff_cache" => return m(".ruff_cache", "Python", "ruff"),
            ".tox" => return m(".tox", "Python", "tox"),
            _ => {}
        }
    }

    // --- Flutter / Dart ---
    if has("pubspec.yaml") {
        match dir_name {
            "build" => return m("build", "Flutter", "flutter build"),
            ".dart_tool" => return m(".dart_tool", "Flutter", "flutter pub get"),
            _ => {}
        }
    }

    // --- Java / Kotlin / Android ---
    if has_any(&["build.gradle", "build.gradle.kts", "pom.xml"]) {
        let eco = if has("pom.xml") {
            "Java (Maven)"
        } else if has("gradle.properties") || has("settings.gradle.kts") {
            "Kotlin / Gradle"
        } else {
            "Java / Gradle"
        };
        match dir_name {
            "build" if has_any(&["build.gradle", "build.gradle.kts"]) => return m("build", eco, "gradle build"),
            ".gradle" if has_any(&["build.gradle", "build.gradle.kts"]) => return m(".gradle", eco, "gradle build"),
            "target" if has("pom.xml") => return m("target", "Java (Maven)", "mvn package"),
            _ => {}
        }
    }

    // --- Swift / iOS / macOS ---
    if has("package.swift") && dir_name == ".build" {
        return m(".build", "Swift", "swift build");
    }
    if has("podfile") && dir_name == "pods" {
        return m("Pods", "CocoaPods", "pod install");
    }

    // --- C# / .NET ---
    if (has_ext(".csproj") || has_ext(".sln")) && matches!(dir_name, "bin" | "obj") {
        let art = if dir_name == "bin" { "bin" } else { "obj" };
        return m(art, ".NET", "dotnet build");
    }

    // --- Elixir ---
    if has("mix.exs") {
        match dir_name {
            "_build" => return m("_build", "Elixir", "mix compile"),
            "deps" => return m("deps", "Elixir", "mix deps.get"),
            _ => {}
        }
    }

    // --- C / C++ (CMake) ---
    if has("cmakelists.txt") {
        if dir_name.starts_with("cmake-build-") {
            return m("cmake-build-*", "C/C++", "cmake --build");
        }
        if dir_name == "build" {
            return Some(ArtifactMatch {
                artifact: "build",
                ecosystem: "C/C++ (CMake)",
                reinstall_hint: "cmake --build",
                requires_cmake_cache: true,
            });
        }
    }

    None
}

/// Nested project artifacts relative to a project root containing its marker:
/// - Flutter `pubspec.yaml` -> `ios/Pods`
/// - Ruby/Rails `Gemfile` -> `vendor/bundle`, `tmp/cache`
pub fn nested_artifacts(siblings: &[String]) -> Vec<(&'static str, ArtifactMatch)> {
    let has = |f: &str| siblings.iter().any(|s| s == f);
    let mut out = Vec::new();
    if has("pubspec.yaml") {
        out.push((
            "ios/Pods",
            ArtifactMatch {
                artifact: "ios/Pods",
                ecosystem: "Flutter",
                reinstall_hint: "pod install",
                requires_cmake_cache: false,
            },
        ));
    }
    if has("gemfile") {
        let eco = if has("config.ru") { "Rails" } else { "Ruby" };
        out.push((
            "vendor/bundle",
            ArtifactMatch {
                artifact: "vendor/bundle",
                ecosystem: eco,
                reinstall_hint: "bundle install",
                requires_cmake_cache: false,
            },
        ));
        out.push((
            "tmp/cache",
            ArtifactMatch {
                artifact: "tmp/cache",
                ecosystem: eco,
                reinstall_hint: "rails tmp:cache:clear",
                requires_cmake_cache: false,
            },
        ));
    }
    out
}

/// Classify a project artifact by project activity.
///
/// * active (< `active_days`): `ReviewRequired` — never auto-selected.
/// * old (>= `active_days`): `Safe` — can be reinstalled / rebuilt.
pub fn classify_project(
    last_activity: Option<i64>,
    now: i64,
    active_days: u32,
    very_old_days: u32,
    artifact: &ArtifactMatch,
    size: u64,
) -> (Safety, bool, Option<u32>, String) {
    let age = age_days(last_activity, now);
    match age {
        Some(d) if d < active_days => (
            Safety::ReviewRequired,
            true,
            age,
            format!(
                "Proyek aktif (diubah {} lalu). Menghapusnya berarti perlu `{}` lagi.",
                format_age(now - last_activity.unwrap_or(now)),
                artifact.reinstall_hint
            ),
        ),
        Some(d) if d >= very_old_days => (
            Safety::Safe,
            false,
            age,
            format!(
                "Proyek tidak disentuh {} — {} ini aman dihapus dan bisa dibuat ulang dengan `{}`.",
                format_age(now - last_activity.unwrap_or(now)),
                format_bytes(size),
                artifact.reinstall_hint
            ),
        ),
        Some(_) => (
            Safety::Safe,
            false,
            age,
            format!(
                "Proyek tidak aktif sejak {} lalu. Bisa dibuat ulang dengan `{}`.",
                format_age(now - last_activity.unwrap_or(now)),
                artifact.reinstall_hint
            ),
        ),
        None => (
            Safety::ReviewRequired,
            true,
            None,
            "Tanggal aktivitas proyek tidak terbaca — periksa dulu.".into(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000;

    fn sib(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn detects_installers() {
        assert!(is_installer("Docker.dmg"));
        assert!(is_installer("Setup.EXE"));
        assert!(is_installer("node-v22.tar.gz"));
        assert!(!is_installer("report.pdf"));
    }

    #[test]
    fn downloads_are_always_review() {
        let (cat, safety, _) = classify_download("Figma.dmg", false, Some(NOW - 2 * DAY), NOW, 90).unwrap();
        assert_eq!(cat, CategoryId::OldInstallers);
        assert_eq!(safety, Safety::ReviewRequired);

        let (cat, safety, _) = classify_download("notes.pdf", false, Some(NOW - 200 * DAY), NOW, 90).unwrap();
        assert_eq!(cat, CategoryId::OldDownloads);
        assert_eq!(safety, Safety::ReviewRequired);

        assert!(classify_download("notes.pdf", false, Some(NOW - 3 * DAY), NOW, 90).is_none());
        assert!(classify_download("x.zip", true, Some(NOW), NOW, 90).is_none());
    }

    #[test]
    fn artifact_detection_requires_project_markers() {
        // JS/TS requires package.json
        assert!(detect_artifact("node_modules", &sib(&[])).is_none());
        assert_eq!(detect_artifact("node_modules", &sib(&["package.json", "next.config.mjs"])).unwrap().ecosystem, "Next.js");
        assert_eq!(detect_artifact(".astro", &sib(&["package.json"])).unwrap().ecosystem, "Astro");
        assert!(detect_artifact("dist", &sib(&[])).is_none());

        // PHP / Laravel
        assert_eq!(detect_artifact("vendor", &sib(&["composer.json", "artisan"])).unwrap().ecosystem, "Laravel");
        assert!(detect_artifact("vendor", &sib(&["go.mod"])).is_none(), "Go vendor is source");

        // Rust & Java
        assert_eq!(detect_artifact("target", &sib(&["cargo.toml"])).unwrap().ecosystem, "Rust");
        assert!(detect_artifact("target", &sib(&["readme.md"])).is_none());
        assert!(detect_artifact("build", &sib(&["build.gradle.kts"])).is_some());

        // Python
        assert_eq!(detect_artifact(".venv", &sib(&["pyproject.toml"])).unwrap().ecosystem, "Python");
        assert!(detect_artifact("__pycache__", &sib(&["requirements.txt"])).is_some());

        // Flutter, Swift, .NET, Elixir, CMake
        assert_eq!(detect_artifact(".dart_tool", &sib(&["pubspec.yaml"])).unwrap().ecosystem, "Flutter");
        assert_eq!(detect_artifact(".build", &sib(&["package.swift"])).unwrap().ecosystem, "Swift");
        assert_eq!(detect_artifact("obj", &sib(&["app.csproj"])).unwrap().ecosystem, ".NET");
        assert_eq!(detect_artifact("_build", &sib(&["mix.exs"])).unwrap().ecosystem, "Elixir");
        let cmake_build = detect_artifact("build", &sib(&["cmakelists.txt"])).unwrap();
        assert!(cmake_build.requires_cmake_cache);
        assert!(detect_artifact("cmake-build-debug", &sib(&["cmakelists.txt"])).is_some());
    }

    #[test]
    fn nested_artifacts_require_markers() {
        assert_eq!(nested_artifacts(&sib(&["pubspec.yaml"]))[0].0, "ios/Pods");
        assert_eq!(nested_artifacts(&sib(&["gemfile", "config.ru"]))[0].1.ecosystem, "Rails");
        assert!(nested_artifacts(&sib(&["readme.md"])).is_empty());
    }

    #[test]
    fn active_projects_are_never_safe() {
        let a = detect_artifact("node_modules", &sib(&["package.json"])).unwrap();
        let (s, active, age, _) = classify_project(Some(NOW - 5 * DAY), NOW, 30, 90, &a, 1);
        assert_eq!((s, active, age), (Safety::ReviewRequired, true, Some(5)));

        let (s, active, _, _) = classify_project(Some(NOW - 45 * DAY), NOW, 30, 90, &a, 1);
        assert_eq!((s, active), (Safety::Safe, false));

        let (s, _, _, reason) = classify_project(Some(NOW - 400 * DAY), NOW, 30, 90, &a, 1);
        assert_eq!(s, Safety::Safe);
        assert!(reason.contains("npm/pnpm/yarn install"));

        let (s, active, _, _) = classify_project(None, NOW, 30, 90, &a, 1);
        assert_eq!((s, active), (Safety::ReviewRequired, true));
    }
}
