//! Synthetic filesystem & cancellation benchmark for `kuras-scanner`.
//!
//! Limitations:
//! - Runs against a synthetic fixture in a temporary directory; OS metadata/page
//!   cache may remain warm across fixture creation and scanning on macOS/Windows
//!   unless the OS cache is cold (e.g. after reboot). Treat single-process or
//!   fresh-fixture scans without OS cache control as APPROXIMATE cold-cache.
//! - Measures the standalone Rust scanner only (excludes Tauri/WebView GUI RAM).
//!
//! Usage:
//! - `cargo run --release -p kuras-scanner --example bench` (self-contained TempDir suite)
//! - `bench --create <temp_dir> <count>` / `--scan <temp_dir> <count> <runs>` /
//!   `--cancel <temp_dir> <delay_ms>` / `--cleanup <temp_dir>`

use kuras_core::OsKind;
use kuras_core::safety::SafetyContext;
use kuras_scanner::large_files::scan_home_and_large_files;
use kuras_scanner::progress::ProgressTracker;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const FIXTURE_MARKER: &str = ".kuras_bench_fixture";

fn build_fixture(root: &Path, total_files: usize) -> (usize, usize) {
    fs::create_dir_all(root).unwrap();
    fs::write(root.join(FIXTURE_MARKER), b"kuras-synthetic-benchmark").unwrap();

    let mut files_created = 0usize;
    let mut dirs_created = 0usize;

    let wide_count = (total_files / 10).max(100).min(total_files);
    let wide_dir = root.join("Downloads/bulk_assets");
    fs::create_dir_all(&wide_dir).unwrap();
    dirs_created += 2;
    for i in 0..wide_count {
        let ext = match i % 5 {
            0 => "jpg",
            1 => "mp4",
            2 => "log",
            3 => "json",
            _ => "txt",
        };
        fs::write(wide_dir.join(format!("asset_{i}.{ext}")), b"kuras-wide-payload").unwrap();
        files_created += 1;
    }

    let remaining = total_files.saturating_sub(files_created);
    let buckets = 100usize;
    let per_bucket = remaining.div_ceil(buckets).max(1);
    for b in 0..buckets {
        if files_created >= total_files {
            break;
        }
        let deep = root.join(format!(
            "Projects/org_{}/team_{}/svc_{}/src/nested/mod_{b}",
            b / 25,
            (b / 5) % 5,
            b % 5
        ));
        fs::create_dir_all(&deep).unwrap();
        dirs_created += 6;
        for f in 0..per_bucket {
            if files_created >= total_files {
                break;
            }
            let ext = match f % 6 {
                0 => "jpg",
                1 => "mp4",
                2 => "rs",
                3 => "ts",
                4 => "json",
                _ => "txt",
            };
            fs::write(deep.join(format!("file_{f}.{ext}")), b"kuras-nested-payload").unwrap();
            files_created += 1;
        }
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let locked = root.join("locked_dir");
        fs::create_dir_all(&locked).unwrap();
        dirs_created += 1;
        let _ = fs::write(locked.join("secret.txt"), b"x");
        let _ = fs::set_permissions(&locked, fs::Permissions::from_mode(0o000));

        let link_target = wide_dir.join("asset_0.jpg");
        let _ = symlink(&link_target, root.join("Projects/symlink_test.jpg"));
    }

    (files_created, dirs_created)
}

/// Only removes directories that carry our own `FIXTURE_MARKER` inside `temp_dir()`.
fn safe_cleanup_fixture(root: &Path) {
    if !root.exists() {
        return;
    }
    let marker = root.join(FIXTURE_MARKER);
    if !marker.exists() {
        eprintln!("Refusing to delete {}: missing {FIXTURE_MARKER}", root.display());
        return;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let locked = root.join("locked_dir");
        let _ = fs::set_permissions(&locked, fs::Permissions::from_mode(0o755));
    }
    let _ = fs::remove_dir_all(root);
}

