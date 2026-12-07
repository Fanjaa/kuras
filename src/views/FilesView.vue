<script setup lang="ts">
import { computed, ref } from "vue";
import { ArrowUpDown, Folder, RefreshCw, Search } from "lucide-vue-next";
import ItemRow from "../components/ItemRow.vue";
import { formatBytes } from "../lib/format";
import type { CategoryId, Item } from "../lib/types";
import { useKuras } from "../stores/kuras";
import { useI18n } from "../lib/i18n";
import { useWindowedList } from "../lib/useWindowedList";

const { state, reveal, runScan } = useKuras();
const { t } = useI18n();

type FileTab = "all" | CategoryId;
type SortKey = "size" | "name" | "modified";

const activeTab = ref<FileTab>("all");
const sortBy = ref<SortKey>("size");
const searchQuery = ref("");

const tabs = computed<{ id: FileTab; label: string }[]>(() => {
  const list: { id: FileTab; label: string }[] = [
    { id: "all", label: t("tabAll") },
    { id: "old_installers", label: t("tabInstallers") },
    { id: "old_downloads", label: t("tabOldDownloads") },
    { id: "large_files", label: t("tabLargeFiles") },
  ];
  const hasMusic =
    state.overview?.os === "mac_os" &&
    (!state.report || state.report.categories.some((c) => c.id === "music_creation"));
  if (hasMusic) {
    list.push({ id: "music_creation", label: t("tabMusic") });
  }
  return list;
});

const fileItems = computed<Item[]>(() => {
  if (!state.report) return [];
  const q = searchQuery.value.trim().toLowerCase();
  const cats = state.report.categories.filter(
    (c) => c.group === "files" && c.id !== "media_files"
  );
  let list = cats
    .filter((c) => activeTab.value === "all" || c.id === activeTab.value)
    .flatMap((c) => c.items);

  if (q) {
    list = list.filter(
      (i) => i.name.toLowerCase().includes(q) || i.path.toLowerCase().includes(q)
    );
  }

  return [...list].sort((a, b) => {
    if (sortBy.value === "name") return a.name.localeCompare(b.name);
    if (sortBy.value === "modified") return (b.modified ?? 0) - (a.modified ?? 0);
    return b.size - a.size;
  });
});

const maxItemBytes = computed(() =>
  fileItems.value.reduce((m, i) => Math.max(m, i.size), 0)
);

const {
  visibleItems: visibleFileItems,
  hasMore: hasMoreFiles,
  remainingCount: remainingFiles,
  loadMore: loadMoreFiles,
  sentinelRef: filesSentinel,
} = useWindowedList(fileItems, 80);
</script>

<template>
  <div class="space-y-5">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[18px] font-semibold tracking-tight text-[var(--text)]">{{ t("navFiles") }}</h1>
        <p class="text-[12px] text-[var(--text-muted)] mt-0.5">
          {{ t("filesSub") }}
        </p>
      </div>
      <button
        type="button"
        :disabled="state.scanning"
        @click="runScan('files')"
        class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] disabled:opacity-50 text-[12px] font-medium text-[var(--text)] cursor-pointer transition-colors shrink-0"
      >
        <RefreshCw class="w-3.5 h-3.5" />
        {{ t("scanSection") }}
      </button>
    </div>

    <!-- Home folder breakdown -->
    <div
      v-if="state.report && state.report.home_breakdown.length > 0"
      class="space-y-2"
    >
      <div class="text-[12px] font-medium text-[var(--text-muted)]">
        {{ t("homeFolders") }} ({{ t("clickToReveal") }} {{ state.overview?.os === "windows" ? "Explorer" : "Finder" }})
      </div>
      <div class="grid sm:grid-cols-2 lg:grid-cols-3 gap-2">
        <button
          v-for="f in state.report.home_breakdown.slice(0, 9)"
          :key="f.path"
          type="button"
          @click="reveal(f.path)"
          class="flex items-center justify-between px-3 py-2 rounded-lg border border-[var(--border)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-hover)] text-left cursor-pointer transition-colors"
        >
          <span class="flex items-center gap-2 min-w-0">
            <Folder class="w-3.5 h-3.5 text-[var(--accent)] shrink-0" />
            <span class="text-[12px] font-medium text-[var(--text)] truncate">{{ f.name }}</span>
          </span>
          <span class="text-[12px] tabular-nums text-[var(--text-muted)] ml-2 shrink-0">
            {{ formatBytes(f.bytes) }}
          </span>
        </button>
      </div>
    </div>

    <!-- Filter, Sort & Search Controls -->
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="inline-flex flex-wrap rounded-lg border border-[var(--border)] bg-[var(--surface-elevated)] p-0.5 text-[12px]">
        <button
          v-for="tab in tabs"
          :key="tab.id"
          type="button"
          @click="activeTab = tab.id"
          class="px-2.5 py-1 rounded-md font-medium transition-colors cursor-pointer"
          :class="
            activeTab === tab.id
              ? 'bg-[var(--surface-active)] text-[var(--text)]'
              : 'text-[var(--text-muted)] hover:text-[var(--text)]'
          "
        >
          {{ tab.label }}
        </button>
      </div>

      <div class="flex items-center gap-2">
        <div class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] text-[12px]">
          <ArrowUpDown class="w-3.5 h-3.5 text-[var(--text-muted)]" />
          <select
            v-model="sortBy"
            aria-label="Sort files"
            class="bg-transparent text-[var(--text)] focus:outline-none cursor-pointer"
          >
            <option value="size">{{ t("sortLargest") }}</option>
            <option value="modified">{{ t("sortNewest") }}</option>
            <option value="name">{{ t("sortName") }}</option>
          </select>
        </div>

        <div class="relative">
          <Search class="w-3.5 h-3.5 text-[var(--text-muted)] absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
          <input
            v-model="searchQuery"
            type="search"
            :placeholder="t('searchFilePlaceholder')"
            class="pl-8 pr-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] text-[12px] text-[var(--text)] w-44 focus:outline-none focus:border-[var(--accent)]"
          />
        </div>
      </div>
    </div>

    <div
      v-if="fileItems.length === 0"
      class="py-10 text-center text-[var(--text-muted)] border-y border-[var(--border)]"
    >
      {{ t("noFilesMatch") }}
    </div>

    <div v-else class="border-y border-[var(--border)]">
      <ItemRow
        v-for="item in visibleFileItems"
        :key="item.id"
        :item="item"
        :max-bytes="maxItemBytes"
      />
      <div
        v-if="hasMoreFiles"
        :ref="(el) => (filesSentinel = el as HTMLElement | null)"
        class="py-3 text-center border-t border-[var(--border)]"
      >
        <button
          type="button"
          @click="loadMoreFiles"
          class="text-[12px] text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer tabular-nums"
        >
          +{{ remainingFiles }} more
        </button>
      </div>
    </div>
  </div>
</template>
