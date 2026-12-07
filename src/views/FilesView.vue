<script setup lang="ts">
import { computed, ref, watch } from "vue";
import {
  ArrowUpDown,
  Folder,
  FolderSearch,
  LayoutGrid,
  List,
  Search,
  X,
  ZoomIn,
  ZoomOut,
} from "lucide-vue-next";
import CheckBox from "../components/CheckBox.vue";
import ItemRow from "../components/ItemRow.vue";
import MediaThumbCard from "../components/MediaThumbCard.vue";
import { formatBytes, formatDate } from "../lib/format";
import { readImagePreview } from "../lib/ipc";
import type { CategoryId, Item } from "../lib/types";
import { useKuras } from "../stores/kuras";
import { useI18n } from "../lib/i18n";

const { state, reveal, toggleItem } = useKuras();
const { t } = useI18n();

type FileTab = "all" | CategoryId;
type SortKey = "size" | "name" | "modified";
type ThumbSize = "sm" | "md" | "lg";

const activeTab = ref<FileTab>("all");
const sortBy = ref<SortKey>("size");
const searchQuery = ref("");
const viewMode = ref<"list" | "grid">("list");
const thumbSize = ref<ThumbSize>("md");

const lightbox = ref<{ item: Item; src: string | null; zoom: number } | null>(null);

watch(activeTab, (tab) => {
  if (tab === "media_files") {
    viewMode.value = "grid";
  }
});

