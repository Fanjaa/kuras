//! Declarative cleanup rules provided by each OS provider.

use crate::model::{CategoryId, Safety};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleMode {
    /// The matched path is one item (deleted as a whole).
    Whole,
    /// Each direct child of the matched path is one item.
    Children { min_age_days: Option<u32> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanRule {
    pub category: CategoryId,
    /// Absolute path. Any segment may contain `*` wildcards (single level).
    pub pattern: PathBuf,
    pub mode: RuleMode,
    pub safety: Safety,
    /// Friendly name, e.g. "Google Chrome". Defaults to the folder name.
    pub label: Option<String>,
    /// One sentence for the UI.
    pub reason: String,
    /// Child names (lower-case) starting with any of these are skipped.
    pub exclude_prefixes: Vec<String>,
    pub permanent_only: bool,
}

impl CleanRule {
    pub fn whole(category: CategoryId, pattern: PathBuf, safety: Safety, reason: impl Into<String>) -> Self {
        Self {
            category,
            pattern,
            mode: RuleMode::Whole,
            safety,
            label: None,
            reason: reason.into(),
            exclude_prefixes: vec![],
            permanent_only: false,
        }
    }

    pub fn children(category: CategoryId, pattern: PathBuf, safety: Safety, reason: impl Into<String>) -> Self {
        Self { mode: RuleMode::Children { min_age_days: None }, ..Self::whole(category, pattern, safety, reason) }
    }

    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }

    pub fn min_age(mut self, days: u32) -> Self {
        self.mode = RuleMode::Children { min_age_days: Some(days) };
        self
    }

    pub fn exclude(mut self, prefixes: &[&str]) -> Self {
        self.exclude_prefixes = prefixes.iter().map(|s| s.to_lowercase()).collect();
        self
    }

    pub fn permanent_only(mut self) -> Self {
        self.permanent_only = true;
        self
    }
}

/// Case-insensitive single-segment wildcard match (`*` = any run of chars).
pub fn wildcard_match(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let n: Vec<char> = name.to_lowercase().chars().collect();
    let (mut pi, mut ni) = (0usize, 0usize);
    let (mut star, mut mark) = (None::<usize>, 0usize);
    while ni < n.len() {
        if pi < p.len() && (p[pi] == n[ni]) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wildcard() {
        assert!(wildcard_match("*", "Default"));
        assert!(wildcard_match("*.ShipIt", "com.microsoft.VSCode.ShipIt"));
        assert!(wildcard_match("*-updater", "notion-updater"));
        assert!(!wildcard_match("*-updater", "updater-config"));
        assert!(wildcard_match("Profile*", "profile 1"));
        assert!(!wildcard_match("Cache", "Code Cache"));
    }
}
