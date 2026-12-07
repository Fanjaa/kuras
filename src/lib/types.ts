export type Safety = "safe" | "review_required" | "protected";
export type OsKind = "mac_os" | "windows" | "linux";
export type Group = "system" | "files" | "dev" | "apps";
export type ScanScope = "all" | "system" | "files" | "dev" | "apps";

export type CategoryId =
  | "browser_cache"
  | "app_cache"
  | "logs"
  | "trash"
  | "updater_leftovers"
  | "temp_files"
  | "windows_update"
  | "old_installers"
  | "old_downloads"
  | "large_files"
  | "media_files"
  | "music_creation"
  | "package_caches"
  | "xcode_data"
  | "dev_artifacts"
  | "docker"
  | "apps";

export type CommandAction =
  | { kind: "docker_builder_prune" }
  | { kind: "docker_image_prune" }
  | { kind: "docker_remove_image"; target: string }
  | { kind: "docker_remove_container"; target: string }
  | { kind: "pnpm_store_prune" }
  | { kind: "empty_recycle_bin" };

export type ItemKind =
  | { type: "path" }
  | { type: "command"; action: CommandAction };

export interface ProjectInfo {
  project_name: string;
  project_path: string;
  artifact: string;
  ecosystem: string;
  last_activity: number | null;
  age_days: number | null;
  active: boolean;
}

export interface Item {
  id: string;
  category: CategoryId;
  name: string;
  path: string;
  size: number;
  modified: number | null;
  safety: Safety;
  reason: string;
  kind: ItemKind;
  permanent_only: boolean;
  project?: ProjectInfo;
}

export interface Category {
  id: CategoryId;
  group: Group;
  title: string;
  description: string;
  items: Item[];
  total_bytes: number;
  safe_bytes: number;
}

export interface DiskInfo {
  mount_point: string;
  total_bytes: number;
  available_bytes: number;
  used_bytes: number;
}

export interface VolumeInfo {
  name: string;
  role: string;
  used_bytes: number;
  explanation: string;
}

export interface SwapInfo {
  total_bytes: number;
  used_bytes: number;
}

export interface Explainer {
  title: string;
  body: string;
}

export interface FolderUsage {
  name: string;
  path: string;
  bytes: number;
}

export interface StorageOverview {
  os: OsKind;
  os_version: string;
  disk: DiskInfo;
  volumes: VolumeInfo[];
  swap: SwapInfo | null;
  uptime_secs: number | null;
  snapshots: string[];
  explainers: Explainer[];
}

export interface DockerUsageRow {
  kind: string;
  total_count: number;
  active: number;
  size_bytes: number;
  reclaimable_bytes: number;
  protected: boolean;
}

export interface DockerImageEntry {
  id: string;
  repository: string;
  tag: string;
  size_bytes: number;
  created_since: string;
  in_use: boolean;
  item_id: string | null;
}

export interface DockerContainerEntry {
  id: string;
  name: string;
  image: string;
  status: string;
  running: boolean;
  size_bytes: number;
  item_id: string | null;
}

export interface DockerVolumeEntry {
  name: string;
  driver: string;
}

export interface DockerInfo {
  cli_found: boolean;
  daemon_running: boolean;
  message: string | null;
  rows: DockerUsageRow[];
  images: DockerImageEntry[];
  containers: DockerContainerEntry[];
  volumes: DockerVolumeEntry[];
  disk_image_path: string | null;
  disk_image_allocated: number | null;
  disk_image_apparent: number | null;
}

export interface AppEntry {
  id: string;
  name: string;
  bundle_id: string | null;
  version: string | null;
  app: Item | null;
  leftovers: Item[];
  total_bytes: number;
  orphaned: boolean;
  has_uninstaller?: boolean;
}

export type Severity = "info" | "suggestion" | "important";

export type RecommendationAction =
  | { type: "advice" }
  | { type: "review_category"; category: CategoryId }
  | { type: "select_safe"; category: CategoryId };

export interface Recommendation {
  id: string;
  severity: Severity;
  title: string;
  body: string;
  bytes: number | null;
  action: RecommendationAction;
}

export interface ScanReport {
  started_at: number;
  duration_ms: number;
  cancelled: boolean;
  os: OsKind;
  home: string;
  storage: StorageOverview;
  categories: Category[];
  apps: AppEntry[];
  docker: DockerInfo | null;
  home_breakdown: FolderUsage[];
  recommendations: Recommendation[];
  warnings: string[];
}

export interface ScanProgress {
  phase: string;
  label: string;
  fraction: number;
  items_found: number;
  bytes_found: number;
  current_path: string | null;
}

export type CleanMode = "trash" | "permanent";

export interface CleanRequest {
  item_ids: string[];
  mode: CleanMode;
  dry_run: boolean;
  allow_permanent: boolean;
}

export interface ItemCleanResult {
  id: string;
  name: string;
  path: string;
  bytes: number;
  success: boolean;
  action: string;
  error: string | null;
}

export interface CleanReport {
  dry_run: boolean;
  mode: CleanMode;
  items_cleaned: number;
  items_failed: number;
  bytes_freed: number;
  disk_free_before: number;
  disk_free_after: number;
  results: ItemCleanResult[];
}

export type PreviewStatus = "ready" | "changed_since_scan" | "missing" | "blocked";

export interface PreviewItem {
  id: string;
  category: CategoryId;
  name: string;
  path: string;
  bytes: number;
  safety: Safety;
  permanent_only: boolean;
  status: PreviewStatus;
  reason: string | null;
}

export interface CleanupPreviewReport {
  mode: CleanMode;
  total_items: number;
  ready_count: number;
  safe_count: number;
  review_count: number;
  changed_count: number;
  blocked_count: number;
  missing_count: number;
  total_bytes: number;
  ready_bytes: number;
  items: PreviewItem[];
}
