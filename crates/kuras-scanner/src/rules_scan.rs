use crate::progress::ProgressTracker;
use crate::size::dir_size_and_mtime;
use kuras_core::classifier::age_days;
use kuras_core::rules::{CleanRule, RuleMode, wildcard_match};
use kuras_core::safety::{SafetyContext, finalize_safety};
use kuras_core::{CategoryId, Item, now_unix};
use rayon::prelude::*;
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::AtomicBool;

#[derive(Clone)]
struct Candidate {
    category: CategoryId,
    name: String,
    path: PathBuf,
    safety: kuras_core::Safety,
    reason: String,
    permanent_only: bool,
}

/// Expand a path pattern containing single-segment `*` wildcards.
pub fn expand_pattern(pattern: &Path) -> Vec<PathBuf> {
    let mut current = Vec::new();
    let mut rest = Vec::new();
    let mut comps = pattern.components().peekable();

    while let Some(c) = comps.next() {
        match c {
            Component::Prefix(p) => {
                current.push(PathBuf::from(p.as_os_str()));
            }
            Component::RootDir => {
                if current.is_empty() {
                    current.push(PathBuf::from(std::path::MAIN_SEPARATOR_STR));
                } else {
                    for p in &mut current {
                        p.push(std::path::MAIN_SEPARATOR_STR);
                    }
                }
            }
            Component::Normal(seg) => {
                let s = seg.to_string_lossy();
                if s.contains('*') {
                    rest.push(s.into_owned());
                    for r in comps {
                        rest.push(r.as_os_str().to_string_lossy().into_owned());
                    }
                    break;
                }
                if current.is_empty() {
                    current.push(PathBuf::from(seg));
                } else {
                    for p in &mut current {
                        p.push(seg);
                    }
                }
            }
            _ => {}
        }
    }

    if current.is_empty() {
        return vec![];
    }

    for seg in rest {
        let mut next = Vec::new();
        for base in current {
            if !seg.contains('*') {
                let p = base.join(&seg);
                if p.exists() {
                    next.push(p);
                }
                continue;
            }
            let Ok(rd) = std::fs::read_dir(&base) else { continue };
            for entry in rd.flatten() {
                let name = entry.file_name();
                if wildcard_match(&seg, &name.to_string_lossy()) {
                    next.push(entry.path());
                }
            }
        }
        current = next;
        if current.is_empty() {
            break;
        }
    }

    current.into_iter().filter(|p| p.exists()).collect()
}

pub fn scan_rules(
    rules: &[CleanRule],
    ctx: &SafetyContext,
    cancel: &AtomicBool,
    tracker: &ProgressTracker,
) -> Vec<Item> {
    let now = now_unix();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut candidates: Vec<Candidate> = Vec::new();

    for rule in rules {
        if tracker.is_cancelled() {
            break;
        }
        for matched in expand_pattern(&rule.pattern) {
            match rule.mode {
                RuleMode::Whole => {
                    if !seen.insert(matched.clone()) {
                        continue;
                    }
                    if let Some(safety) = finalize_safety(rule.safety, &matched, ctx) {
                        let name = rule
                            .label
                            .clone()
                            .unwrap_or_else(|| {
                                matched
                                    .file_name()
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| matched.to_string_lossy().into_owned())
                            });
                        candidates.push(Candidate {
                            category: rule.category,
                            name,
                            path: matched,
                            safety,
                            reason: rule.reason.clone(),
                            permanent_only: rule.permanent_only,
                        });
                    }
                }
                RuleMode::Children { min_age_days } => {
                    // Mark parent as seen? No, children are individual items.
                    let Ok(rd) = std::fs::read_dir(&matched) else { continue };
                    for entry in rd.flatten() {
                        let child = entry.path();
                        let fname = entry.file_name().to_string_lossy().into_owned();
                        let lower = fname.to_lowercase();
                        if rule.exclude_prefixes.iter().any(|p| lower.starts_with(p)) {
                            continue;
                        }
                        if !seen.insert(child.clone()) {
                            continue;
                        }
                        if let Some(min_days) = min_age_days
                            && let Ok(m) = entry.metadata()
                            && let Some(mtime) = m.modified().ok().and_then(kuras_core::system_time_to_unix)
                            && age_days(Some(mtime), now).unwrap_or(0) < min_days
                        {
                            continue;
                        }
                        if let Some(safety) = finalize_safety(rule.safety, &child, ctx) {
                            let name = match &rule.label {
                                Some(lbl) => format!("{lbl} · {fname}"),
                                None => fname,
                            };
                            candidates.push(Candidate {
                                category: rule.category,
                                name,
                                path: child,
                                safety,
                                reason: rule.reason.clone(),
                                permanent_only: rule.permanent_only,
                            });
                        }
                    }
                }
            }
        }
    }

    let items: Vec<Item> = candidates
        .into_par_iter()
        .filter_map(|c| {
            if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                return None;
            }
            let (size, modified) = dir_size_and_mtime(&c.path, cancel);
            if size < 4096 {
                return None;
            }
            tracker.add_found(1, size);
            tracker.emit("rules", "Memindai cache sistem & aplikasi", 0.25, Some(&c.name), false);
            let mut item = Item::new_path(c.category, c.name, c.path, size, modified, c.safety, c.reason);
            item.permanent_only = c.permanent_only;
            Some(item)
        })
        .collect();

    items
}
