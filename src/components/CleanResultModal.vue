<script setup lang="ts">
import { ref } from "vue";
import { AlertCircle, CheckCircle2, ChevronDown, ChevronRight, Eye, X } from "lucide-vue-next";
import { formatBytes } from "../lib/format";
import type { ItemCleanResult } from "../lib/types";
import { useKuras } from "../stores/kuras";
import { useI18n } from "../lib/i18n";

const { state, itemMap, executeClean, openCleanupPreview } = useKuras();
const { t } = useI18n();
const expandedCmds = ref<Record<string, boolean>>({});

function toggleCmd(id: string) {
  expandedCmds.value[id] = !expandedCmds.value[id];
}

function extractCommand(r: ItemCleanResult): string | null {
  const item = itemMap.value.get(r.id);
  if (item?.kind.type === "command") {
    const m = r.action.match(/^dry-run \((.+)\)$/);
    return m ? m[1] : r.action;
  }
  return null;
}

function previewSubtext(r: ItemCleanResult): string {
  const item = itemMap.value.get(r.id);
  if (item?.kind.type === "command") {
    switch (item.kind.action.kind) {
      case "docker_remove_container":
        return t("dockerStoppedContainer");
      case "docker_remove_image":
      case "docker_image_prune":
        return t("dockerUnusedImage");
      case "docker_builder_prune":
        return t("dockerBuildCache");
      default:
        return t("dockerCmdAction");
    }
  }
  const isPerm = r.action.includes("permanent") || item?.permanent_only;
  return isPerm ? t("previewActionPerm") : t("previewActionTrash");
}

function displayName(r: ItemCleanResult): string {
  const item = itemMap.value.get(r.id);
  if (item?.kind.type === "command" && item.kind.action.kind === "docker_remove_container") {
    return r.name.replace(/\s*\([a-f0-9]{8,}\)\s*$/i, "");
  }
  return r.name;
}

async function proceedFromPreview() {
  if (!state.cleanResult) return;
  if (state.cleanMode === "permanent") {
    state.cleanResult = null;
    await openCleanupPreview();
  } else {
    state.cleanResult = null;
    await executeClean(false);
  }
}
</script>

<template>
  <div
    v-if="state.cleanResult"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-4"
    role="dialog"
    aria-modal="true"
    @click.self="state.cleanResult = null"
  >
    <div class="w-full max-w-lg rounded-xl border border-[var(--border-strong)] bg-[var(--surface-elevated)] p-5 shadow-xl">
      <div class="flex items-start justify-between gap-3">
        <div class="flex items-center gap-2.5">
          <Eye
            v-if="state.cleanResult.dry_run"
            class="w-5 h-5 text-[var(--accent)] shrink-0"
          />
          <CheckCircle2
            v-else
            class="w-5 h-5 text-[var(--safe)] shrink-0"
          />
          <div>
            <h3 class="text-[14px] font-semibold text-[var(--text)]">
              {{ state.cleanResult.dry_run ? t("dryRunTitle") : t("cleanDoneTitle") }}
            </h3>
            <p v-if="state.cleanResult.dry_run" class="text-[12px] text-[var(--text-muted)] tabular-nums">
              {{ state.cleanResult.items_cleaned }} item · {{ formatBytes(state.cleanResult.bytes_freed) }} {{ t("willBeFreedSuffix") }}
            </p>
            <p v-else class="text-[12px] text-[var(--text-muted)] tabular-nums">
              {{ state.cleanResult.items_cleaned }} {{ t("succeeded") }} ·
              {{ state.cleanResult.items_failed }} {{ t("failed") }} ·
              {{ formatBytes(state.cleanResult.bytes_freed) }}
            </p>
          </div>
        </div>
        <button
          type="button"
          @click="state.cleanResult = null"
          :aria-label="t('close')"
          class="p-1 text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <div
        v-if="!state.cleanResult.dry_run"
        class="mt-4 grid grid-cols-2 gap-3 rounded-lg border border-[var(--border)] bg-[var(--bg)] p-3"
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

      <div class="mt-4 max-h-60 overflow-y-auto border border-[var(--border)] rounded-lg bg-[var(--bg)] divide-y divide-[var(--border)]">
        <div
          v-for="r in state.cleanResult.results"
          :key="r.id"
          class="px-3 py-2 text-[12px]"
        >
          <div class="flex items-center justify-between gap-2">
            <div class="min-w-0 flex-1">
              <div class="font-medium text-[var(--text)] truncate">
                {{ state.cleanResult.dry_run ? displayName(r) : r.name }}
              </div>
              <div v-if="r.error" class="text-[11px] text-[var(--danger)] flex items-center gap-1 mt-0.5">
                <AlertCircle class="w-3 h-3 shrink-0" />
                <span class="truncate">{{ r.error }}</span>
              </div>
              <div v-else-if="state.cleanResult.dry_run" class="flex items-center gap-2 mt-0.5">
                <span class="text-[11px] text-[var(--text-muted)]">{{ previewSubtext(r) }}</span>
                <button
                  v-if="extractCommand(r)"
                  type="button"
                  @click="toggleCmd(r.id)"
                  class="inline-flex items-center gap-0.5 text-[10.5px] text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer"
                >
                  <component
                    :is="expandedCmds[r.id] ? ChevronDown : ChevronRight"
                    class="w-3 h-3"
                  />
                  {{ t("cmdWillRun") }}
                </button>
              </div>
              <div v-else class="text-[11px] text-[var(--text-muted)] mt-0.5">
                {{ r.action }}
              </div>
            </div>
            <span class="tabular-nums font-medium text-[var(--text)] shrink-0">
              {{ formatBytes(r.bytes) }}
            </span>
          </div>

          <div
            v-if="state.cleanResult.dry_run && expandedCmds[r.id] && extractCommand(r)"
            class="mt-1.5 px-2 py-1 rounded bg-[var(--surface-elevated)] font-mono text-[10.5px] text-[var(--text-secondary)] break-all"
          >
            {{ extractCommand(r) }}
          </div>
        </div>
      </div>

      <div class="mt-4 flex justify-end gap-2">
        <template v-if="state.cleanResult.dry_run">
          <button
            type="button"
            @click="state.cleanResult = null"
            class="px-3 py-1.5 rounded-md border border-[var(--border-strong)] text-[12px] font-medium text-[var(--text)] hover:bg-[var(--surface-hover)] cursor-pointer"
          >
            {{ t("cancel") }}
          </button>
          <button
            v-if="state.cleanResult.items_cleaned > 0"
            type="button"
            :disabled="state.cleaning"
            @click="proceedFromPreview"
            class="px-3.5 py-1.5 rounded-md bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-[12px] font-medium cursor-pointer disabled:opacity-50"
          >
            {{ t("deleteNItemsBtn").replace("{n}", String(state.cleanResult.items_cleaned)) }}
          </button>
        </template>
        <button
          v-else
          type="button"
          @click="state.cleanResult = null"
          class="px-3.5 py-1.5 rounded-md bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-[12px] font-medium cursor-pointer"
        >
          {{ t("close") }}
        </button>
      </div>
    </div>
  </div>
</template>
