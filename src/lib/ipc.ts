import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  CleanReport,
  CleanRequest,
  CleanupPreviewReport,
  ScanProgress,
  ScanReport,
  ScanScope,
  StorageOverview,
} from "./types";

export function getStorageOverview(): Promise<StorageOverview> {
  return invoke<StorageOverview>("get_storage_overview");
}

export function startScan(scope: ScanScope = "all"): Promise<ScanReport> {
  return invoke<ScanReport>("start_scan", { scope });
}

export function cancelScan(): Promise<void> {
  return invoke<void>("cancel_scan");
}

export function cleanItems(req: CleanRequest): Promise<CleanReport> {
  return invoke<CleanReport>("clean_items", { req });
}

export function previewCleanup(req: CleanRequest): Promise<CleanupPreviewReport> {
  return invoke<CleanupPreviewReport>("preview_cleanup_cmd", { req });
}

export function revealInFileManager(path: string): Promise<void> {
  return invoke<void>("reveal_in_file_manager", { path });
}

export function openFullDiskAccessSettings(): Promise<void> {
  return invoke<void>("open_full_disk_access_settings");
}

export function readImagePreview(path: string, full = false): Promise<string> {
  return invoke<string>("read_image_preview", { path, full });
}

export function readAppIcon(appPath: string): Promise<string> {
  return invoke<string>("read_app_icon", { appPath });
}

export function runAppUninstaller(appId: string): Promise<void> {
  return invoke<void>("run_app_uninstaller", { appId });
}

export function openMediaExternally(path: string): Promise<void> {
  return invoke<void>("open_media_externally", { path });
}

export function onScanProgress(
  handler: (progress: ScanProgress) => void
): Promise<UnlistenFn> {
  return listen<ScanProgress>("scan://progress", (event) => {
    handler(event.payload);
  });
}
