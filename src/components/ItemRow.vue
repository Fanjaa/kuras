<script setup lang="ts">
import { ref } from "vue";
import { ChevronRight, Copy, FolderSearch, Terminal } from "lucide-vue-next";
import type { Item } from "../lib/types";
import { formatBytes, formatDate } from "../lib/format";
import { useKuras } from "../stores/kuras";
import { formatItemSubtext, useI18n } from "../lib/i18n";
import CheckBox from "./CheckBox.vue";

const props = defineProps<{
  item: Item;
  maxBytes: number;
}>();

const { state, toggleItem, reveal, pushToast } = useKuras();
const { t, locale } = useI18n();
const expanded = ref(false);

async function copyPath() {
  try {
    await navigator.clipboard.writeText(props.item.path);
    pushToast("info", t("pathCopied"));
  } catch (e) {
    state.errorMsg = String(e);
  }
}

const barWidth = () => {
  if (props.maxBytes <= 0) return "0%";
  return `${Math.max(3, Math.min(100, Math.round((props.item.size / props.maxBytes) * 100)))}%`;
};

const isChecked = () => state.selectedIds.has(props.item.id);
</script>

<template>
  <div class="border-t border-[var(--border)] first:border-t-0">
    <div
      class="flex items-center gap-3 px-4 py-2.5 hover:bg-[var(--surface-hover)] transition-colors duration-100"
    >
      <CheckBox :checked="isChecked()" @toggle="toggleItem(item.id)" />

      <button
        type="button"
        @click="expanded = !expanded"
        class="flex-1 min-w-0 flex items-center gap-2 text-left cursor-pointer"
      >
        <ChevronRight
          class="w-3.5 h-3.5 text-[var(--text-muted)] shrink-0 transition-transform duration-150"
          :class="{ 'rotate-90': expanded }"
        />
        <div class="min-w-0 flex-1">
          <div class="flex items-center gap-2">
            <span class="font-medium text-[var(--text)] truncate">{{ item.name }}</span>
            <span
              v-if="item.project"
              class="px-1.5 py-[1px] rounded bg-[var(--surface-active)] text-[10px] font-medium text-[var(--text-secondary)] shrink-0"
            >
              {{ item.project.ecosystem }}
            </span>
            <span
              v-if="item.project && item.modified"
              class="text-[11px] text-[var(--text-muted)] hidden md:inline shrink-0 tabular-nums"
            >
              {{ formatDate(item.modified, locale) }}
            </span>
            <Terminal
              v-if="item.kind.type === 'command'"
              class="w-3.5 h-3.5 text-[var(--text-muted)] shrink-0"
            />
          </div>
          <p class="text-[12px] text-[var(--text-muted)] truncate mt-0.5">
            {{ formatItemSubtext(item, state.report?.home ?? "", locale) }}
          </p>
        </div>
      </button>

      <span
        class="inline-flex items-center gap-1.5 text-[11px] font-medium shrink-0 w-16 justify-end"
        :class="item.safety === 'safe' ? 'text-[var(--safe)]' : 'text-[var(--review)]'"
      >
        <span
          class="w-1.5 h-1.5 rounded-full shrink-0"
          :class="item.safety === 'safe' ? 'bg-[var(--safe)]' : 'bg-[var(--review)]'"
        />
        {{ item.safety === "safe" ? t("badgeSafe") : t("badgeReview") }}
      </span>

      <div
        class="w-16 hidden sm:block shrink-0"
        :title="t('sizeRatioHint')"
      >
        <div class="h-1.5 w-full rounded-full bg-[var(--surface-active)] overflow-hidden">
          <div
            class="h-full rounded-full bg-[var(--accent)]/65"
            :style="{ width: barWidth() }"
          />
        </div>
      </div>

      <span class="w-20 text-right font-medium tabular-nums text-[var(--text)] shrink-0">
        {{ formatBytes(item.size) }}
      </span>
    </div>

    <div
      v-if="expanded"
      class="px-11 pb-3 pt-1.5 text-[12px] text-[var(--text-muted)] flex flex-wrap items-center justify-between gap-2 bg-[var(--surface-elevated)]"
    >
      <div class="space-y-0.5 min-w-0">
        <div class="font-mono text-[11px] break-all text-[var(--text-secondary)] select-text">
          {{ item.path }}
        </div>
        <div class="flex items-center gap-4">
          <span>{{ t("modifiedLabel") }}: {{ formatDate(item.modified, locale) }}</span>
          <span v-if="item.project">
            {{ item.project.ecosystem }} ·
            {{ item.project.active ? t("activeProjectTag") : t("oldProjectTag") }}
          </span>
          <span v-if="item.permanent_only">{{ t("permOnlyTrash") }}</span>
        </div>
      </div>

      <div v-if="item.kind.type === 'path'" class="flex items-center gap-1.5 shrink-0">
        <button
          type="button"
          @click="copyPath"
          class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md border border-[var(--border-strong)] bg-[var(--bg)] text-[var(--text)] hover:bg-[var(--surface-hover)] text-[11px] font-medium cursor-pointer"
        >
          <Copy class="w-3.5 h-3.5" />
          {{ t("copyPath") }}
        </button>
        <button
          type="button"
          @click="reveal(item.path)"
          class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md border border-[var(--border-strong)] bg-[var(--bg)] text-[var(--text)] hover:bg-[var(--surface-hover)] text-[11px] font-medium cursor-pointer"
        >
          <FolderSearch class="w-3.5 h-3.5" />
          {{ t("revealIn") }} {{ state.overview?.os === "windows" ? "Explorer" : "Finder" }}
        </button>
      </div>
    </div>
  </div>
</template>
