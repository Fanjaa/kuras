<script setup lang="ts">
import { Eye, Trash2, X } from "lucide-vue-next";
import { formatBytes } from "../lib/format";
import { useKuras } from "../stores/kuras";
import { useI18n } from "../lib/i18n";

const { state, selectedStats, clearSelection, previewClean, openCleanupPreview } = useKuras();
const { t } = useI18n();
</script>

<template>
  <Transition
    enter-active-class="transition duration-150 ease-out"
    enter-from-class="translate-y-4 opacity-0"
    enter-to-class="translate-y-0 opacity-100"
    leave-active-class="transition duration-100 ease-in"
    leave-from-class="translate-y-0 opacity-100"
    leave-to-class="translate-y-4 opacity-0"
  >
    <div
      v-if="selectedStats.count > 0"
      class="sticky bottom-0 z-20 border-t border-[var(--border)] bg-[var(--surface-elevated)]/95 backdrop-blur-md px-7 py-3 flex flex-wrap items-center justify-between gap-3"
    >
      <div class="flex items-center gap-4">
        <div>
          <div class="text-[13px] font-semibold text-[var(--text)] tabular-nums">
            {{ selectedStats.count }} {{ t("itemsSelected") }} · {{ formatBytes(selectedStats.bytes) }}
          </div>
          <div class="text-[11px] text-[var(--text-muted)]">
            <span v-if="state.cleanMode === 'permanent'" class="text-[var(--danger)] font-medium">
              {{ t("permModeWarning") }}
            </span>
            <span v-else>{{ t("estFreed") }}</span>
          </div>
        </div>

        <button
          type="button"
          @click="clearSelection"
          class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md border border-[var(--border-strong)] bg-[var(--bg)] hover:bg-[var(--surface-hover)] text-[11.5px] font-medium text-[var(--text)] cursor-pointer transition-colors"
        >
          <X class="w-3 h-3" />
          {{ t("clearSelection") }}
        </button>
      </div>

      <div class="flex flex-wrap items-center gap-2.5">
        <!-- Clear 2-option segmented control instead of ambiguous toggle -->
        <div
          class="inline-flex rounded-lg border border-[var(--border-strong)] bg-[var(--bg)] p-0.5 text-[11px]"
          role="radiogroup"
        >
          <button
            type="button"
            @click="state.cleanMode = 'trash'"
            class="px-2.5 py-1 rounded-md font-medium transition-colors cursor-pointer"
            :class="
              state.cleanMode === 'trash'
                ? 'bg-[var(--surface-active)] text-[var(--text)]'
                : 'text-[var(--text-muted)] hover:text-[var(--text)]'
            "
          >
            {{ t("moveToTrash") }}
          </button>
          <button
            type="button"
            @click="state.cleanMode = 'permanent'"
            class="px-2.5 py-1 rounded-md font-medium transition-colors cursor-pointer"
            :class="
              state.cleanMode === 'permanent'
                ? 'bg-[var(--danger-soft)] text-[var(--danger)]'
                : 'text-[var(--text-muted)] hover:text-[var(--text)]'
            "
          >
            {{ t("permanentDelete") }}
          </button>
        </div>

        <button
          type="button"
          :disabled="state.cleaning"
          @click="previewClean"
          :title="t('simulateTitle')"
          class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--bg)] hover:bg-[var(--surface-hover)] text-[12px] font-medium text-[var(--text)] cursor-pointer disabled:opacity-50"
        >
          <Eye class="w-3.5 h-3.5" />
          {{ t("simulate") }}
        </button>

        <button
          type="button"
          :disabled="state.cleaning"
          @click="openCleanupPreview"
          class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg text-[12px] font-medium text-white cursor-pointer disabled:opacity-50"
          :class="
            state.cleanMode === 'permanent'
              ? 'bg-[var(--danger)] hover:opacity-90'
              : 'bg-[var(--accent)] hover:bg-[var(--accent-hover)]'
          "
        >
          <Trash2 class="w-3.5 h-3.5" />
          {{ t("cleanSelected") }}
        </button>
      </div>
    </div>
  </Transition>
</template>
