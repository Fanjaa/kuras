<script setup lang="ts">
import { ArrowRight, RefreshCw } from "lucide-vue-next";
import { formatBytes } from "../lib/format";
import { useI18n } from "../lib/i18n";
import type { ScanScope } from "../lib/types";
import { useKuras } from "../stores/kuras";

const props = withDefaults(
  defineProps<{
    scope: ScanScope;
    safeCount?: number;
    safeBytes?: number;
    showSelectSafe?: boolean;
  }>(),
  {
    safeCount: 0,
    safeBytes: 0,
    showSelectSafe: true,
  }
);

const emit = defineEmits<{
  (e: "select-safe"): void;
}>();

const { state, selectedStats, clearSelection, openCleanupPreview, runScan } = useKuras();
const { t } = useI18n();
</script>

<template>
  <div class="flex items-center gap-2 shrink-0">
    <template v-if="selectedStats.count > 0">
      <button
        type="button"
        :disabled="state.cleaning"
        @click="openCleanupPreview"
        class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg text-[12px] font-medium text-white cursor-pointer transition-colors tabular-nums disabled:opacity-50"
        :class="
          state.cleanMode === 'permanent'
            ? 'bg-[var(--danger)] hover:opacity-90'
            : 'bg-[var(--accent)] hover:bg-[var(--accent-hover)]'
        "
      >
        <span>
          {{ t("cleanVerb") }} {{ selectedStats.count }}
          {{ selectedStats.count === 1 ? t("itemSingular") : t("itemPlural") }}
          ({{ formatBytes(selectedStats.bytes) }})
        </span>
        <ArrowRight class="w-3.5 h-3.5" />
      </button>
      <button
        type="button"
        @click="clearSelection"
        class="px-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] text-[12px] font-medium text-[var(--text)] cursor-pointer transition-colors"
      >
        {{ t("uncheckAll") }}
      </button>
    </template>
    <template v-else>
      <button
        v-if="props.showSelectSafe"
        type="button"
        :disabled="props.safeCount === 0"
        @click="emit('select-safe')"
        class="px-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] disabled:opacity-45 disabled:cursor-not-allowed text-[var(--text)] text-[12px] font-medium cursor-pointer tabular-nums transition-colors"
      >
        {{ t("checkAllSafe") }}<template v-if="props.safeBytes > 0"> ({{ formatBytes(props.safeBytes) }})</template>
      </button>
      <button
        type="button"
        :disabled="state.scanning"
        @click="runScan(props.scope)"
        class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] disabled:opacity-50 text-[12px] font-medium text-[var(--text)] cursor-pointer transition-colors"
      >
        <RefreshCw class="w-3.5 h-3.5" />
        {{ t("scanSection") }}
      </button>
    </template>
  </div>
</template>
