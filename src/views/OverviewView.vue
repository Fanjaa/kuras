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
  Sparkles,
  Square,
  X,
} from "lucide-vue-next";
import StorageBar from "../components/StorageBar.vue";
import { formatBytes, formatBytesBinary, formatDuration, formatUptime } from "../lib/format";
import { useKuras } from "../stores/kuras";
import { formatRecommendationText, formatVolumeExplanation, useI18n } from "../lib/i18n";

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
const openRecs = ref<Record<string, boolean>>({});

function toggleRec(id: string) {
  openRecs.value[id] = !openRecs.value[id];
}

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

const safeCleanableBytes = computed(() => {
  if (!state.report) return 0;
  return state.report.categories.reduce((s, c) => s + c.safe_bytes, 0);
});

// Dedupe: "X GB safe to clean" is already surfaced as the Scan Result hero, so
// exclude `safe-caches` here and separate non-reclaimable advisory items.
const actionableRecommendations = computed(() =>
  (state.report?.recommendations ?? [])
    .filter((r) => r.action.type !== "advice" && r.id !== "safe-caches")
    .slice(0, 4)
);

const advisoryNotes = computed(() =>
  (state.report?.recommendations ?? []).filter((r) => r.action.type === "advice")
);
</script>

<template>
  <div class="space-y-7">
    <!-- Zone 1: HERO — Free space as largest number + quiet drive anchor + Scan All -->
    <section class="flex flex-wrap items-center justify-between gap-4">
      <div v-if="state.overview" class="flex items-center gap-3.5 min-w-0">
        <div class="w-11 h-11 rounded-xl bg-[var(--surface-elevated)] border border-[var(--border)] flex items-center justify-center shrink-0">
          <HardDrive class="w-5 h-5 text-[var(--text-muted)] stroke-[1.75]" />
        </div>
        <div class="min-w-0">
          <div class="flex items-baseline flex-wrap gap-x-1.5 leading-none">
            <span class="text-[26px] font-semibold tracking-tight text-[var(--text)] tabular-nums">
              {{ formatBytes(state.overview.disk.available_bytes) }}
            </span>
            <span class="text-[19px] font-normal text-[var(--text-secondary)]">
              {{ t("heroFreeSuffix") }}
            </span>
          </div>
          <div class="text-[12.5px] text-[var(--text-muted)] mt-1.5 tabular-nums">
            {{ t("from") }} {{ formatBytes(state.overview.disk.total_bytes) }} · {{ activeVolume ? activeVolume.name : t("mainStorage") }}
          </div>
        </div>
      </div>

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
          class="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-[13px] font-medium cursor-pointer transition-colors"
        >
          <RefreshCw v-if="state.report" class="w-4 h-4" />
          <ScanSearch v-else class="w-4 h-4" />
          {{ state.report ? t("rescan") : t("scanDisk") }}
        </button>
      </div>
    </section>

    <!-- Scanning progress strip -->
    <div v-if="state.scanning && state.progress" class="h-1 w-full rounded-full bg-[var(--surface-active)] overflow-hidden">
      <div
        class="h-full bg-[var(--accent)] transition-all duration-150"
        :style="{ width: `${Math.max(4, Math.round(state.progress.fraction * 100))}%` }"
      />
    </div>

    <!-- Zone 2: STORAGE BAR (directly on canvas, no wrapper card) -->
    <StorageBar @open-guide="guideOpen = true" />

    <!-- Permission / Full Disk Access guidance if warnings exist -->
    <div
      v-if="state.report && state.report.warnings.length > 0"
      class="flex items-center justify-between gap-3 pl-3 py-1 border-l-2 border-[var(--review)] text-[12px]"
    >
      <div class="flex items-center gap-2 min-w-0">
        <ShieldAlert class="w-4 h-4 text-[var(--review)] shrink-0" />
        <span class="text-[var(--text-secondary)] truncate">{{ t("fdaWarningShort") }}</span>
      </div>
      <button
        type="button"
        @click="openFullDiskAccess"
        class="text-[12px] font-medium text-[var(--accent)] hover:underline shrink-0 cursor-pointer"
      >
        {{ t("openFullDiskAccess") }}
      </button>
    </div>

    <!-- Zone 3: SCAN RESULT (the differentiator) -->
    <section v-if="!state.report && !state.scanning">
      <p class="text-[13px] text-[var(--text-muted)]">
        {{ t("quietPreScanHint") }}
      </p>
    </section>

    <section v-else-if="state.report" class="space-y-6">
      <div class="flex flex-wrap items-center justify-between gap-4 pt-2 border-t border-[var(--border)]">
        <div class="flex items-center gap-2.5">
          <Sparkles class="w-5 h-5 text-[var(--safe)] shrink-0" />
          <div class="text-[22px] font-semibold tracking-tight text-[var(--text)] tabular-nums leading-tight">
            {{ formatBytes(safeCleanableBytes) }} {{ t("safeToClean") }}
          </div>
        </div>

        <button
          v-if="safeCleanableBytes > 0"
          type="button"
          @click="selectAllSafe(); setView('smart_clean')"
          class="px-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] text-[12px] font-medium text-[var(--text)] cursor-pointer transition-colors"
        >
          {{ t("checkAllSafe") }}
        </button>
      </div>

      <!-- Actionable Reclaimable Recommendations -->
      <div v-if="actionableRecommendations.length > 0" class="space-y-2">
        <div class="flex items-center gap-2">
          <h2 class="text-[12px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
            {{ t("recommendations") }}
          </h2>
          <span
            class="inline-flex items-center text-[var(--text-muted)]"
            :title="t('safeReviewHelp')"
          >
            <AlertCircle class="w-3.5 h-3.5" />
          </span>
        </div>

        <div class="divide-y divide-[var(--border)] border-y border-[var(--border)]">
          <div
            v-for="rec in actionableRecommendations"
            :key="rec.id"
            class="py-2.5 px-2 -mx-2 rounded-lg hover:bg-[var(--surface-hover)] transition-colors"
          >
            <div class="flex items-center justify-between gap-4">
              <button
                type="button"
                @click="toggleRec(rec.id)"
                :aria-expanded="!!openRecs[rec.id]"
                class="flex items-center gap-2.5 min-w-0 flex-1 text-left cursor-pointer"
              >
                <component
                  :is="openRecs[rec.id] ? ChevronDown : ChevronRight"
                  class="w-3.5 h-3.5 text-[var(--text-muted)] shrink-0"
                />
                <span
                  class="inline-flex items-center gap-1.5 text-[11px] font-medium shrink-0 w-16"
                  :class="rec.action.type === 'select_safe' ? 'text-[var(--safe)]' : 'text-[var(--review)]'"
                >
                  <span
                    class="w-1.5 h-1.5 rounded-full shrink-0"
                    :class="rec.action.type === 'select_safe' ? 'bg-[var(--safe)]' : 'bg-[var(--review)]'"
                  />
                  {{ rec.action.type === "select_safe" ? t("badgeSafe") : t("badgeReview") }}
                </span>
                <span class="font-medium text-[var(--text)] truncate leading-snug">
                  {{ formatRecommendationText(rec, locale).title }}
                </span>
              </button>

              <div class="flex items-center gap-3 shrink-0">
                <span v-if="rec.bytes" class="tabular-nums font-medium text-[var(--text)] text-[12px]">
                  {{ formatBytes(rec.bytes) }}
                </span>
                <button
                  type="button"
                  @click="applyRecommendation(rec)"
                  class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] text-[11px] font-medium text-[var(--text)] cursor-pointer"
                >
                  <span>{{ rec.action.type === "select_safe" ? t("check") : t("review") }}</span>
                  <ArrowRight class="w-3 h-3" />
                </button>
              </div>
            </div>

            <p
              v-if="openRecs[rec.id]"
              class="text-[12px] text-[var(--text-muted)] mt-1.5 pl-6 leading-snug"
            >
              {{ formatRecommendationText(rec, locale).body }}
            </p>
          </div>
        </div>
      </div>

      <!-- Advisory Notes (non-reclaimable, no right-aligned GB amount) -->
      <div v-if="advisoryNotes.length > 0" class="space-y-1.5">
        <h2 class="text-[12px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
          {{ t("notesHeading") }}
        </h2>
        <div class="space-y-1.5">
          <div
            v-for="note in advisoryNotes"
            :key="note.id"
            class="flex items-start gap-2 text-[12px] text-[var(--text-muted)] leading-snug"
          >
            <span class="w-1.5 h-1.5 rounded-full bg-[var(--review)] mt-1.5 shrink-0" />
            <span>
              <strong class="font-medium text-[var(--text-secondary)]">
                {{ formatRecommendationText(note, locale).title }}:
              </strong>
              {{ formatRecommendationText(note, locale).body }}
            </span>
          </div>
        </div>
      </div>
    </section>

    <!-- Footer: Collapsible System · Uptime · Swap · APFS · Binary GiB -->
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
          <span class="text-[var(--text-muted)] tabular-nums">
            {{ formatBytesBinary(state.overview.disk.total_bytes) }}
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
            <p class="text-[11px] text-[var(--text-muted)] mt-0.5">{{ formatVolumeExplanation(vol, locale) }}</p>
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
