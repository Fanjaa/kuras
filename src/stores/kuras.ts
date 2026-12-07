import { computed, reactive } from "vue";
import {
  cancelScan,
  cleanItems,
  getStorageOverview,
  onScanProgress,
  openFullDiskAccessSettings,
  previewCleanup,
  revealInFileManager,
  startScan,
} from "../lib/ipc";
import { formatBytes } from "../lib/format";
import type {
  Category,
  CategoryId,
  CleanMode,
  CleanReport,
  CleanupPreviewReport,
  Item,
  Recommendation,
  ScanProgress,
  ScanReport,
  ScanScope,
  StorageOverview,
} from "../lib/types";

export type NavView = "overview" | "smart_clean" | "files" | "media" | "dev" | "apps";
export type ThemePref = "auto" | "dark" | "light";
export type LocalePref = "auto" | "id" | "en";
export type ScanStatus = "idle" | "scanning" | "completed" | "cancelled" | "error";

export interface ToastMessage {
  id: number;
  kind: "info" | "success" | "warning" | "error";
  title: string;
}

interface State {
  activeView: NavView;
  categoryFilter: CategoryId | null;
  theme: ThemePref;
  systemIsDark: boolean;
  locale: LocalePref;
  overview: StorageOverview | null;
  report: ScanReport | null;
  scanning: boolean;
  scanStatus: ScanStatus;
  scanElapsedMs: number;
  scannedScopes: Set<ScanScope>;
  progress: ScanProgress | null;
  selectedVolume: string;
  selectedIds: Set<string>;
  cleanMode: CleanMode;
  cleaning: boolean;
  cleanResult: CleanReport | null;
  cleanupPreview: CleanupPreviewReport | null;
  previewLoading: boolean;
  confirmOpen: boolean;
  aboutOpen: boolean;
  errorMsg: string | null;
  toasts: ToastMessage[];
}

const savedTheme = (typeof localStorage !== "undefined" && localStorage.getItem("kuras-theme")) as ThemePref | null;
const savedLocale = (typeof localStorage !== "undefined" && localStorage.getItem("kuras-locale")) as LocalePref | null;
const mediaQuery =
  typeof window !== "undefined" && window.matchMedia
    ? window.matchMedia("(prefers-color-scheme: dark)")
    : null;

const state = reactive<State>({
  activeView: "overview",
  categoryFilter: null,
  theme: savedTheme === "light" || savedTheme === "dark" ? savedTheme : "auto",
  systemIsDark: mediaQuery ? mediaQuery.matches : true,
  locale: savedLocale === "id" || savedLocale === "en" ? savedLocale : "auto",
  overview: null,
  report: null,
  scanning: false,
  scanStatus: "idle",
  scanElapsedMs: 0,
  scannedScopes: new Set<ScanScope>(),
  progress: null,
  selectedVolume: "Data",
  selectedIds: new Set<string>(),
  cleanMode: "trash",
  cleaning: false,
  cleanResult: null,
  cleanupPreview: null,
  previewLoading: false,
  confirmOpen: false,
  aboutOpen: false,
  errorMsg: null,
  toasts: [],
});

let nextToastId = 1;
let elapsedTimer: ReturnType<typeof setInterval> | null = null;

const resolvedTheme = computed<"dark" | "light">(() => {
  if (state.theme === "dark" || state.theme === "light") return state.theme;
  return state.systemIsDark ? "dark" : "light";
});

function applyTheme(t: ThemePref) {
  state.theme = t;
  const active = t === "auto" ? (state.systemIsDark ? "dark" : "light") : t;
  if (typeof document !== "undefined") {
    document.documentElement.classList.remove("theme-dark", "theme-light");
    document.documentElement.classList.add(active === "light" ? "theme-light" : "theme-dark");
  }
  if (typeof localStorage !== "undefined") {
    localStorage.setItem("kuras-theme", t);
  }
}

if (mediaQuery) {
  mediaQuery.addEventListener("change", (e) => {
    state.systemIsDark = e.matches;
    if (state.theme === "auto") applyTheme("auto");
  });
}

applyTheme(state.theme);

function toggleTheme() {
  const order: ThemePref[] = ["auto", "dark", "light"];
  const next = order[(order.indexOf(state.theme) + 1) % order.length];
  applyTheme(next);
}

const resolvedLocale = computed<"id" | "en">(() => {
  if (state.locale === "id" || state.locale === "en") return state.locale;
  const sys = typeof navigator !== "undefined" ? navigator.language.toLowerCase() : "en";
  return sys.startsWith("id") ? "id" : "en";
});

function cycleLocale() {
  const order: LocalePref[] = ["auto", "id", "en"];
  const next = order[(order.indexOf(state.locale) + 1) % order.length];
  state.locale = next;
  if (typeof localStorage !== "undefined") {
    localStorage.setItem("kuras-locale", next);
  }
}

