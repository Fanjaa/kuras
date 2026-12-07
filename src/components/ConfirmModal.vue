<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import { AlertTriangle, ChevronDown, ChevronRight, Trash2, X } from "lucide-vue-next";
import { formatBytes } from "../lib/format";
import type { PreviewItem } from "../lib/types";
import { useKuras } from "../stores/kuras";
import { useI18n } from "../lib/i18n";

const { state, executeClean } = useKuras();
const { t } = useI18n();
const permanentAck = ref(false);
const backBtnRef = ref<HTMLButtonElement | null>(null);
const openCats = ref<Record<string, boolean>>({});

watch(
  () => state.confirmOpen,
  async (open) => {
    if (open) {
      permanentAck.value = false;
      openCats.value = {};
      await nextTick();
      backBtnRef.value?.focus();
    }
  }
);

const groupedItems = computed(() => {
  const items = state.cleanupPreview?.items ?? [];
  const map = new Map<string, PreviewItem[]>();
  for (const item of items) {
    const arr = map.get(item.category) ?? [];
    arr.push(item);
    map.set(item.category, arr);
  }
  return Array.from(map.entries()).map(([category, list]) => ({
    category,
    items: list,
    bytes: list.reduce((s, i) => s + i.bytes, 0),
  }));
});

function shortPath(p: string): string {
  const parts = p.split(/[/\\]/).filter(Boolean);
  if (parts.length <= 3) return p;
  return `…/${parts.slice(-3).join("/")}`;
}

function toggleCat(cat: string) {
  openCats.value[cat] = !openCats.value[cat];
}
</script>

