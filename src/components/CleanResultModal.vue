<script setup lang="ts">
import { CheckCircle2, AlertCircle, X } from "lucide-vue-next";
import { formatBytes } from "../lib/format";
import { useKuras } from "../stores/kuras";
import { useI18n } from "../lib/i18n";

const { state } = useKuras();
const { t } = useI18n();
</script>

<template>
  <div
    v-if="state.cleanResult"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4"
    @click.self="state.cleanResult = null"
  >
    <div class="w-full max-w-lg rounded-lg border border-[var(--border)] bg-[var(--surface)] p-5 shadow-lg">
      <div class="flex items-start justify-between gap-3">
        <div class="flex items-center gap-2.5">
          <CheckCircle2 class="w-5 h-5 text-[var(--safe)] shrink-0" />
          <div>
            <h3 class="text-[14px] font-semibold text-[var(--text)]">
              {{ state.cleanResult.dry_run ? t("dryRunTitle") : t("cleanDoneTitle") }}
            </h3>
            <p class="text-[12px] text-[var(--text-muted)] tabular-nums">
              {{ state.cleanResult.items_cleaned }} {{ t("succeeded") }} ·
              {{ state.cleanResult.items_failed }} {{ t("failed") }} ·
              {{ formatBytes(state.cleanResult.bytes_freed) }}
            </p>
          </div>
        </div>
        <button
          type="button"
          @click="state.cleanResult = null"
          class="p-1 text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <div
        v-if="!state.cleanResult.dry_run"
        class="mt-4 grid grid-cols-2 gap-3 rounded-md border border-[var(--border)] bg-[var(--surface-subtle)]/50 p-3"
      >
        <div>
          <div class="text-[11px] text-[var(--text-muted)]">{{ t("freeBefore") }}</div>
          <div class="text-[14px] font-semibold tabular-nums text-[var(--text)]">
            {{ formatBytes(state.cleanResult.disk_free_before) }}
          </div>
        </div>
        <div>
          <div class="text-[11px] text-[var(--text-muted)]">{{ t("freeAfter") }}</div>
          <div class="text-[14px] font-semibold tabular-nums text-[var(--safe)]">
            {{ formatBytes(state.cleanResult.disk_free_after) }}
          </div>
        </div>
      </div>

      <div class="mt-4 max-h-60 overflow-y-auto border border-[var(--border)] rounded-md divide-y divide-[var(--border)]">
        <div
          v-for="r in state.cleanResult.results"
          :key="r.id"
          class="px-3 py-2 flex items-center justify-between gap-2 text-[12px]"
        >
          <div class="min-w-0">
            <div class="font-medium text-[var(--text)] truncate">{{ r.name }}</div>
            <div v-if="r.error" class="text-[11px] text-[var(--danger)] flex items-center gap-1">
              <AlertCircle class="w-3 h-3 shrink-0" />
              <span class="truncate">{{ r.error }}</span>
            </div>
            <div v-else class="text-[11px] text-[var(--text-muted)]">{{ r.action }}</div>
          </div>
          <span class="tabular-nums font-medium text-[var(--text)] shrink-0">
            {{ formatBytes(r.bytes) }}
          </span>
        </div>
      </div>

      <div class="mt-4 flex justify-end">
        <button
          type="button"
          @click="state.cleanResult = null"
          class="px-3.5 py-1.5 rounded-md bg-[var(--accent)] text-white text-[12px] font-medium cursor-pointer"
        >
          {{ t("close") }}
        </button>
      </div>
    </div>
  </div>
</template>