const tabs = computed<{ id: FileTab; label: string }[]>(() => {
  const list: { id: FileTab; label: string }[] = [
    { id: "all", label: t("tabAll") },
    { id: "media_files", label: t("tabMedia") },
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
  const cats = state.report.categories.filter((c) => c.group === "files");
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

const gridColsClass = computed(() => {
  if (thumbSize.value === "sm") return "grid-cols-2 sm:grid-cols-4 lg:grid-cols-6";
  if (thumbSize.value === "lg") return "grid-cols-1 sm:grid-cols-2 lg:grid-cols-3";
  return "grid-cols-2 sm:grid-cols-3 lg:grid-cols-4";
});

const thumbHeightClass = computed(() => {
  if (thumbSize.value === "sm") return "h-24";
  if (thumbSize.value === "lg") return "h-52";
  return "h-36";
});

async function openPreview(item: Item, existingSrc: string | null) {
  let src = existingSrc;
  if (!src && /\.(png|jpe?g|webp|gif|bmp)$/i.test(item.name) && item.size <= 15 * 1024 * 1024) {
    try {
      src = await readImagePreview(item.path);
    } catch {
      src = null;
    }
  }
  lightbox.value = { item, src, zoom: 1 };
}
</script>

<template>
  <div class="space-y-5">
    <div>
      <h1 class="text-[18px] font-semibold tracking-tight text-[var(--text)]">{{ t("navFiles") }}</h1>
      <p class="text-[12px] text-[var(--text-muted)] mt-0.5">
        {{ t("filesSub") }}
      </p>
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

    <!-- Filter, View Mode, Thumb Size, Sort & Search Controls -->
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="inline-flex flex-wrap rounded-lg border border-[var(--border)] bg-[var(--surface-elevated)] p-0.5 text-[12px]">
        <button
          v-for="t in tabs"
          :key="t.id"
          type="button"
          @click="activeTab = t.id"
          class="px-2.5 py-1 rounded-md font-medium transition-colors cursor-pointer"
          :class="
            activeTab === t.id
              ? 'bg-[var(--surface-active)] text-[var(--text)]'
              : 'text-[var(--text-muted)] hover:text-[var(--text)]'
          "
        >
          {{ t.label }}
        </button>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <!-- Thumbnail Size Control (visible in Grid mode) -->
        <div
          v-if="viewMode === 'grid'"
          class="inline-flex rounded-lg border border-[var(--border)] bg-[var(--surface-elevated)] p-0.5 text-[11px]"
          title="Ukuran thumbnail"
        >
          <button
            v-for="sz in ([['sm', 'S'], ['md', 'M'], ['lg', 'L']] as const)"
            :key="sz[0]"
            type="button"
            @click="thumbSize = sz[0]"
            class="px-2 py-1 rounded font-medium cursor-pointer"
            :class="
              thumbSize === sz[0]
                ? 'bg-[var(--surface-active)] text-[var(--text)]'
                : 'text-[var(--text-muted)] hover:text-[var(--text)]'
            "
          >
            {{ sz[1] }}
          </button>
        </div>

        <!-- List / Grid Toggle -->
        <div class="inline-flex rounded-lg border border-[var(--border)] bg-[var(--surface-elevated)] p-0.5">
          <button
            type="button"
            @click="viewMode = 'list'"
            title="Tampilan daftar"
            class="p-1.5 rounded cursor-pointer"
            :class="viewMode === 'list' ? 'bg-[var(--surface-active)] text-[var(--text)]' : 'text-[var(--text-muted)]'"
          >
            <List class="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            @click="viewMode = 'grid'"
            title="Tampilan thumbnail"
            class="p-1.5 rounded cursor-pointer"
            :class="viewMode === 'grid' ? 'bg-[var(--surface-active)] text-[var(--text)]' : 'text-[var(--text-muted)]'"
          >
            <LayoutGrid class="w-3.5 h-3.5" />
          </button>
        </div>

        <div class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] text-[12px]">
          <ArrowUpDown class="w-3.5 h-3.5 text-[var(--text-muted)]" />
          <select
            v-model="sortBy"
            aria-label="Urutkan file"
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

    <!-- Empty State -->
    <div
      v-if="fileItems.length === 0"
      class="rounded-xl border border-[var(--border)] bg-[var(--surface-elevated)] p-10 text-center text-[var(--text-muted)]"
    >
      {{ t("noFilesMatch") }}
    </div>

    <!-- Grid View with Resizable Thumbnails -->
    <div v-else-if="viewMode === 'grid'" class="grid gap-3" :class="gridColsClass">
      <MediaThumbCard
        v-for="item in fileItems"
        :key="item.id"
        :item="item"
        :thumb-height-class="thumbHeightClass"
        @preview="openPreview"
      />
    </div>

    <!-- List View -->
    <div
      v-else
      class="rounded-xl border border-[var(--border)] bg-[var(--surface)] overflow-hidden"
    >
      <ItemRow
        v-for="item in fileItems"
        :key="item.id"
        :item="item"
        :max-bytes="maxItemBytes"
      />
    </div>

    <!-- Zoomable Lightbox Preview Modal -->
    <div
      v-if="lightbox"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4"
      @click.self="lightbox = null"
    >
      <div class="w-full max-w-3xl rounded-2xl border border-[var(--border-strong)] bg-[var(--surface-elevated)] overflow-hidden shadow-2xl flex flex-col max-h-[88vh]">
        <div class="px-4 py-3 border-b border-[var(--border)] flex items-center justify-between gap-3">
          <div class="flex items-center gap-2.5 min-w-0">
            <CheckBox
              :checked="state.selectedIds.has(lightbox.item.id)"
              @toggle="toggleItem(lightbox.item.id)"
            />
            <div class="min-w-0">
              <div class="text-[13px] font-semibold text-[var(--text)] truncate">
                {{ lightbox.item.name }}
              </div>
              <div class="text-[11px] text-[var(--text-muted)] tabular-nums">
                {{ formatBytes(lightbox.item.size) }} · {{ formatDate(lightbox.item.modified) }}
              </div>
            </div>
          </div>

          <div class="flex items-center gap-1.5 shrink-0">
            <template v-if="lightbox.src">
              <button
                type="button"
                @click="lightbox.zoom = Math.max(0.5, Number((lightbox.zoom - 0.25).toFixed(2)))"
                title="Perkecil"
                class="p-1.5 rounded-md border border-[var(--border)] hover:bg-[var(--surface-hover)] text-[var(--text)] cursor-pointer"
              >
                <ZoomOut class="w-3.5 h-3.5" />
              </button>
              <button
                type="button"
                @click="lightbox.zoom = 1"
                class="px-2 py-1 rounded-md border border-[var(--border)] text-[11px] tabular-nums text-[var(--text-secondary)] cursor-pointer"
              >
                {{ Math.round(lightbox.zoom * 100) }}%
              </button>
              <button
                type="button"
                @click="lightbox.zoom = Math.min(3, Number((lightbox.zoom + 0.25).toFixed(2)))"
                title="Perbesar"
                class="p-1.5 rounded-md border border-[var(--border)] hover:bg-[var(--surface-hover)] text-[var(--text)] cursor-pointer"
              >
                <ZoomIn class="w-3.5 h-3.5" />
              </button>
            </template>

            <button
              type="button"
              @click="reveal(lightbox.item.path)"
              class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-md border border-[var(--border-strong)] hover:bg-[var(--surface-hover)] text-[11px] font-medium text-[var(--text)] cursor-pointer"
            >
              <FolderSearch class="w-3.5 h-3.5" />
              {{ t("openLocation") }}
            </button>

            <button
              type="button"
              @click="lightbox = null"
              class="p-1.5 rounded-md text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer"
            >
              <X class="w-4 h-4" />
            </button>
          </div>
        </div>

        <div class="flex-1 overflow-auto p-6 flex items-center justify-center bg-[var(--bg)] min-h-[280px]">
          <img
            v-if="lightbox.src"
            :src="lightbox.src"
            :alt="lightbox.item.name"
            class="max-w-full max-h-[65vh] object-contain transition-transform duration-150"
            :style="{ transform: `scale(${lightbox.zoom})` }"
          />
          <div v-else class="text-center space-y-2 text-[var(--text-muted)]">
            <p class="text-[13px]">{{ t("previewUnavailable") }}</p>
            <p class="font-mono text-[11px] break-all">{{ lightbox.item.path }}</p>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