function pushToast(kind: ToastMessage["kind"], title: string) {
  const id = nextToastId++;
  state.toasts.push({ id, kind, title });
  setTimeout(() => {
    const idx = state.toasts.findIndex((t) => t.id === id);
    if (idx !== -1) state.toasts.splice(idx, 1);
  }, 3800);
}

const itemMap = computed(() => {
  const map = new Map<string, Item>();
  if (!state.report) return map;
  for (const c of state.report.categories) {
    for (const item of c.items) {
      map.set(item.id, item);
    }
  }
  for (const app of state.report.apps) {
    if (app.app) map.set(app.app.id, app.app);
    for (const l of app.leftovers) map.set(l.id, l);
  }
  return map;
});

const selectedStats = computed(() => {
  let count = 0;
  let bytes = 0;
  let hasPermanentOnly = false;
  let hasReview = false;
  for (const id of state.selectedIds) {
    const item = itemMap.value.get(id);
    if (!item) continue;
    count++;
    bytes += item.size;
    if (item.permanent_only) hasPermanentOnly = true;
    if (item.safety === "review_required") hasReview = true;
  }
  return { count, bytes, hasPermanentOnly, hasReview };
});

async function loadOverview() {
  try {
    state.overview = await getStorageOverview();
    const dataVol = state.overview.volumes.find((v) => v.role === "Data");
    if (dataVol) state.selectedVolume = dataVol.name;
  } catch (e) {
    state.errorMsg = String(e);
  }
}

function scopeForView(view: NavView): ScanScope {
  switch (view) {
    case "smart_clean":
      return "system";
    case "files":
    case "media":
      return "files";
    case "dev":
      return "dev";
    case "apps":
      return "apps";
    default:
      return "all";
  }
}

function hasScannedView(view: NavView): boolean {
  if (view === "overview") return !!state.report;
  const sc = scopeForView(view);
  return state.scannedScopes.has("all") || state.scannedScopes.has(sc);
}

async function runScan(scope: ScanScope = "all") {
  if (state.scanning) return;
  state.scanning = true;
  state.scanStatus = "scanning";
  state.errorMsg = null;
  state.cleanResult = null;
  state.scanElapsedMs = 0;
  state.progress = {
    phase: "init",
    label: "Memulai pemindaian...",
    fraction: 0.02,
    items_found: 0,
    bytes_found: 0,
    current_path: null,
  };

  const t0 = Date.now();
  elapsedTimer = setInterval(() => {
    state.scanElapsedMs = Date.now() - t0;
  }, 200);

  const unlisten = await onScanProgress((p) => {
    state.progress = p;
  });

  try {
    const rep = await startScan(scope);
    if (scope === "all") {
      state.selectedIds.clear();
      state.scannedScopes = new Set<ScanScope>(["all", "system", "files", "dev", "apps"]);
    } else {
      state.scannedScopes.add(scope);
    }
    state.report = rep;
    state.overview = rep.storage;
    if (rep.cancelled) {
      state.scanStatus = "cancelled";
      pushToast("warning", "Pemindaian dibatalkan, hasil parsial ditampilkan");
    } else {
      state.scanStatus = "completed";
      const safeBytes = rep.categories.reduce((s, c) => s + c.safe_bytes, 0);
      pushToast("success", `Scan selesai · ${formatBytes(safeBytes)} aman dibersihkan`);
    }
  } catch (e) {
    state.scanStatus = "error";
    state.errorMsg = String(e);
    pushToast("error", "Pemindaian gagal");
  } finally {
    if (elapsedTimer) {
      clearInterval(elapsedTimer);
      elapsedTimer = null;
    }
    unlisten();
    state.scanning = false;
    state.progress = null;
  }
}

async function stopScan() {
  if (!state.scanning) return;
  await cancelScan();
}

function setView(view: NavView, filter: CategoryId | null = null) {
  state.activeView = view;
  state.categoryFilter = filter;
}

function viewForCategory(cat: CategoryId): NavView {
  switch (cat) {
    case "browser_cache":
    case "app_cache":
    case "logs":
    case "trash":
    case "updater_leftovers":
    case "temp_files":
    case "windows_update":
      return "smart_clean";
    case "old_installers":
    case "old_downloads":
    case "large_files":
    case "music_creation":
      return "files";
    case "media_files":
      return "media";
    case "package_caches":
    case "xcode_data":
    case "dev_artifacts":
    case "docker":
      return "dev";
    case "apps":
      return "apps";
  }
}

function toggleItem(id: string) {
  if (state.selectedIds.has(id)) {
    state.selectedIds.delete(id);
  } else {
    state.selectedIds.add(id);
  }
}

function toggleCategory(cat: Category) {
  toggleGroupSafe(cat.items);
}

function toggleGroupSafe(items: Item[]) {
  const safeItems = items.filter((i) => i.safety === "safe");
  const allSafeSelected = safeItems.length > 0 && safeItems.every((i) => state.selectedIds.has(i.id));
  const anySelected = items.some((i) => state.selectedIds.has(i.id));
  if (allSafeSelected || (safeItems.length === 0 && anySelected)) {
    for (const i of items) state.selectedIds.delete(i.id);
  } else {
    for (const i of safeItems) state.selectedIds.add(i.id);
  }
}

