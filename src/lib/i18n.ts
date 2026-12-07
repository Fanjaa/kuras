import { computed } from "vue";
import { formatBytes } from "./format";
import type { Category, Item, Recommendation, VolumeInfo } from "./types";
import { useKuras } from "../stores/kuras";

const messages = {
  id: {
    // Nav
    navOverview: "Overview",
    navSmartClean: "Smart Clean",
    navFiles: "Documents & Files",
    navMedia: "Media",
    navDev: "Developer",
    navApps: "Apps",
    available: "Tersedia",
    heroFreeSuffix: "tersedia",
    quietPreScanHint: "Pindai untuk melihat apa yang aman dibersihkan.",
    notesHeading: "Catatan",
    fdaWarningShort: "Full Disk Access belum aktif: beberapa folder sistem seperti Safari tidak dapat dipindai.",
    segSystemLocked: "Sistem · terkunci",
    usedPct: "terpakai",
    aboutKuras: "Tentang Kuras",

    // Topbar & Scan
    readyHint: "Siap memindai. Tidak ada file yang dihapus tanpa izin Anda.",
    scanCancelled: "Pemindaian dibatalkan (hasil parsial)",
    scannedIn: "Dipindai dalam",
    safeToClean: "aman dibersihkan",
    scanDisk: "Scan Semua",
    scanSection: "Scan Bagian Ini",
    rescan: "Scan Ulang Semua",
    cancel: "Batal",
    cancelScan: "Stop Scan",
    scanning: "Memindai...",
    found: "ditemukan",
    noScanYet: "Bagian ini belum dipindai.",
    firstScanHint: "Klik Scan Semua di kanan atas untuk mencari cache, file sementara, dan file besar yang bisa dibersihkan.",

    // Overview
    used: "Terpakai",
    total: "Total",
    from: "dari",
    mainStorage: "Penyimpanan Utama",
    storageHintReport: "Arahkan kursor untuk detail, klik segmen untuk membuka kategorinya",
    storageHintPre: "Arahkan kursor untuk detail volume. Jalankan Scan Semua untuk rincian kategori.",
    clickToOpen: "Klik untuk buka",
    recommendations: "Rekomendasi Pembersihan",
    checkAllSafe: "Centang Item Aman",
    safeReviewHelp: "Aman: cache yang dibuat ulang otomatis. Periksa: cek isinya sebelum menghapus.",
    check: "Centang",
    review: "Tinjau",
    system: "Sistem",
    uptime: "Uptime",
    swapVm: "Swap VM",
    apfs: "APFS",
    volumesUnit: "volume",
    diskGuide: "Penjelasan Ruang Disk",
    closeGuide: "Tutup Penjelasan",
    guideSystemDataTitle: "System Data",
    guideSystemDataBody: "Gabungan cache, log, swap, dan snapshot Time Machine. Rinciannya ada di Smart Clean.",
    guideSwapTitle: "Swap Memory (VM)",
    guideSwapBody: "Terpakai {swap} sejak restart terakhir ({uptime}). Otomatis kosong saat Mac di-restart, jangan dihapus manual.",
    guideDocsTitle: "Documents di Settings",
    guideDocsBody: "Menghitung isi Home di luar ~/Library, termasuk Downloads, Movies, proyek coding, dan folder dotfile.",
    guidePurgeableTitle: "Ruang Purgeable",
    guidePurgeableBody: "Cache sistem dan salinan iCloud yang otomatis dilepas macOS saat disk hampir penuh.",
    openFullDiskAccess: "Buka Full Disk Access",
    segDataApps: "Data & Aplikasi",
    segFree: "Kosong",
    segCacheSys: "Cache & Sistem",
    segApps: "Aplikasi",
    segOther: "Data Lainnya",
    modifiedLabel: "Diubah",
    activeProjectTag: "Proyek Aktif",
    oldProjectTag: "Proyek Lama",
    permOnlyTrash: "Hapus permanen (sudah di Trash)",
    revealIn: "Buka di",

    // Badges
    badgeSafe: "Aman",
    badgeReview: "Periksa",

    // Smart Clean
    smartCleanSub: "Cache browser, cache aplikasi, log, dan sisa updater yang aman dibersihkan.",
    uncheckAll: "Batal Pilih",
    clearSelection: "Reset Pilihan",
    selected: "Terpilih",
    selectedCountSuffix: "terpilih",
    cleanVerb: "Bersihkan",
    itemSingular: "Item",
    itemPlural: "Item",
    filterAll: "Semua",
    searchCachePlaceholder: "Filter cache atau log...",
    checkSafeInCat: "Centang yang Aman",
    nothingMatches: "Tidak ada item yang cocok.",

    // Files
    filesSub: "Periksa manual file besar, installer, dan download lama sebelum dihapus.",
    mediaSub: "Foto besar, screenshot lama, dan video/rekaman layar di luar library foto sistem.",
    mediaPhotos: "Foto Besar",
    mediaScreenshots: "Screenshot Lama",
    mediaVideos: "Video & Rekaman",
    noMediaMatch: "Tidak ada foto besar, screenshot lama, atau video yang cocok.",
    homeFolders: "Folder Utama di Home",
    clickToReveal: "klik untuk buka di",
    tabAll: "Semua",
    tabMedia: "Media & Rekaman",
    tabInstallers: "Installer",
    tabOldDownloads: "Download Lama",
    tabLargeFiles: "File Besar",
    tabMusic: "Music Creation",
    sortLargest: "Terbesar",
    sortNewest: "Terbaru",
    sortName: "Nama (A–Z)",
    searchFilePlaceholder: "Cari file...",
    noFilesMatch: "Tidak ada file besar, media, installer, atau download lama yang cocok.",
    previewUnavailable: "Preview gambar tidak tersedia untuk format/ukuran file ini.",
    openLocation: "Buka Lokasi",
    openDefaultApp: "Putar di App Bawaan",
    copyPath: "Salin Path",
    pathCopied: "Path disalin ke clipboard",
    enlargePreview: "Perbesar preview",
    thumbSizeLabel: "Ukuran thumbnail",
    sizeRatioHint: "Proporsi ukuran terhadap item terbesar di daftar ini",

    // Developer
    devSub: "Container, cache package manager, dan artefak proyek lintas bahasa.",
    dockerExplorer: "Docker Explorer",
    diskImage: "Disk image",
    max: "maks",
    images: "Images",
    unused: "tak terpakai",
    checkUnused: "Centang Tak Terpakai",
    inUse: "Dipakai",
    containers: "Containers",
    stopped: "berhenti",
    checkStopped: "Centang Berhenti",
    active: "Aktif",
    stoppedLabel: "Berhenti",
    localVolumes: "Local Volumes",
    locked: "Dikunci",
    inUseContainer: "Sedang dipakai container",
    runningContainer: "Container aktif berjalan",
    buildCache: "Build Cache",
    oldProjects: "Proyek Lama (≥ 30 hari)",
    oldProjectsSub: "Artefak proyek yang lama tidak disentuh, bisa di-install/build ulang kapan saja.",
    activeProjects: "Proyek Aktif (< 30 hari)",
    activeProjectsSub: "Baru saja diubah. Perlu diperiksa dan tidak pernah tercentang otomatis.",
    checkAll: "Centang Semua",

    // Apps
    appsSub: "Hapus aplikasi beserta file pendukungnya, atau bersihkan sisa aplikasi lama.",
    searchAppsPlaceholder: "Cari aplikasi...",
    tabInstalled: "Terpasang",
    tabOrphaned: "Sisa Uninstall",
    orphanSub: "Sisa dari aplikasi yang sudah dihapus",
    relatedFiles: "file terkait",
    checkLeftovers: "Centang Sisa",
    checkAppOnly: "Centang App",
    checkAppAndLeftovers: "Centang App & Sisa",
    runUninstaller: "Jalankan Uninstaller",
    uninstallerStarted: "Uninstaller dibuka. Scan ulang Apps setelah selesai untuk membersihkan sisa file.",
    noAppsMatch: "Tidak ada aplikasi atau sisa file yang cocok.",

    // ActionBar & Modals
    itemsSelected: "item dipilih",
    estFreed: "Estimasi ruang yang akan dibebaskan",
    moveToTrash: "Buang ke Trash",
    permanentDelete: "Hapus Permanen",
    simulate: "Pratinjau",
    simulateTitle: "Lihat item yang akan dihapus tanpa mengubah file",
    cleanSelected: "Bersihkan Pilihan",
    dryRunTitle: "Yang Akan Dihapus",
    willBeFreedSuffix: "akan dibebaskan",
    deleteNItemsBtn: "Hapus {n} Item",
    cmdWillRun: "Perintah yang akan dijalankan",
    previewActionTrash: "Buang ke Trash",
    previewActionPerm: "Hapus permanen",
    dockerStoppedContainer: "Container · berhenti",
    dockerUnusedImage: "Image · tak terpakai",
    dockerBuildCache: "Build cache · aman",
    dockerCmdAction: "Perintah Docker",
    confirmTrashTitle: "Pindahkan Item ke Trash?",
    confirmPermTitle: "Konfirmasi Hapus Permanen",
    confirmTrashBody: "akan dipindahkan ke Trash sehingga masih bisa dikembalikan jika perlu.",
    confirmPermBody: "akan dihapus secara permanen dan tidak bisa dikembalikan.",
    confirmReviewWarn: "Termasuk item berlabel Periksa (Downloads, file besar, aplikasi, atau proyek aktif).",
    confirmPermAck: "Saya sadar file ini akan dihapus permanen dan tidak bisa dikembalikan lewat Trash.",
    yesClean: "Ya, Bersihkan",
    deletePermanentlyBtn: "Hapus Permanen",
    reviewCleanupTitle: "Tinjau Pembersihan",
    previewValidating: "Memvalidasi item dengan filesystem...",
    previewChangedLabel: "Berubah sejak scan",
    previewBlockedLabel: "Tidak dapat diproses",
    previewTrashNote: "File dipindahkan ke Trash/Recycle Bin bawaan OS. Pemulihan bergantung pada dukungan filesystem dan kondisi Trash.",
    previewBackBtn: "Kembali Ubah Pilihan",
    permModeWarning: "Mode hapus permanen aktif. File tidak masuk Trash.",
    statusChanged: "Berubah",
    statusMissing: "Tidak ada",
    statusBlocked: "Diblokir",
    processing: "Memproses...",
    dryRunTitleUnused: "Hasil Simulasi (Belum Ada yang Dihapus)",
    cleanDoneTitle: "Pembersihan Selesai",
    succeeded: "berhasil",
    failed: "gagal",
    freeBefore: "Ruang Kosong Sebelum",
    freeAfter: "Ruang Kosong Sesudah",
    close: "Tutup",

    // About
    version: "Versi",
    aboutTagline: "Bersihkan ruang disk dengan aman dan terkendali.",
    developedBy: "Dikembangkan oleh",
    website: "Website",
    principle: "Prinsip",
  },
  en: {
    // Nav
    navOverview: "Overview",
    navSmartClean: "Smart Clean",
    navFiles: "Documents & Files",
    navMedia: "Media",
    navDev: "Developer",
    navApps: "Apps",
    available: "Available",
    heroFreeSuffix: "free",
    quietPreScanHint: "Scan to see what can be safely cleaned.",
    notesHeading: "Notes",
    fdaWarningShort: "Full Disk Access is not enabled: some system folders such as Safari cannot be scanned.",
    segSystemLocked: "System · locked",
    usedPct: "used",
    aboutKuras: "About Kuras",

    // Topbar & Scan
    readyHint: "Ready to scan. Nothing is deleted without your permission.",
    scanCancelled: "Scan cancelled (partial results)",
    scannedIn: "Scanned in",
    safeToClean: "safe to clean",
    scanDisk: "Scan All",
    scanSection: "Scan This Section",
    rescan: "Rescan All",
    cancel: "Cancel",
    cancelScan: "Stop Scan",
    scanning: "Scanning...",
    found: "found",
    noScanYet: "This section hasn't been scanned yet.",
    firstScanHint: "Click Scan All in the top-right to find safe caches, temporary files, and large items.",

    // Overview
    used: "Used",
    total: "Total",
    from: "of",
    mainStorage: "Main Storage",
    storageHintReport: "Hover for details, click a segment to open its category",
    storageHintPre: "Hover for volume details. Run Scan All for category breakdown.",
    clickToOpen: "Click to open",
    recommendations: "Recommendations",
    checkAllSafe: "Select Safe Only",
    safeReviewHelp: "Safe: auto-recreated caches. Review: check contents before deleting.",
    check: "Select",
    review: "Review",
    system: "System",
    uptime: "Uptime",
    swapVm: "Swap VM",
    apfs: "APFS",
    volumesUnit: "volumes",
    diskGuide: "Storage Guide",
    closeGuide: "Hide Guide",
    guideSystemDataTitle: "System Data",
    guideSystemDataBody: "Caches, logs, swap, and Time Machine snapshots grouped by macOS. Inspect them in Smart Clean.",
    guideSwapTitle: "Swap Memory (VM)",
    guideSwapBody: "Using {swap} since last restart ({uptime}). Cleared automatically on reboot; do not delete manually.",
    guideDocsTitle: "Documents in Settings",
    guideDocsBody: "Counts everything in Home outside ~/Library, including Downloads, Movies, dev projects, and dotfiles.",
    guidePurgeableTitle: "Purgeable Space",
    guidePurgeableBody: "System caches and iCloud copies that macOS frees automatically when storage runs low.",
    openFullDiskAccess: "Open Full Disk Access",
    segDataApps: "Data & Apps",
    segFree: "Free",
    segCacheSys: "Cache & System",
    segApps: "Apps",
    segOther: "Other Data",
    modifiedLabel: "Modified",
    activeProjectTag: "Active Project",
    oldProjectTag: "Old Project",
    permOnlyTrash: "Permanent delete (already in Trash)",
    revealIn: "Reveal in",

    // Badges
    badgeSafe: "Safe",
    badgeReview: "Review",

    // Smart Clean
    smartCleanSub: "Browser caches, app caches, logs, and updater leftovers safe to remove.",
    uncheckAll: "Clear",
    clearSelection: "Clear Selection",
    selected: "Selected",
    selectedCountSuffix: "selected",
    cleanVerb: "Clean",
    itemSingular: "Item",
    itemPlural: "Items",
    filterAll: "All",
    searchCachePlaceholder: "Filter caches or logs...",
    checkSafeInCat: "Select Safe",
    nothingMatches: "No matching items found.",

    // Files
    filesSub: "Manually review large files, installers, and old downloads before removing.",
    mediaSub: "Large photos, old screenshots, and videos/recordings outside your system photo library.",
    mediaPhotos: "Large Photos",
    mediaScreenshots: "Old Screenshots",
    mediaVideos: "Videos & Recordings",
    noMediaMatch: "No matching photos, old screenshots, or videos found.",
    homeFolders: "Top Home Folders",
    clickToReveal: "click to open in",
    tabAll: "All",
    tabMedia: "Media & Recordings",
    tabInstallers: "Installers",
    tabOldDownloads: "Old Downloads",
    tabLargeFiles: "Large Files",
    tabMusic: "Music Creation",
    sortLargest: "Largest",
    sortNewest: "Newest",
    sortName: "Name (A–Z)",
    searchFilePlaceholder: "Search files...",
    noFilesMatch: "No large files, media, installers, or old downloads match.",
    previewUnavailable: "Image preview is unavailable for this format or file size.",
    openLocation: "Reveal",
    openDefaultApp: "Open in Default App",
    copyPath: "Copy Path",
    pathCopied: "Path copied to clipboard",
    enlargePreview: "Enlarge preview",
    thumbSizeLabel: "Thumbnail size",
    sizeRatioHint: "Size relative to the largest item in this list",

    // Developer
    devSub: "Containers, package manager caches, and multi-language project artifacts.",
    dockerExplorer: "Docker Explorer",
    diskImage: "Disk image",
    max: "max",
    images: "Images",
    unused: "unused",
    checkUnused: "Select Unused",
    inUse: "In Use",
    containers: "Containers",
    stopped: "stopped",
    checkStopped: "Select Stopped",
    active: "Active",
    stoppedLabel: "Stopped",
    localVolumes: "Local Volumes",
    locked: "Locked",
    inUseContainer: "In use by a container",
    runningContainer: "Container is currently running",
    buildCache: "Build Cache",
    oldProjects: "Old Projects (≥ 30 days)",
    oldProjectsSub: "Inactive project artifacts, can be reinstalled or rebuilt anytime.",
    activeProjects: "Active Projects (< 30 days)",
    activeProjectsSub: "Recently modified. Requires review and never auto-selected.",
    checkAll: "Select All",

    // Apps
    appsSub: "Uninstall apps with their support files, or clean up leftover files.",
    searchAppsPlaceholder: "Search apps...",
    tabInstalled: "Installed",
    tabOrphaned: "Uninstall Leftovers",
    orphanSub: "Leftovers from uninstalled apps",
    relatedFiles: "related files",
    checkLeftovers: "Select Leftovers",
    checkAppOnly: "Select App",
    checkAppAndLeftovers: "Select App & Leftovers",
    runUninstaller: "Run Uninstaller",
    uninstallerStarted: "Uninstaller launched. Rescan Apps when finished to clean leftovers.",
    noAppsMatch: "No matching apps or leftovers found.",

    // ActionBar & Modals
    itemsSelected: "items selected",
    estFreed: "Estimated space to free",
    moveToTrash: "Move to Trash",
    permanentDelete: "Permanent Delete",
    simulate: "Preview",
    simulateTitle: "Preview what will be removed without changing files",
    cleanSelected: "Clean Selected",
    dryRunTitle: "What Will Be Removed",
    willBeFreedSuffix: "will be freed",
    deleteNItemsBtn: "Delete {n} Items",
    cmdWillRun: "Command that will run",
    previewActionTrash: "Move to Trash",
    previewActionPerm: "Permanent delete",
    dockerStoppedContainer: "Container · stopped",
    dockerUnusedImage: "Image · unused",
    dockerBuildCache: "Build cache · safe",
    dockerCmdAction: "Docker command",
    confirmTrashTitle: "Move Items to Trash?",
    confirmPermTitle: "Confirm Permanent Delete",
    confirmTrashBody: "will be moved to Trash so you can still restore them if needed.",
    confirmPermBody: "will be permanently deleted and cannot be undone.",
    confirmReviewWarn: "Includes Review items (Downloads, large files, apps, or active projects).",
    confirmPermAck: "I understand these files will be permanently deleted and cannot be restored through Trash.",
    yesClean: "Yes, Clean",
    deletePermanentlyBtn: "Delete Permanently",
    reviewCleanupTitle: "Review Cleanup",
    previewValidating: "Validating items against filesystem...",
    previewChangedLabel: "Changed since scan",
    previewBlockedLabel: "Cannot process",
    previewTrashNote: "Files will be moved to your native Trash/Recycle Bin. Recovery depends on filesystem support and Trash state.",
    previewBackBtn: "Back to Selection",
    permModeWarning: "Permanent delete active. Files bypass Trash.",
    statusChanged: "Changed",
    statusMissing: "Missing",
    statusBlocked: "Blocked",
    processing: "Cleaning...",
    dryRunTitleUnused: "Test Run Result (No Files Deleted)",
    cleanDoneTitle: "Cleanup Complete",
    succeeded: "succeeded",
    failed: "failed",
    freeBefore: "Free Space Before",
    freeAfter: "Free Space After",
    close: "Close",

    // About
    version: "Version",
    aboutTagline: "Clean disk space safely and transparently.",
    developedBy: "Developed by",
    website: "Website",
    principle: "Principle",
  },
} as const;

