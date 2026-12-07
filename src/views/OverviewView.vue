<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import {
  AlertCircle,
  ArrowRight,
  ChevronDown,
  ChevronRight,
  HardDrive,
  Info,
  RefreshCw,
  ScanSearch,
  ShieldAlert,
  Square,
  X,
} from "lucide-vue-next";
import StorageBar from "../components/StorageBar.vue";
import { formatBytes, formatBytesBinary, formatDuration, formatUptime } from "../lib/format";
import { useKuras } from "../stores/kuras";
import { formatRecommendationText, useI18n } from "../lib/i18n";

const {
  state,
  runScan,
  stopScan,
  applyRecommendation,
  selectAllSafe,
  setView,
  openFullDiskAccess,
} = useKuras();
const { t, locale } = useI18n();

const metricsExpanded = ref(false);
const guideOpen = ref(false);

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape" && guideOpen.value) {
    guideOpen.value = false;
  }
}

onMounted(() => window.addEventListener("keydown", onKeydown));
onUnmounted(() => window.removeEventListener("keydown", onKeydown));

const activeVolume = computed(() => {
  const vols = state.overview?.volumes ?? [];
  return (
    vols.find((v) => v.role === "System") ??
    vols.find((v) => v.role === "Data") ??
    vols[0] ??
    null
  );
});

const elapsedText = computed(() => formatDuration(state.scanElapsedMs, locale.value));

const topRecommendations = computed(() =>
  (state.report?.recommendations ?? []).slice(0, 4)
);
</script>

