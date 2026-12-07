use kuras_core::OsKind;
use kuras_core::safety::SafetyContext;
use kuras_scanner::large_files::scan_home_and_large_files;
use kuras_scanner::progress::ProgressTracker;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

fn build_fixture(root: &Path, total_files: usize) {
    let dirs = 100usize;
    let per_dir = total_files / dirs;
    for d in 0..dirs {
        let dir = root.join(format!("projects/group_{}/pkg_{d}", d / 10));
        fs::create_dir_all(&dir).unwrap();
        for f in 0..per_dir {
            let ext = if f % 20 == 0 { "jpg" } else if f % 50 == 0 { "mp4" } else { "txt" };
            let p = dir.join(format!("file_{f}.{ext}"));
            fs::write(&p, b"kuras-bench-payload").unwrap();
        }
    }

    // Add symlink + permission-denied directory on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let locked = root.join("locked_dir");
        fs::create_dir_all(&locked).unwrap();
        let _ = fs::write(locked.join("secret.txt"), b"x");
        let _ = fs::set_permissions(&locked, fs::Permissions::from_mode(0o000));

        let link_target = root.join("projects/group_0/pkg_0/file_0.jpg");
        let _ = symlink(&link_target, root.join("projects/symlink_test.jpg"));
    }
}

fn cleanup_locked(root: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let locked = root.join("locked_dir");
        let _ = fs::set_permissions(&locked, fs::Permissions::from_mode(0o755));
    }
}

fn run_bench(total_files: usize) {
    let tmp = tempfile::tempdir().unwrap();
    build_fixture(tmp.path(), total_files);

    let ctx = SafetyContext::new(tmp.path(), OsKind::current());
    let cancel = Arc::new(AtomicBool::new(false));
    let tracker = ProgressTracker::new(None, cancel.clone());

    let t0 = Instant::now();
    let (breakdown, items) = scan_home_and_large_files(tmp.path(), &[], &ctx, &cancel, &tracker);
    let elapsed = t0.elapsed();
    let files_per_sec = total_files as f64 / elapsed.as_secs_f64().max(0.0001);
    println!(
        "fixture={total_files} files | elapsed={:.1} ms | throughput={:.0} files/s | folders={} | items={}",
        elapsed.as_secs_f64() * 1000.0,
        files_per_sec,
        breakdown.len(),
        items.len()
    );

    cleanup_locked(tmp.path());
}

fn run_cancel_and_repeat_bench() {
    let tmp = tempfile::tempdir().unwrap();
    build_fixture(tmp.path(), 50_000);
    let ctx = SafetyContext::new(tmp.path(), OsKind::current());

    // Cancellation latency test
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel_thread = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(30));
        cancel_thread.store(true, Ordering::Relaxed);
    });
    let tracker = ProgressTracker::new(None, cancel.clone());
    let t0 = Instant::now();
    let _ = scan_home_and_large_files(tmp.path(), &[], &ctx, &cancel, &tracker);
    let cancel_elapsed = t0.elapsed();
    println!("cancel_test_50k | stopped_in={:.1} ms", cancel_elapsed.as_secs_f64() * 1000.0);

    // Repeated 10x scan footprint check (verifying no temp/cache growth on disk)
    let before_entries = fs::read_dir(tmp.path()).unwrap().count();
    let t_rep = Instant::now();
    for _ in 0..10 {
        let c = Arc::new(AtomicBool::new(false));
        let tr = ProgressTracker::new(None, c.clone());
        let _ = scan_home_and_large_files(tmp.path(), &[], &ctx, &c, &tr);
    }
    let after_entries = fs::read_dir(tmp.path()).unwrap().count();
    println!(
        "repeat_10x_50k | total={:.1} ms | avg={:.1} ms | disk_entries_delta={}",
        t_rep.elapsed().as_secs_f64() * 1000.0,
        t_rep.elapsed().as_secs_f64() * 100.0,
        after_entries as isize - before_entries as isize
    );

    cleanup_locked(tmp.path());
}

fn main() {
    run_bench(10_000);
    run_bench(50_000);
    run_bench(100_000);
    run_cancel_and_repeat_bench();
}