export type MessageKey = keyof typeof messages.id;

export function formatRecommendationText(
  rec: Recommendation,
  locale: "id" | "en"
): { title: string; body: string } {
  const size = rec.bytes ? formatBytes(rec.bytes) : "";
  if (locale === "id") {
    return { title: rec.title, body: rec.body };
  }
  switch (rec.id) {
    case "swap-restart":
      return {
        title: `Swap memory ${size} is high`,
        body: "Restart your device to clear VM swap. Never delete VM files manually.",
      };
    case "docker-prune":
      return {
        title: `${size} unused Docker images`,
        body: "Clear unused images. Running containers and database volumes remain protected.",
      };
    case "safe-caches":
      return {
        title: `${size} safe caches & artifacts ready to clean`,
        body: "Items marked Safe are recreated automatically by apps or the system.",
      };
    case "old-installers":
      return {
        title: `Old installers in Downloads (${size})`,
        body: "Review .dmg, .pkg, or .exe installers that are no longer needed.",
      };
    case "old-dev-projects":
      return {
        title: `Inactive project artifacts (${size})`,
        body: "node_modules, target, or vendor folders in untouched projects can be reinstalled anytime.",
      };
    case "orphaned-leftovers":
      return {
        title: `${size} leftovers from uninstalled apps`,
        body: "Support folders from apps no longer in Applications remain on disk.",
      };
    default:
      return { title: rec.title, body: rec.body };
  }
}

