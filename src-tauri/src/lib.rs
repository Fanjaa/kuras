use kuras_cleaner::audit::{AuditEntry, default_audit_path, read_audit};
use kuras_cleaner::{CleanReport, CleanRequest, execute_clean};
use kuras_core::os::current_provider;
use kuras_core::{ScanReport, StorageOverview};
use kuras_scanner::{ScanOptions, scan_system};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, State};

struct AppState {
    report: Mutex<Option<ScanReport>>,
    cancel_flag: Mutex<Option<Arc<AtomicBool>>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            report: Mutex::new(None),
            cancel_flag: Mutex::new(None),
        }
    }
}

#[tauri::command]
async fn get_storage_overview() -> Result<StorageOverview, String> {
    tauri::async_runtime::spawn_blocking(|| current_provider().storage_overview())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn start_scan(app: tauri::AppHandle, state: State<'_, AppState>) -> Result<ScanReport, String> {
    let flag = {
        let mut guard = state
            .cancel_flag
            .lock()
            .map_err(|_| "Gagal mengunci state pemindaian.".to_string())?;
        if let Some(prev) = guard.take() {
            prev.store(true, Ordering::Relaxed);
        }
        let flag = Arc::new(AtomicBool::new(false));
        *guard = Some(flag.clone());
        flag
    };

    let app_handle = app.clone();
    let report = tauri::async_runtime::spawn_blocking(move || {
        let cb = Arc::new(move |prog: kuras_core::ScanProgress| {
            let _ = app_handle.emit("scan://progress", prog);
        });
        scan_system(ScanOptions {
            cancel: flag,
            on_progress: Some(cb),
        })
    })
    .await
    .map_err(|e| e.to_string())?;

    if let Ok(mut rep_guard) = state.report.lock() {
        *rep_guard = Some(report.clone());
    }
    Ok(report)
}

#[tauri::command]
fn cancel_scan(state: State<'_, AppState>) {
    if let Ok(guard) = state.cancel_flag.lock()
        && let Some(flag) = guard.as_ref()
    {
        flag.store(true, Ordering::Relaxed);
    }
}

#[tauri::command]
async fn clean_items(
    req: CleanRequest,
    state: State<'_, AppState>,
) -> Result<CleanReport, String> {
    let report = {
        let guard = state.report.lock().map_err(|_| "State terkunci".to_string())?;
        guard
            .clone()
            .ok_or_else(|| "Belum ada hasil pemindaian. Silakan Scan terlebih dahulu.".to_string())?
    };

    let clean_report = tauri::async_runtime::spawn_blocking(move || {
        let provider = current_provider();
        execute_clean(&report, &req, provider.as_ref())
    })
    .await
    .map_err(|e| e.to_string())?;

    if !clean_report.dry_run {
        let cleaned_ids: HashSet<String> = clean_report
            .results
            .iter()
            .filter(|r| r.success)
            .map(|r| r.id.clone())
            .collect();
        if !cleaned_ids.is_empty()
            && let Ok(mut guard) = state.report.lock()
            && let Some(rep) = guard.as_mut()
        {
            rep.remove_items(&cleaned_ids);
        }
    }

    Ok(clean_report)
}

#[tauri::command]
fn reveal_in_file_manager(path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if !p.exists() {
        return Err("Path tidak ditemukan di disk.".into());
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg("-R")
            .arg(&p)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(format!("/select,{}", p.display()))
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        let target = if p.is_dir() { &p } else { p.parent().unwrap_or(&p) };
        std::process::Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn get_audit_history() -> Vec<AuditEntry> {
    default_audit_path()
        .map(|p| read_audit(&p))
        .unwrap_or_default()
}

#[tauri::command]
fn open_full_disk_access_settings() -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles")
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_storage_overview,
            start_scan,
            cancel_scan,
            clean_items,
            reveal_in_file_manager,
            open_full_disk_access_settings,
            get_audit_history,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