fn run_scan_suite(root: &Path, count: usize, runs: usize) {
    let ctx = SafetyContext::new(root, OsKind::current());
    let mut times = Vec::with_capacity(runs);
    for r in 1..=runs {
        let cancel = Arc::new(AtomicBool::new(false));
        let tracker = ProgressTracker::new(None, cancel.clone());
        let t0 = Instant::now();
        let (breakdown, items) = scan_home_and_large_files(root, &[], &ctx, &cancel, &tracker);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        let fps = count as f64 / (ms / 1000.0).max(0.0001);
        println!(
            "run={r} files={count} elapsed_ms={ms:.1} files_per_sec={fps:.0} folders={} items={}",
            breakdown.len(),
            items.len()
        );
        times.push(ms);
    }
    let avg = times.iter().sum::<f64>() / times.len() as f64;
    let mut sorted = times;
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = sorted[sorted.len() / 2];
    let med_fps = count as f64 / (median / 1000.0).max(0.0001);
    println!("summary files={count} runs={runs} avg_ms={avg:.1} median_ms={median:.1} median_fps={med_fps:.0}");
}

fn run_cancel_suite(root: &Path, delay_ms: u64) {
    let ctx = SafetyContext::new(root, OsKind::current());
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel_t = cancel.clone();
    let triggered_at = Arc::new(std::sync::Mutex::new(None::<Instant>));
    let trig_t = triggered_at.clone();

    let t0 = Instant::now();
    let handle = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(delay_ms));
        *trig_t.lock().unwrap() = Some(Instant::now());
        cancel_t.store(true, Ordering::SeqCst);
    });

    let tracker = ProgressTracker::new(None, cancel.clone());
    let _ = scan_home_and_large_files(root, &[], &ctx, &cancel, &tracker);
    let loop_stopped = Instant::now();
    let _ = handle.join();
    let post_join = Instant::now();

    let trig = *triggered_at.lock().unwrap();
    let actual_trigger_ms = trig.map(|t| t.duration_since(t0).as_secs_f64() * 1000.0).unwrap_or(0.0);
    let trigger_to_loop_stop_ms =
        trig.map(|t| loop_stopped.duration_since(t).as_secs_f64() * 1000.0).unwrap_or(0.0);
    let trigger_to_exit_ms =
        trig.map(|t| post_join.duration_since(t).as_secs_f64() * 1000.0).unwrap_or(0.0);
    let total_scan_ms = loop_stopped.duration_since(t0).as_secs_f64() * 1000.0;

    println!(
        "cancel scheduled_ms={delay_ms} actual_trigger_ms={actual_trigger_ms:.2} total_scan_ms={total_scan_ms:.2} trigger_to_loop_stop_ms={trigger_to_loop_stop_ms:.2} trigger_to_exit_ms={trigger_to_exit_ms:.2}"
    );
}

fn run_default_self_contained() {
    for count in [10_000usize, 50_000, 100_000] {
        let tmp = tempfile::tempdir().unwrap();
        let (files, dirs) = build_fixture(tmp.path(), count);
        println!("=== SELF_CONTAINED_WARM {count} (created files={files} dirs={dirs}) ===");
        run_scan_suite(tmp.path(), count, 3);
        if count == 100_000 {
            for delay in [30u64, 100, 500] {
                run_cancel_suite(tmp.path(), delay);
            }
        }
        safe_cleanup_fixture(tmp.path());
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("");
    match mode {
        "" => run_default_self_contained(),
        "--create" => {
            let dir = PathBuf::from(&args[2]);
            let count: usize = args[3].parse().unwrap();
            let t0 = Instant::now();
            let (files, dirs) = build_fixture(&dir, count);
            println!("created files={files} dirs={dirs} in {:.1} ms", t0.elapsed().as_secs_f64() * 1000.0);
        }
        "--scan" => {
            let dir = PathBuf::from(&args[2]);
            let count: usize = args[3].parse().unwrap();
            let runs: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(3);
            run_scan_suite(&dir, count, runs);
        }
        "--cancel" => {
            let dir = PathBuf::from(&args[2]);
            let delay_ms: u64 = args[3].parse().unwrap();
            run_cancel_suite(&dir, delay_ms);
        }
        "--cleanup" => {
            let dir = PathBuf::from(&args[2]);
            safe_cleanup_fixture(&dir);
        }
        _ => {
            eprintln!("Usage: bench [--create|--scan|--cancel|--cleanup <dir> ...]");
            std::process::exit(2);
        }
    }
}