export function formatCategoryText(
  cat: Category,
  locale: "id" | "en"
): { title: string; description: string } {
  if (locale === "id") {
    return { title: cat.title, description: cat.description };
  }
  switch (cat.id) {
    case "browser_cache":
      return {
        title: "Browser Cache",
        description: "Cache & Code Cache folders only. Bookmarks, passwords, cookies, and sessions are untouched.",
      };
    case "app_cache":
      return {
        title: "Application Cache",
        description: "Temporary files recreated automatically by apps when needed.",
      };
    case "logs":
      return {
        title: "Logs & Crash Reports",
        description: "Old diagnostic logs not needed to run apps.",
      };
    case "trash":
      return {
        title: "Trash / Recycle Bin",
        description: "Files already in Trash still occupying disk space.",
      };
    case "updater_leftovers":
      return {
        title: "Updater Leftovers",
        description: "Already-installed update packages left behind on disk.",
      };
    case "temp_files":
      return {
        title: "Temporary Files",
        description: "OS and app temp files safe to clear when not in active use.",
      };
    case "windows_update":
      return {
        title: "Windows Update Cache",
        description: "Downloaded update packages already installed.",
      };
    case "package_caches":
      return {
        title: "Package Manager Caches",
        description: "Download caches for npm, pnpm, yarn, pip, Homebrew, cargo, and gradle.",
      };
    case "xcode_data":
      return {
        title: "Xcode Data",
        description: "DerivedData, simulator caches, device support symbols, and build archives.",
      };
    case "dev_artifacts":
      return {
        title: "Project Artifacts",
        description: "node_modules, target, dist, and similar folders that can be reinstalled or rebuilt.",
      };
    case "docker":
      return {
        title: "Docker",
        description: "Unused images, stopped containers, and build cache. Active containers & volumes stay locked.",
      };
    case "old_installers":
      return {
        title: "Old Installers",
        description: ".dmg, .pkg, .exe, .msi, and archive files in Downloads.",
      };
    case "old_downloads":
      return {
        title: "Old Downloads",
        description: "Files in Downloads untouched for at least 90 days.",
      };
    case "large_files":
      return {
        title: "Large Files",
        description: "Files above the size threshold. Review before removing.",
      };
    case "media_files":
      return {
        title: "Media & Recordings",
        description: "Large photos, old screenshots, and videos outside your system photo library.",
      };
    case "music_creation":
      return {
        title: "Music Creation",
        description: "GarageBand and Logic Pro sound libraries.",
      };
    case "apps":
      return {
        title: "Applications",
        description: "Installed apps and support files.",
      };
    default:
      return { title: cat.title, description: cat.description };
  }
}