<template>
  <div class="space-y-6">
    <!-- Hero: Disk Selector + Prominent Scan Disk Action -->
    <section class="flex flex-wrap items-center justify-between gap-4 pb-5 border-b border-[var(--border)]">
      <div class="flex items-center gap-3.5 min-w-0">
        <div class="w-10 h-10 rounded-xl bg-[var(--surface-elevated)] border border-[var(--border)] flex items-center justify-center shrink-0">
          <HardDrive class="w-5 h-5 text-[var(--accent)] stroke-[1.75]" />
        </div>
        <div class="min-w-0">
          <div class="flex items-center gap-2">
            <h1 class="text-[18px] font-semibold tracking-tight text-[var(--text)] truncate">
              {{ activeVolume ? activeVolume.name : "Disk Utama" }}
            </h1>
            <span
              v-if="state.overview"
              class="text-[11px] font-mono px-1.5 py-0.5 rounded bg-[var(--surface-elevated)] border border-[var(--border)] text-[var(--text-muted)]"
            >
              {{ state.overview.disk.mount_point }}
            </span>
          </div>

          <div v-if="state.overview" class="flex flex-wrap items-center gap-x-3 gap-y-0.5 text-[12px] text-[var(--text-muted)] mt-0.5 tabular-nums">
            <span>
              {{ t("available") }} <strong class="font-semibold text-[var(--text)]">{{ formatBytes(state.overview.disk.available_bytes) }}</strong>
            </span>
            <span>·</span>
            <span>{{ t("used") }} {{ formatBytes(state.overview.disk.used_bytes) }}</span>
            <span>·</span>
            <span>{{ t("total") }} {{ formatBytes(state.overview.disk.total_bytes) }} ({{ formatBytesBinary(state.overview.disk.total_bytes) }})</span>
          </div>
        </div>
      </div>

      <!-- Primary Scan Action -->
      <div class="flex items-center gap-2.5 shrink-0">
        <template v-if="state.scanning">
          <div class="text-right mr-1 tabular-nums">
            <div class="text-[12px] font-medium text-[var(--text)]">
              {{ state.progress?.label || t("scanning") }}
            </div>
            <div class="text-[11px] text-[var(--text-muted)]">
              {{ elapsedText }}
              <template v-if="state.progress && state.progress.bytes_found > 0">
                · {{ formatBytes(state.progress.bytes_found) }} {{ t("found") }}
              </template>
            </div>
          </div>
          <button
            type="button"
            @click="stopScan"
            class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] text-[12px] font-medium text-[var(--text)] cursor-pointer transition-colors"
          >
            <Square class="w-3.5 h-3.5" />
            {{ t("cancelScan") }}
          </button>
        </template>

        <button
          v-else
          type="button"
          @click="runScan('all')"
          class="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-[13px] font-medium cursor-pointer transition-colors shadow-xs"
        >
          <RefreshCw v-if="state.report" class="w-4 h-4" />
          <ScanSearch v-else class="w-4 h-4" />
          {{ state.report ? t("rescan") : t("scanDisk") }}
        </button>
      </div>
    </section>

    <!-- Scanning progress strip -->
    <div v-if="state.scanning && state.progress" class="space-y-1.5">
      <div class="h-1.5 w-full rounded-full bg-[var(--surface-active)] overflow-hidden">
        <div
          class="h-full bg-[var(--accent)] transition-all duration-150"
          :style="{ width: `${Math.max(4, Math.round(state.progress.fraction * 100))}%` }"
        />
      </div>
    </div>

    <!-- Permission / Full Disk Access guidance if warnings exist -->
    <div
      v-if="state.report && state.report.warnings.length > 0"
      class="flex items-center justify-between gap-3 pl-3 py-1 border-l-2 border-[var(--review)] text-[12px]"
    >
      <div class="flex items-center gap-2 min-w-0">
        <ShieldAlert class="w-4 h-4 text-[var(--review)] shrink-0" />
        <span class="text-[var(--text-secondary)] truncate">{{ state.report.warnings[0] }}</span>
      </div>
      <button
        type="button"
        @click="openFullDiskAccess"
        class="text-[12px] font-medium text-[var(--accent)] hover:underline shrink-0 cursor-pointer"
      >
        {{ t("openFullDiskAccess") }}
      </button>
    </div>

    <!-- One-time welcome hint before first scan -->
    <p
      v-if="!state.report && !state.scanning"
      class="text-[12px] text-[var(--text-muted)]"
    >
      {{ t("firstScanHint") }}
    </p>

    <!-- Interactive Segmented Storage Bar -->
    <StorageBar @open-guide="guideOpen = true" />

    <!-- Concise Cleanup Recommendations (3-4 items, zero text walls) -->
    <section v-if="topRecommendations.length > 0" class="space-y-2">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2">
          <h2 class="text-[13px] font-semibold text-[var(--text)]">{{ t("recommendations") }}</h2>
          <span
            class="inline-flex items-center text-[var(--text-muted)]"
            :title="t('safeReviewHelp')"
          >
            <AlertCircle class="w-3.5 h-3.5" />
          </span>
        </div>
        <button
          v-if="state.report?.categories.some((c) => c.safe_bytes > 0)"
          type="button"
          @click="selectAllSafe(); setView('smart_clean')"
          class="px-2.5 py-1 rounded-md border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] text-[11.5px] font-medium text-[var(--text)] cursor-pointer transition-colors"
        >
          {{ t("checkAllSafe") }}
        </button>
      </div>

      <div class="divide-y divide-[var(--border)] border-y border-[var(--border)]">
        <div
          v-for="rec in topRecommendations"
          :key="rec.id"
          class="py-3 flex items-center justify-between gap-4 hover:bg-[var(--surface-hover)] px-2 -mx-2 rounded-lg transition-colors"
        >
          <div class="flex items-start gap-3 min-w-0">
            <span
              class="mt-1 inline-flex items-center gap-1.5 text-[11px] font-medium shrink-0 w-16"
              :class="rec.action.type === 'select_safe' ? 'text-[var(--safe)]' : 'text-[var(--review)]'"
            >
              <span
                class="w-1.5 h-1.5 rounded-full shrink-0"
                :class="rec.action.type === 'select_safe' ? 'bg-[var(--safe)]' : 'bg-[var(--review)]'"
              />
              {{ rec.action.type === "select_safe" ? t("badgeSafe") : t("badgeReview") }}
            </span>
            <div class="min-w-0">
              <div class="font-medium text-[var(--text)] leading-snug">
                {{ formatRecommendationText(rec, locale).title }}
              </div>
              <p class="text-[12px] text-[var(--text-muted)] mt-0.5 leading-snug">
                {{ formatRecommendationText(rec, locale).body }}
              </p>
            </div>
          </div>

          <div class="flex items-center gap-3 shrink-0">
            <span v-if="rec.bytes" class="tabular-nums font-medium text-[var(--text)] text-[12px]">
              {{ formatBytes(rec.bytes) }}
            </span>
            <button
              v-if="rec.action.type !== 'advice'"
              type="button"
              @click="applyRecommendation(rec)"
              class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] text-[11px] font-medium text-[var(--text)] cursor-pointer"
            >
              <span>{{ rec.action.type === "select_safe" ? t("check") : t("review") }}</span>
              <ArrowRight class="w-3 h-3" />
            </button>
          </div>
        </div>
      </div>
    </section>

    <!-- One-line System Metrics & Expandable APFS / Storage Guide Modal -->
    <section v-if="state.overview" class="space-y-2 pt-1">
      <div class="flex flex-wrap items-center justify-between gap-3 py-2.5 border-t border-[var(--border)] text-[12px]">
        <button
          type="button"
          @click="metricsExpanded = !metricsExpanded"
          class="flex flex-wrap items-center gap-x-4 gap-y-1 text-left cursor-pointer"
        >
          <span class="inline-flex items-center gap-1.5 font-medium text-[var(--text)]">
            <component :is="metricsExpanded ? ChevronDown : ChevronRight" class="w-3.5 h-3.5 text-[var(--text-muted)]" />
            {{ t("system") }}
          </span>
          <span class="text-[var(--text-muted)] tabular-nums">
            {{ t("uptime") }} <strong class="text-[var(--text)] font-medium">{{ formatUptime(state.overview.uptime_secs, locale) }}</strong>
          </span>
          <span v-if="state.overview.swap" class="text-[var(--text-muted)] tabular-nums">
            {{ t("swapVm") }} <strong class="text-[var(--text)] font-medium">{{ formatBytes(state.overview.swap.used_bytes) }}</strong>
          </span>
          <span v-if="state.overview.volumes.length > 0" class="text-[var(--text-muted)] tabular-nums">
            {{ t("apfs") }} <strong class="text-[var(--text)] font-medium">{{ state.overview.volumes.length }} {{ t("volumesUnit") }}</strong>
          </span>
        </button>

        <button
          type="button"
          @click="guideOpen = true"
          class="inline-flex items-center gap-1 text-[11px] font-medium text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer"
        >
          <Info class="w-3.5 h-3.5" />
          {{ t("diskGuide") }}
        </button>
      </div>

      <!-- Expandable APFS Volumes -->
      <div
        v-if="metricsExpanded && state.overview.volumes.length > 0"
        class="rounded-xl border border-[var(--border)] bg-[var(--surface)] divide-y divide-[var(--border)] overflow-hidden"
      >
        <div
          v-for="vol in state.overview.volumes"
          :key="vol.name + vol.role"
          class="px-4 py-2.5 flex items-center justify-between gap-3 text-[12px]"
        >
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <span class="font-medium text-[var(--text)]">{{ vol.name }}</span>
              <span class="text-[10px] px-1.5 py-0.5 rounded bg-[var(--surface-active)] text-[var(--text-secondary)]">
                {{ vol.role }}
              </span>
            </div>
            <p class="text-[11px] text-[var(--text-muted)] mt-0.5">{{ vol.explanation }}</p>
          </div>
          <span class="tabular-nums font-medium text-[var(--text)] shrink-0">
            {{ formatBytes(vol.used_bytes) }}
          </span>
        </div>
      </div>
    </section>

    <!-- Storage Guide Modal -->
    <div
      v-if="guideOpen && state.overview"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-4"
      @click.self="guideOpen = false"
    >
      <div class="w-full max-w-md max-h-[80vh] flex flex-col rounded-xl border border-[var(--border-strong)] bg-[var(--surface-elevated)] shadow-xl overflow-hidden">
        <div class="px-5 py-3.5 border-b border-[var(--border)] flex items-center justify-between gap-3 shrink-0">
          <h2 class="text-[13px] font-semibold text-[var(--text)]">{{ t("diskGuide") }}</h2>
          <button
            type="button"
            @click="guideOpen = false"
            :aria-label="t('close')"
            class="p-1 rounded-md text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] cursor-pointer"
          >
            <X class="w-4 h-4" />
          </button>
        </div>

        <div class="overflow-y-auto px-5 py-4 space-y-4 text-[12px]">
          <div>
            <div class="font-medium text-[var(--text)]">{{ t("guideSystemDataTitle") }}</div>
            <p class="text-[var(--text-muted)] mt-0.5 leading-relaxed">{{ t("guideSystemDataBody") }}</p>
          </div>
          <div v-if="state.overview.swap">
            <div class="font-medium text-[var(--text)]">{{ t("guideSwapTitle") }}</div>
            <p class="text-[var(--text-muted)] mt-0.5 leading-relaxed">
              {{
                t("guideSwapBody")
                  .replace("{swap}", formatBytes(state.overview.swap.used_bytes))
                  .replace("{uptime}", formatUptime(state.overview.uptime_secs, locale))
              }}
            </p>
          </div>
          <div>
            <div class="font-medium text-[var(--text)]">{{ t("guideDocsTitle") }}</div>
            <p class="text-[var(--text-muted)] mt-0.5 leading-relaxed">{{ t("guideDocsBody") }}</p>
          </div>
          <div>
            <div class="font-medium text-[var(--text)]">{{ t("guidePurgeableTitle") }}</div>
            <p class="text-[var(--text-muted)] mt-0.5 leading-relaxed">{{ t("guidePurgeableBody") }}</p>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
