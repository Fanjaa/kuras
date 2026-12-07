use crate::progress::ProgressTracker;
use crate::size::dir_size_and_mtime;
use kuras_core::classifier::{classify_project, detect_artifact, nested_artifacts};
use kuras_core::safety::{SafetyContext, finalize_safety};
use kuras_core::{CategoryId, Item, ProjectInfo, now_unix};
use rayon::prelude::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const SKIP_DIRS: &[&str] = &[
    ".git",
    ".hg",
    ".svn",
    ".Trash",
    "Library",
    "AppData",
    "Applications",
    "Pictures",
    "Music",
    "Movies",
    "node_modules",
    "target",
    "vendor",
    ".next",
    ".nuxt",
    ".svelte-kit",
    ".astro",
    ".venv",
    "venv",
    "__pycache__",
    ".dart_tool",
    ".gradle",
    "pods",
    ".build",
    "_build",
    "deps",
    ".cargo",
    ".npm",
    ".pnpm-store",
    ".gradle",
    ".m2",
    ".rustup",
    ".pyenv",
    ".nvm",
    ".orbstack",
    ".colima",
    ".docker",
];

struct FoundArtifact {
    project_path: PathBuf,
    project_name: String,
    artifact_path: PathBuf,
    artifact: &'static str,
    ecosystem: &'static str,
    reinstall_hint: &'static str,
}

fn walk_for_artifacts(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    excludes: &HashSet<PathBuf>,
    cancel: &AtomicBool,
    out: &mut Vec<FoundArtifact>,
) {
    if cancel.load(Ordering::Relaxed) || depth > max_depth || excludes.contains(dir) {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut subdirs = Vec::new();
    let mut siblings = Vec::new();

    for entry in rd.flatten() {
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        siblings.push(name.to_lowercase());
        if ft.is_dir() {
            subdirs.push((name, entry.path()));
        }
    }

    let mut matched_here = Vec::new();
    let mut recurse = Vec::new();

    for (name, path) in subdirs {
        let lower = name.to_lowercase();
        if let Some(m) = detect_artifact(&lower, &siblings) {
            if !m.requires_cmake_cache || path.join("CMakeCache.txt").is_file() {
                matched_here.push((path, m));
            }
        } else if !SKIP_DIRS.iter().any(|s| s.eq_ignore_ascii_case(&name)) && !name.starts_with('.') {
            recurse.push(path);
        }
    }

    for (rel, m) in nested_artifacts(&siblings) {
        let nested = dir.join(rel);
        if nested.is_dir() {
            matched_here.push((nested, m));
        }
    }

    let proj_name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| dir.to_string_lossy().into_owned());

    for (artifact_path, m) in matched_here {
        out.push(FoundArtifact {
            project_path: dir.to_path_buf(),
            project_name: proj_name.clone(),
            artifact_path,
            artifact: m.artifact,
            ecosystem: m.ecosystem,
            reinstall_hint: m.reinstall_hint,
        });
    }

    for sub in recurse {
        walk_for_artifacts(&sub, depth + 1, max_depth, excludes, cancel, out);
    }
}

/// Latest mtime among top-level files/folders in the project root (excluding the artifact itself).
fn project_last_activity(project_dir: &Path) -> Option<i64> {
    let rd = std::fs::read_dir(project_dir).ok()?;
    let mut latest: Option<i64> = None;
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if matches!(name.as_str(), "node_modules" | "target" | "vendor" | "dist" | "build" | ".next" | ".nuxt" | ".venv") {
            continue;
        }
        if let Ok(m) = entry.metadata()
            && let Some(t) = m.modified().ok().and_then(kuras_core::system_time_to_unix)
        {
            latest = Some(latest.map_or(t, |p| p.max(t)));
        }
    }
    latest
}

pub fn scan_dev_projects(
    home: &Path,
    excludes: &[PathBuf],
    ctx: &SafetyContext,
    cancel: &AtomicBool,
    tracker: &ProgressTracker,
) -> Vec<Item> {
    let exclude_set: HashSet<PathBuf> = excludes.iter().cloned().collect();
    let mut found = Vec::new();
    walk_for_artifacts(home, 0, 5, &exclude_set, cancel, &mut found);

    let now = now_unix();
    found
        .into_par_iter()
        .filter_map(|f| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let (size, art_mtime) = dir_size_and_mtime(&f.artifact_path, cancel);
            if size < 1_000_000 {
                return None;
            }
            let last_activity = project_last_activity(&f.project_path).or(art_mtime);
            let dummy_match = kuras_core::classifier::ArtifactMatch {
                artifact: f.artifact,
                ecosystem: f.ecosystem,
                reinstall_hint: f.reinstall_hint,
                requires_cmake_cache: false,
            };
            let (base_safety, active, age_days, reason) =
                classify_project(last_activity, now, 30, 90, &dummy_match, size);
            let safety = finalize_safety(base_safety, &f.artifact_path, ctx)?;

            tracker.add_found(1, size);
            tracker.emit("dev", "Memindai artefak proyek developer", 0.55, Some(&f.project_name), false);

            let mut item = Item::new_path(
                CategoryId::DevArtifacts,
                format!("{} ({})", f.project_name, f.artifact),
                f.artifact_path,
                size,
                last_activity,
                safety,
                reason,
            );
            item.project = Some(ProjectInfo {
                project_name: f.project_name,
                project_path: f.project_path,
                artifact: f.artifact.to_string(),
                ecosystem: f.ecosystem.to_string(),
                last_activity,
                age_days,
                active,
            });
            Some(item)
        })
        .collect()
}
