<script setup lang="ts">
import { onMounted, onUnmounted } from "vue";
import { RefreshCw, ScanSearch, Square, ShieldCheck } from "lucide-vue-next";
import Sidebar from "./components/Sidebar.vue";
import ActionBar from "./components/ActionBar.vue";
import ConfirmModal from "./components/ConfirmModal.vue";
import CleanResultModal from "./components/CleanResultModal.vue";
import AboutModal from "./components/AboutModal.vue";
import OverviewView from "./views/OverviewView.vue";
import SmartCleanView from "./views/SmartCleanView.vue";
import FilesView from "./views/FilesView.vue";
import MediaView from "./views/MediaView.vue";
import DevView from "./views/DevView.vue";
import AppsView from "./views/AppsView.vue";
import { formatBytes, formatDuration } from "./lib/format";
import { useI18n } from "./lib/i18n";
import { useKuras, type NavView } from "./stores/kuras";

const { state, loadOverview, runScan, stopScan, setView, scopeForView, hasScannedView } = useKuras();
const { t, locale } = useI18n();

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") {
    state.confirmOpen = false;
    state.cleanResult = null;
    state.aboutOpen = false;
    return;
  }
  if (!(e.metaKey || e.ctrlKey)) return;
  const views: NavView[] = ["overview", "smart_clean", "files", "media", "dev", "apps"];
  const idx = Number(e.key) - 1;
  if (idx >= 0 && idx < views.length) {
    e.preventDefault();
    setView(views[idx]);
  }
}

onMounted(() => {
  loadOverview();
  window.addEventListener("keydown", onKeydown);
});

onUnmounted(() => {
  window.removeEventListener("keydown", onKeydown);
});
</script>

<template>
  <div class="h-screen flex overflow-hidden bg-[var(--bg)] text-[var(--text)]">
    <Sidebar />

    <div class="flex-1 flex flex-col min-w-0 relative">
      <!-- Native Window Top Bar / Drag Region -->
      <header
        data-tauri-drag-region
        class="h-13 shrink-0 border-b border-[var(--border)] bg-[var(--bg)] px-7 flex items-center justify-between gap-4"
      >
        <div data-tauri-drag-region class="min-w-0 flex-1">
          <div v-if="state.scanning && state.progress" class="flex items-center gap-3">
            <div class="w-36 h-1.5 rounded-full bg-[var(--surface-active)] overflow-hidden shrink-0">
              <div
                class="h-full bg-[var(--accent)] transition-all duration-150"
                :style="{ width: `${Math.max(4, Math.round(state.progress.fraction * 100))}%` }"
              />
            </div>
            <span class="text-[12px] text-[var(--text-muted)] truncate tabular-nums">
              {{ state.progress.label }}
              <template v-if="state.progress.bytes_found > 0">
                · {{ formatBytes(state.progress.bytes_found) }}
              </template>
            </span>
          </div>
          <div v-else-if="state.report" class="text-[12px] text-[var(--text-muted)] tabular-nums">
            <template v-if="state.report.cancelled">{{ t("scanCancelled") }}</template>
            <template v-else>{{ t("scannedIn") }} {{ formatDuration(state.report.duration_ms, locale) }}</template>
            ·
            <span class="text-[var(--safe)] font-medium">
              {{
                formatBytes(
                  state.report.categories.reduce((s, c) => s + c.safe_bytes, 0)
                )
              }}
              {{ t("safeToClean") }}
            </span>
          </div>
          <div v-else class="text-[12px] text-[var(--text-muted)] flex items-center gap-1.5">
            <ShieldCheck class="w-3.5 h-3.5 text-[var(--accent)]" />
            <span>{{ t("readyHint") }}</span>
          </div>
        </div>

        <div v-if="state.activeView !== 'overview' && (hasScannedView(state.activeView) || state.scanning)" class="flex items-center gap-2 shrink-0">
          <button
            v-if="state.scanning"
            type="button"
            @click="stopScan"
            class="inline-flex items-center gap-1.5 px-3 py-1 rounded-md border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] text-[12px] font-medium text-[var(--text)] cursor-pointer"
          >
            <Square class="w-3 h-3" />
            {{ t("cancel") }}
          </button>
          <template v-else>
            <button
              type="button"
              @click="runScan(scopeForView(state.activeView))"
              class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-[12px] font-medium cursor-pointer transition-colors"
            >
              <RefreshCw class="w-3.5 h-3.5" />
              {{ t("scanSection") }}
            </button>
            <button
              type="button"
              @click="runScan('all')"
              class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] text-[12px] font-medium text-[var(--text)] cursor-pointer"
            >
              {{ t("scanDisk") }}
            </button>
          </template>
        </div>
      </header>

      <!-- Error banner -->
      <div
        v-if="state.errorMsg"
        class="px-7 py-2 bg-[var(--danger-soft)] text-[var(--danger)] text-[12px] border-b border-[var(--border)] flex items-center justify-between"
      >
        <span>{{ state.errorMsg }}</span>
        <button type="button" @click="state.errorMsg = null" class="underline cursor-pointer">
          Tutup
        </button>
      </div>

      <!-- Main Scrollable Content -->
      <main class="flex-1 overflow-y-auto px-7 py-6">
        <div
          v-if="!hasScannedView(state.activeView) && !state.scanning && state.activeView !== 'overview'"
          class="rounded-xl border border-[var(--border)] bg-[var(--surface-elevated)] p-12 text-center space-y-3"
        >
          <p class="text-[13px] text-[var(--text-muted)]">
            {{ t("noScanYet") }}
          </p>
          <div class="flex items-center justify-center gap-2.5">
            <button
              type="button"
              @click="runScan(scopeForView(state.activeView))"
              class="inline-flex items-center gap-1.5 px-4 py-2 rounded-lg bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-[12px] font-medium cursor-pointer"
            >
              <ScanSearch class="w-4 h-4" />
              {{ t("scanSection") }}
            </button>
            <button
              type="button"
              @click="runScan('all')"
              class="inline-flex items-center gap-1.5 px-4 py-2 rounded-lg border border-[var(--border-strong)] bg-[var(--bg)] hover:bg-[var(--surface-hover)] text-[var(--text)] text-[12px] font-medium cursor-pointer"
            >
              {{ t("scanDisk") }}
            </button>
          </div>
        </div>

        <OverviewView v-else-if="state.activeView === 'overview'" />
        <SmartCleanView v-else-if="state.activeView === 'smart_clean'" />
        <FilesView v-else-if="state.activeView === 'files'" />
        <MediaView v-else-if="state.activeView === 'media'" />
        <DevView v-else-if="state.activeView === 'dev'" />
        <AppsView v-else-if="state.activeView === 'apps'" />
      </main>

      <ActionBar />

      <!-- Restrained Toast Notifications -->
      <div
        v-if="state.toasts.length > 0"
        class="fixed top-14 right-5 z-40 space-y-2 pointer-events-none"
      >
        <div
          v-for="t in state.toasts"
          :key="t.id"
          class="px-3.5 py-2 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] shadow-md flex items-center gap-2 text-[12px] text-[var(--text)]"
        >
          <span
            class="w-2 h-2 rounded-full shrink-0"
            :class="{
              'bg-[var(--safe)]': t.kind === 'success',
              'bg-[var(--review)]': t.kind === 'warning',
              'bg-[var(--danger)]': t.kind === 'error',
              'bg-[var(--accent)]': t.kind === 'info',
            }"
          />
          <span>{{ t.title }}</span>
        </div>
      </div>
    </div>

    <ConfirmModal />
    <CleanResultModal />
    <AboutModal />
  </div>
</template>
