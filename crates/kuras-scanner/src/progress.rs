use kuras_core::ScanProgress;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub type ProgressCallback = Arc<dyn Fn(ScanProgress) + Send + Sync>;

pub struct ProgressTracker {
    cb: Option<ProgressCallback>,
    cancel: Arc<AtomicBool>,
    items: AtomicU64,
    bytes: AtomicU64,
    last_emit: Mutex<Instant>,
}

impl ProgressTracker {
    pub fn new(cb: Option<ProgressCallback>, cancel: Arc<AtomicBool>) -> Self {
        Self {
            cb,
            cancel,
            items: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            last_emit: Mutex::new(Instant::now() - Duration::from_secs(1)),
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    pub fn add_found(&self, items: u64, bytes: u64) {
        self.items.fetch_add(items, Ordering::Relaxed);
        self.bytes.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn emit(&self, phase: &str, label: &str, fraction: f32, current_path: Option<&str>, force: bool) {
        let Some(cb) = &self.cb else { return };
        if !force {
            if let Ok(mut last) = self.last_emit.try_lock() {
                if last.elapsed() < Duration::from_millis(100) {
                    return;
                }
                *last = Instant::now();
            } else {
                return;
            }
        } else if let Ok(mut last) = self.last_emit.lock() {
            *last = Instant::now();
        }

        cb(ScanProgress {
            phase: phase.to_string(),
            label: label.to_string(),
            fraction: fraction.clamp(0.0, 1.0),
            items_found: self.items.load(Ordering::Relaxed),
            bytes_found: self.bytes.load(Ordering::Relaxed),
            current_path: current_path.map(String::from),
        });
    }
}
