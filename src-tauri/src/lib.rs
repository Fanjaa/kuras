use kuras_cleaner::audit::{AuditEntry, default_audit_path, read_audit};
use kuras_cleaner::{CleanReport, CleanRequest, CleanupPreviewReport, execute_clean, preview_cleanup};
use kuras_core::os::current_provider;
use kuras_core::{Group, ScanReport, ScanScope, StorageOverview, recommend};
use kuras_scanner::{ScanOptions, scan_with_scope};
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

#[allow(dead_code)]
fn split_windows_command(raw: &str) -> Option<(String, Vec<String>)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in trimmed.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ' ' | '\t' if !in_quotes => {
                if !cur.is_empty() {
                    parts.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    let exe = parts.first()?.clone();
    let lower = exe.to_lowercase();
    if lower.ends_with("cmd.exe")
        || lower == "cmd"
        || lower.ends_with("powershell.exe")
        || lower == "powershell"
        || lower == "pwsh"
        || lower.ends_with("pwsh.exe")
    {
        return None;
    }
    Some((exe, parts.into_iter().skip(1).collect()))
}

#[tauri::command]
async fn run_app_uninstaller(
    app_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let cmd_str = {
        let guard = state.report.lock().map_err(|_| "State terkunci".to_string())?;
        let report = guard
            .as_ref()
            .ok_or_else(|| "Belum ada hasil pemindaian.".to_string())?;
        report
            .apps
            .iter()
            .find(|a| a.id == app_id)
            .and_then(|a| a.uninstall_command.clone())
            .ok_or_else(|| "Uninstaller tidak ditemukan untuk aplikasi ini.".to_string())?
    };

    #[cfg(windows)]
    {
        let (exe, args) = split_windows_command(&cmd_str)
            .ok_or_else(|| "Perintah uninstaller tidak didukung demi keamanan.".to_string())?;
        std::process::Command::new(&exe)
            .args(&args)
            .spawn()
            .map_err(|e| format!("Gagal menjalankan uninstaller: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = cmd_str;
        Err("Native uninstaller hanya tersedia di Windows.".to_string())
    }
}

#[tauri::command]
async fn get_storage_overview() -> Result<StorageOverview, String> {
    tauri::async_runtime::spawn_blocking(|| current_provider().storage_overview())
        .await
        .map_err(|e| e.to_string())
}

fn merge_report(prev: &mut ScanReport, incoming: ScanReport, scope: ScanScope) {
    let target_group = match scope {
        ScanScope::All => {
            *prev = incoming;
            return;
        }
        ScanScope::System => Group::System,
        ScanScope::Files => Group::Files,
        ScanScope::Dev => Group::Dev,
        ScanScope::Apps => Group::Apps,
    };

    prev.started_at = incoming.started_at;
    prev.duration_ms = incoming.duration_ms;
    prev.cancelled = incoming.cancelled;
    prev.storage = incoming.storage;

    prev.categories.retain(|c| c.group != target_group);
    prev.categories.extend(incoming.categories);

    if scope == ScanScope::Apps {
        prev.apps = incoming.apps;
    }
    if scope == ScanScope::Dev {
        prev.docker = incoming.docker;
    }
    if scope == ScanScope::Files {
        prev.home_breakdown = incoming.home_breakdown;
    }
    prev.recommendations = recommend::generate(prev);
}

#[tauri::command]
async fn start_scan(
    scope: Option<ScanScope>,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<ScanReport, String> {
    let scope = scope.unwrap_or(ScanScope::All);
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
        scan_with_scope(
            scope,
            ScanOptions {
                cancel: flag,
                on_progress: Some(cb),
            },
        )
    })
    .await
    .map_err(|e| e.to_string())?;

    if let Ok(mut rep_guard) = state.report.lock() {
        if let Some(existing) = rep_guard.as_mut() {
            merge_report(existing, report, scope);
            return Ok(existing.clone());
        }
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
async fn preview_cleanup_cmd(
    req: CleanRequest,
    state: State<'_, AppState>,
) -> Result<CleanupPreviewReport, String> {
    let report = {
        let guard = state.report.lock().map_err(|_| "State terkunci".to_string())?;
        guard
            .clone()
            .ok_or_else(|| "Belum ada hasil pemindaian. Silakan Scan terlebih dahulu.".to_string())?
    };

    tauri::async_runtime::spawn_blocking(move || {
        let provider = current_provider();
        preview_cleanup(&report, &req, provider.as_ref())
    })
    .await
    .map_err(|e| e.to_string())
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
fn open_media_externally(path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if !p.is_file() {
        return Err("File media tidak ditemukan.".into());
    }
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    const ALLOWED_MEDIA_EXTS: &[&str] = &[
        "png", "jpg", "jpeg", "webp", "gif", "bmp", "heic", "heif", "tiff", "mp4", "mov", "mkv",
        "avi", "webm", "m4v",
    ];
    if !ALLOWED_MEDIA_EXTS.contains(&ext.as_str()) {
        return Err("Format file tidak diizinkan untuk dibuka langsung.".into());
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&p)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&p)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&p)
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

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = *chunk.get(1).unwrap_or(&0) as usize;
        let b2 = *chunk.get(2).unwrap_or(&0) as usize;
        out.push(TABLE[b0 >> 2] as char);
        out.push(TABLE[((b0 & 3) << 4) | (b1 >> 4)] as char);
        out.push(if chunk.len() > 1 { TABLE[((b1 & 15) << 2) | (b2 >> 6)] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[b2 & 63] as char } else { '=' });
    }
    out
}

#[tauri::command]
async fn read_image_preview(path: String, full: Option<bool>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || read_image_preview_sync(path, full.unwrap_or(false)))
        .await
        .map_err(|e| e.to_string())?
}

fn read_image_preview_sync(path: String, full: bool) -> Result<String, String> {
    let p = PathBuf::from(&path);
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        _ => return Err("Format gambar tidak didukung untuk preview.".into()),
    };
    let meta = std::fs::metadata(&p).map_err(|e| e.to_string())?;
    if meta.len() > 15 * 1024 * 1024 {
        return Err("Ukuran gambar terlalu besar untuk preview (>15 MB).".into());
    }

    #[cfg(target_os = "macos")]
    if !full && meta.len() > 256 * 1024 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in path.as_bytes() {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        let tmp = std::env::temp_dir().join(format!("kuras_thumb_{}_{h:x}.jpg", std::process::id()));
        let ok = std::process::Command::new("/usr/bin/sips")
            .args(["-s", "format", "jpeg", "-s", "formatOptions", "75", "-Z", "400"])
            .arg(&p)
            .arg("--out")
            .arg(&tmp)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        let resized = if ok { std::fs::read(&tmp).ok() } else { None };
        let _ = std::fs::remove_file(&tmp);
        if let Some(b) = resized {
            return Ok(format!("data:image/jpeg;base64,{}", encode_base64(&b)));
        }
    }

    let _ = full;
    let bytes = std::fs::read(&p).map_err(|e| e.to_string())?;
    Ok(format!("data:{mime};base64,{}", encode_base64(&bytes)))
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

#[tauri::command]
fn read_app_icon(app_path: String) -> Result<String, String> {
    #[cfg(target_os = "macos")]
    {
        let app = PathBuf::from(&app_path);
        let res_dir = app.join("Contents/Resources");
        if !res_dir.is_dir() {
            return Err("No Resources directory".into());
        }
        let mut icns_path: Option<PathBuf> = None;
        let plist_path = app.join("Contents/Info.plist");
        if let Ok(val) = plist::Value::from_file(&plist_path)
            && let Some(icon_file) = val
                .as_dictionary()
                .and_then(|d| d.get("CFBundleIconFile").or_else(|| d.get("CFBundleIconName")))
                .and_then(|v| v.as_string())
        {
            let name = if icon_file.ends_with(".icns") {
                icon_file.to_string()
            } else {
                format!("{icon_file}.icns")
            };
            let cand = res_dir.join(&name);
            if cand.is_file() {
                icns_path = Some(cand);
            }
        }
        if icns_path.is_none()
            && let Ok(rd) = std::fs::read_dir(&res_dir)
        {
            icns_path = rd
                .flatten()
                .map(|e| e.path())
                .find(|p| p.extension().and_then(|e| e.to_str()) == Some("icns"));
        }
        let Some(icns) = icns_path else {
            return Err("No .icns found".into());
        };

        let tmp = std::env::temp_dir().join(format!(
            "kuras_icon_{}_{}.png",
            std::process::id(),
            app.file_name().map(|n| n.to_string_lossy().len()).unwrap_or(0)
        ));
        let ok = std::process::Command::new("/usr/bin/sips")
            .args(["-s", "format", "png", "-z", "64", "64"])
            .arg(&icns)
            .arg("--out")
            .arg(&tmp)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        let bytes = if ok { std::fs::read(&tmp).ok() } else { None };
        let _ = std::fs::remove_file(&tmp);
        if let Some(b) = bytes {
            return Ok(format!("data:image/png;base64,{}", encode_base64(&b)));
        }
        return Err("Failed to convert icon".into());
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app_path;
        Err("App icon preview only supported on macOS".into())
    }
}

fn cleanup_stale_kuras_temp() {
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    let now = std::time::SystemTime::now();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        let is_kuras_temp = (name_str.starts_with("kuras_icon_") && name_str.ends_with(".png"))
            || (name_str.starts_with("kuras_thumb_") && name_str.ends_with(".jpg"));
        if !is_kuras_temp {
            continue;
        }
        if let Ok(meta) = entry.metadata()
            && let Ok(mtime) = meta.modified()
            && let Ok(age) = now.duration_since(mtime)
            && age > std::time::Duration::from_secs(3600)
        {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    cleanup_stale_kuras_temp();
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_storage_overview,
            start_scan,
            cancel_scan,
            clean_items,
            preview_cleanup_cmd,
            run_app_uninstaller,
            reveal_in_file_manager,
            open_media_externally,
            open_full_disk_access_settings,
            get_audit_history,
            read_image_preview,
            read_app_icon,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