function shortParentPath(fullPath: string, home: string): string {
  if (!fullPath) return "";
  const normHome = home.replace(/[\\/]+$/, "");
  let rel = fullPath;
  if (normHome && fullPath.startsWith(normHome)) {
    rel = `~${fullPath.slice(normHome.length)}`;
  }
  const parts = rel.split(/[/\\]/).filter(Boolean);
  if (parts.length <= 1) return rel;
  const parentParts = parts.slice(0, -1);
  if (parentParts.length <= 4) {
    return parentParts.join("/");
  }
  return `${parentParts[0]}/…/${parentParts.slice(-2).join("/")}`;
}

export function formatItemSubtext(
  item: Item,
  home: string,
  locale: "id" | "en"
): string {
  const parent = shortParentPath(item.path, home);

  if (item.category === "browser_cache") {
    const parts = item.path.split(/[/\\]/).filter(Boolean);
    const kind = parts[parts.length - 1] ?? "Cache";
    const profile = parts[parts.length - 2] ?? "";
    if (profile && profile !== kind) {
      return `${profile} · ${kind}`;
    }
    return parent ? `${parent} · ${kind}` : kind;
  }

  if (item.category === "dev_artifacts" && item.project) {
    const days = item.project.age_days;
    if (locale === "en") {
      const age = days !== null ? `${days}d untouched` : "unknown activity";
      return `${item.project.artifact} · ${age} · ${parent}`;
    }
    const age = days !== null ? `${days} hari tidak disentuh` : "aktivitas tidak terbaca";
    return `${item.project.artifact} · ${age} · ${parent}`;
  }

  if (item.category === "apps") {
    if (locale === "en") {
      return item.path.endsWith(".app")
        ? `Installed app · ${parent}`
        : `Support files · ${parent}`;
    }
    return item.path.endsWith(".app")
      ? `Aplikasi terpasang · ${parent}`
      : `File pendukung · ${parent}`;
  }

  if (item.category === "large_files" || item.category === "media_files" || item.category === "old_downloads" || item.category === "old_installers") {
    return parent || item.path;
  }

  if (locale === "en") {
    const cleanReason = item.reason.replace(/\s*\(\d+(?:\.\d+)?\s*[KMGT]?B\)/gi, "");
    if (item.category === "app_cache") return parent || "App cache recreated automatically";
    if (item.category === "logs") return parent || "Diagnostic log";
    if (item.category === "updater_leftovers") return parent || "Installed update leftover";
    if (item.category === "package_caches") return parent || "Package download cache";
    if (item.category === "xcode_data") return parent || cleanReason;
    return parent ? `${parent}` : cleanReason;
  }

  const stripped = item.reason.replace(/\s*\(\d+(?:\.\d+)?\s*[KMGT]?B\)/gi, "");
  return parent ? `${parent} · ${stripped}` : stripped;
}

export function formatVolumeExplanation(
  vol: VolumeInfo,
  locale: "id" | "en"
): string {
  if (locale === "id") return vol.explanation;
  switch (vol.role) {
    case "Data":
      return "Your apps, documents, caches, and settings.";
    case "VM":
      return "Swap memory & sleepimage. Cleared automatically on restart.";
    case "System":
      return "macOS itself (read-only & sealed by Apple).";
    case "Preboot":
      return "Boot files & kernel caches needed to start your Mac.";
    case "Recovery":
      return "macOS Recovery for repair & reinstall.";
    case "Update":
      return "macOS software update staging area.";
    default:
      return vol.explanation;
  }
}

export function useI18n() {
  const { state, resolvedLocale } = useKuras();
  const dict = computed(() => messages[resolvedLocale.value]);
  const t = (key: MessageKey) => dict.value[key];
  return { t, locale: resolvedLocale, preference: computed(() => state.locale) };
}