<template>
  <div
    v-if="state.confirmOpen"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-4"
    role="dialog"
    aria-modal="true"
    @click.self="state.confirmOpen = false"
    @keydown.enter.prevent
  >
    <div class="w-full max-w-lg max-h-[85vh] flex flex-col rounded-xl border border-[var(--border-strong)] bg-[var(--surface-elevated)] shadow-xl overflow-hidden">
      <!-- Header -->
      <div class="px-5 py-4 border-b border-[var(--border)] flex items-start justify-between gap-3 shrink-0">
        <div class="flex items-start gap-3">
          <div
            class="p-2 rounded-md shrink-0 mt-0.5"
            :class="
              state.cleanMode === 'permanent'
                ? 'bg-[var(--danger-soft)] text-[var(--danger)]'
                : 'bg-[var(--accent-soft)] text-[var(--accent)]'
            "
          >
            <AlertTriangle v-if="state.cleanMode === 'permanent'" class="w-4 h-4" />
            <Trash2 v-else class="w-4 h-4" />
          </div>
          <div class="min-w-0">
            <h3 class="text-[14px] font-semibold text-[var(--text)]">
              {{ t("reviewCleanupTitle") }} ·
              {{ state.cleanMode === "permanent" ? t("permanentDelete") : t("moveToTrash") }}
            </h3>
            <p class="text-[12px] text-[var(--text-muted)] mt-0.5 leading-snug">
              {{
                state.cleanMode === "permanent"
                  ? t("confirmPermBody")
                  : t("previewTrashNote")
              }}
            </p>
          </div>
        </div>
        <button
          type="button"
          @click="state.confirmOpen = false"
          :aria-label="t('close')"
          class="p-1 rounded-md text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] cursor-pointer shrink-0"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <!-- Body -->
      <div class="overflow-y-auto px-5 py-4 space-y-3 text-[12px]">
        <div v-if="state.previewLoading" class="py-6 text-center text-[var(--text-muted)]">
          {{ t("previewValidating") }}
        </div>

        <template v-else-if="state.cleanupPreview">
          <!-- Summary strip -->
          <div class="grid grid-cols-3 gap-2 rounded-lg border border-[var(--border)] bg-[var(--bg)] p-3 tabular-nums">
            <div>
              <div class="text-[11px] text-[var(--text-muted)]">{{ t("selected") }}</div>
              <div class="font-semibold text-[var(--text)]">
                {{ state.cleanupPreview.ready_count }} / {{ state.cleanupPreview.total_items }}
                ({{ formatBytes(state.cleanupPreview.ready_bytes) }})
              </div>
            </div>
            <div>
              <div class="text-[11px] text-[var(--text-muted)]">{{ t("badgeSafe") }} / {{ t("badgeReview") }}</div>
              <div class="font-semibold text-[var(--text)]">
                {{ state.cleanupPreview.safe_count }} / {{ state.cleanupPreview.review_count }}
              </div>
            </div>
            <div>
              <div class="text-[11px] text-[var(--text-muted)]">{{ t("previewChangedLabel") }}</div>
              <div
                class="font-semibold"
                :class="(state.cleanupPreview.changed_count + state.cleanupPreview.blocked_count + state.cleanupPreview.missing_count) > 0 ? 'text-[var(--review)]' : 'text-[var(--text)]'"
              >
                {{ state.cleanupPreview.changed_count }}
                <template v-if="(state.cleanupPreview.blocked_count + state.cleanupPreview.missing_count) > 0">
                  (+{{ state.cleanupPreview.blocked_count + state.cleanupPreview.missing_count }} {{ t("previewBlockedLabel") }})
                </template>
              </div>
            </div>
          </div>

          <div
            v-if="state.cleanupPreview.review_count > 0"
            class="px-3 py-2 rounded-md bg-[var(--review-soft)] text-[var(--review)] text-[11.5px]"
          >
            {{ t("confirmReviewWarn") }}
          </div>

          <!-- Category-grouped expandable list -->
          <div class="border border-[var(--border)] rounded-lg divide-y divide-[var(--border)] overflow-hidden">
            <div v-for="group in groupedItems" :key="group.category">
              <button
                type="button"
                @click="toggleCat(group.category)"
                class="w-full px-3 py-2 flex items-center justify-between gap-2 bg-[var(--bg)] hover:bg-[var(--surface-hover)] text-left cursor-pointer"
              >
                <span class="flex items-center gap-1.5 font-medium text-[var(--text)]">
                  <component
                    :is="openCats[group.category] ? ChevronDown : ChevronRight"
                    class="w-3.5 h-3.5 text-[var(--text-muted)]"
                  />
                  {{ group.category }}
                  <span class="text-[11px] text-[var(--text-muted)] font-normal">({{ group.items.length }})</span>
                </span>
                <span class="tabular-nums font-medium text-[var(--text)]">{{ formatBytes(group.bytes) }}</span>
              </button>

              <div v-if="openCats[group.category]" class="divide-y divide-[var(--border)] border-t border-[var(--border)]">
                <div
                  v-for="item in group.items"
                  :key="item.id"
                  class="px-3 py-1.5 pl-8 flex items-center justify-between gap-2 text-[11.5px]"
                >
                  <div class="min-w-0">
                    <div class="flex items-center gap-1.5">
                      <span
                        class="w-1.5 h-1.5 rounded-full shrink-0"
                        :class="item.safety === 'safe' ? 'bg-[var(--safe)]' : 'bg-[var(--review)]'"
                      />
                      <span class="font-medium text-[var(--text)] truncate">{{ item.name }}</span>
                      <span
                        v-if="item.status !== 'ready'"
                        class="text-[10px] font-medium px-1.5 py-0.2 rounded bg-[var(--review-soft)] text-[var(--review)]"
                      >
                        {{
                          item.status === "changed_since_scan"
                            ? t("statusChanged")
                            : item.status === "missing"
                              ? t("statusMissing")
                              : t("statusBlocked")
                        }}
                      </span>
                    </div>
                    <div class="text-[10.5px] font-mono text-[var(--text-muted)] truncate">
                      {{ shortPath(item.path) }}
                    </div>
                  </div>
                  <span class="tabular-nums text-[var(--text-muted)] shrink-0">
                    {{ formatBytes(item.bytes) }}
                  </span>
                </div>
              </div>
            </div>
          </div>
        </template>

        <label
          v-if="state.cleanMode === 'permanent'"
          class="flex items-start gap-2 text-[12px] text-[var(--text)] cursor-pointer select-none pt-1"
        >
          <input
            v-model="permanentAck"
            type="checkbox"
            class="w-3.5 h-3.5 mt-0.5 accent-[var(--danger)]"
          />
          <span>{{ t("confirmPermAck") }}</span>
        </label>
      </div>

      <!-- Footer -->
      <div class="px-5 py-3.5 border-t border-[var(--border)] flex justify-end gap-2 shrink-0 bg-[var(--bg)]">
        <button
          ref="backBtnRef"
          type="button"
          @click="state.confirmOpen = false"
          class="px-3 py-1.5 rounded-md border border-[var(--border-strong)] text-[12px] font-medium text-[var(--text)] hover:bg-[var(--surface-hover)] cursor-pointer"
        >
          {{ t("previewBackBtn") }}
        </button>
        <button
          type="button"
          :disabled="
            state.cleaning ||
            state.previewLoading ||
            (state.cleanupPreview?.ready_count ?? 0) === 0 ||
            (state.cleanMode === 'permanent' && !permanentAck)
          "
          @click="executeClean(state.cleanMode === 'permanent')"
          class="px-3.5 py-1.5 rounded-md text-[12px] font-medium text-white cursor-pointer disabled:opacity-50"
          :class="
            state.cleanMode === 'permanent'
              ? 'bg-[var(--danger)]'
              : 'bg-[var(--accent)] hover:bg-[var(--accent-hover)]'
          "
        >
          {{
            state.cleaning
              ? t("processing")
              : state.cleanMode === "permanent"
                ? t("deletePermanentlyBtn")
                : t("moveToTrash")
          }}
        </button>
      </div>
    </div>
  </div>
</template>