function selectAllSafe(catId?: CategoryId) {
  if (!state.report) return;
  let added = 0;
  for (const c of state.report.categories) {
    if (catId && c.id !== catId) continue;
    for (const i of c.items) {
      if (i.safety === "safe" && !state.selectedIds.has(i.id)) {
        state.selectedIds.add(i.id);
        added++;
      }
    }
  }
  if (added > 0) {
    pushToast("info", `${added} item Safe dipilih`);
  }
}

function selectSafeItems(items: Item[]) {
  let added = 0;
  for (const i of items) {
    if (i.safety === "safe" && !state.selectedIds.has(i.id)) {
      state.selectedIds.add(i.id);
      added++;
    }
  }
  if (added > 0) {
    pushToast("info", `${added} item Safe dipilih`);
  }
}

function clearSelection() {
  state.selectedIds.clear();
}

function applyRecommendation(rec: Recommendation) {
  if (rec.action.type === "review_category") {
    setView(viewForCategory(rec.action.category), rec.action.category);
  } else if (rec.action.type === "select_safe") {
    selectAllSafe(rec.action.category);
    setView(viewForCategory(rec.action.category), rec.action.category);
  }
}

async function previewClean() {
  if (selectedStats.value.count === 0 || state.cleaning) return;
  state.cleaning = true;
  state.errorMsg = null;
  try {
    state.cleanResult = await cleanItems({
      item_ids: Array.from(state.selectedIds),
      mode: state.cleanMode,
      dry_run: true,
      allow_permanent: false,
    });
  } catch (e) {
    state.errorMsg = String(e);
    pushToast("error", "Gagal membuat preview");
  } finally {
    state.cleaning = false;
  }
}

async function openCleanupPreview() {
  if (state.selectedIds.size === 0) return;
  state.confirmOpen = true;
  state.previewLoading = true;
  state.cleanupPreview = null;
  try {
    state.cleanupPreview = await previewCleanup({
      item_ids: Array.from(state.selectedIds),
      mode: state.cleanMode,
      dry_run: true,
      allow_permanent: false,
    });
  } catch (e) {
    state.errorMsg = String(e);
  } finally {
    state.previewLoading = false;
  }
}

async function executeClean(allowPermanent: boolean) {
  if (selectedStats.value.count === 0 || state.cleaning) return;
  state.cleaning = true;
  state.errorMsg = null;
  try {
    const res = await cleanItems({
      item_ids: Array.from(state.selectedIds),
      mode: state.cleanMode,
      dry_run: false,
      allow_permanent: allowPermanent,
    });
    state.cleanResult = res;
    state.confirmOpen = false;

    const cleanedIds = new Set(res.results.filter((r) => r.success).map((r) => r.id));
    for (const id of cleanedIds) {
      state.selectedIds.delete(id);
    }
    if (state.report && cleanedIds.size > 0) {
      for (const c of state.report.categories) {
        c.items = c.items.filter((i) => !cleanedIds.has(i.id));
        c.total_bytes = c.items.reduce((s, i) => s + i.size, 0);
        c.safe_bytes = c.items.filter((i) => i.safety === "safe").reduce((s, i) => s + i.size, 0);
      }
      for (const a of state.report.apps) {
        if (a.app && cleanedIds.has(a.app.id)) a.app = null;
        a.leftovers = a.leftovers.filter((l) => !cleanedIds.has(l.id));
        a.total_bytes = (a.app ? a.app.size : 0) + a.leftovers.reduce((s, l) => s + l.size, 0);
      }
      state.report.apps = state.report.apps.filter((a) => a.app || a.leftovers.length > 0);
    }
    pushToast(
      res.items_failed > 0 ? "warning" : "success",
      `${res.items_cleaned} item dibersihkan (${formatBytes(res.bytes_freed)})`
    );
    await loadOverview();
  } catch (e) {
    state.errorMsg = String(e);
    pushToast("error", "Pembersihan gagal");
  } finally {
    state.cleaning = false;
  }
}

async function reveal(path: string) {
  try {
    await revealInFileManager(path);
  } catch (e) {
    state.errorMsg = String(e);
  }
}

async function openFullDiskAccess() {
  try {
    await openFullDiskAccessSettings();
  } catch (e) {
    state.errorMsg = String(e);
  }
}

export function useKuras() {
  return {
    state,
    itemMap,
    selectedStats,
    resolvedTheme,
    resolvedLocale,
    toggleTheme,
    cycleLocale,
    pushToast,
    loadOverview,
    scopeForView,
    hasScannedView,
    runScan,
    stopScan,
    setView,
    viewForCategory,
    toggleItem,
    toggleCategory,
    toggleGroupSafe,
    selectAllSafe,
    selectSafeItems,
    clearSelection,
    applyRecommendation,
    openCleanupPreview,
    previewClean,
    executeClean,
    reveal,
    openFullDiskAccess,
  };
}
