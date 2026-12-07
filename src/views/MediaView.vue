<script setup lang="ts">
import { computed, ref } from "vue";
import { convertFileSrc } from "@tauri-apps/api/core";
import {
  ArrowUpDown,
  Copy,
  FolderSearch,
  LayoutGrid,
  List,
  Play,
  RefreshCw,
  Search,
  X,
  ZoomIn,
  ZoomOut,
} from "lucide-vue-next";
import CheckBox from "../components/CheckBox.vue";
import ItemRow from "../components/ItemRow.vue";
import MediaThumbCard from "../components/MediaThumbCard.vue";
import { formatBytes, formatDate } from "../lib/format";
import { openMediaExternally, readImagePreview } from "../lib/ipc";
import { useI18n } from "../lib/i18n";
import { useWindowedList } from "../lib/useWindowedList";
import type { Item } from "../lib/types";
import { useKuras } from "../stores/kuras";

const { state, reveal, toggleItem, runScan, pushToast } = useKuras();
const { t, locale } = useI18n();

type MediaTab = "all" | "images" | "screenshots" | "videos";
type SortKey = "size" | "name" | "modified";
type ThumbSize = "sm" | "md" | "lg";

const activeTab = ref<MediaTab>("all");
const sortBy = ref<SortKey>("size");
const searchQuery = ref("");
const viewMode = ref<"grid" | "list">("grid");
const thumbSize = ref<ThumbSize>("md");
const lightbox = ref<{ item: Item; src: string | null; videoSrc: string | null; zoom: number } | null>(null);

const isVideo = (name: string) => /\.(mp4|mov|mkv|avi|webm|m4v)$/i.test(name);
const isScreenshot = (name: string) =>
  /^(screenshot|screen shot|screen recording|tangkapan layar|rekaman layar|capture)/i.test(name);

const tabs = computed<{ id: MediaTab; label: string }[]>(() => [
  { id: "all", label: t("tabAll") },
  { id: "images", label: t("mediaPhotos") },
  { id: "screenshots", label: t("mediaScreenshots") },
  { id: "videos", label: t("mediaVideos") },
]);

const mediaItems = computed<Item[]>(() => {
  const cat = state.report?.categories.find((c) => c.id === "media_files");
  if (!cat) return [];
  const q = searchQuery.value.trim().toLowerCase();

  let list = cat.items.filter((i) => {
    if (activeTab.value === "videos") return isVideo(i.name);
    if (activeTab.value === "screenshots") return isScreenshot(i.name);
    if (activeTab.value === "images") return !isVideo(i.name) && !isScreenshot(i.name);
    return true;
  });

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
  mediaItems.value.reduce((m, i) => Math.max(m, i.size), 0)
);

const {
  visibleItems: visibleMediaItems,
  hasMore: hasMoreMedia,
  remainingCount: remainingMedia,
  loadMore: loadMoreMedia,
  sentinelRef: mediaSentinel,
} = useWindowedList(mediaItems, 60);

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
  if (isVideo(item.name)) {
    let videoSrc: string | null = null;
    try {
      videoSrc = convertFileSrc(item.path);
    } catch {
      videoSrc = null;
    }
    lightbox.value = { item, src: null, videoSrc, zoom: 1 };
    return;
  }
  let src = existingSrc;
  if (/\.(png|jpe?g|webp|gif|bmp)$/i.test(item.name) && item.size <= 15 * 1024 * 1024) {
    if (!src || item.size > 256 * 1024) {
      try {
        src = await readImagePreview(item.path, true);
      } catch {
        // keep thumbnail fallback if full preview fails
      }
    }
  }
  lightbox.value = { item, src, videoSrc: null, zoom: 1 };
}

async function openExternal(path: string) {
  try {
    await openMediaExternally(path);
  } catch (e) {
    state.errorMsg = String(e);
  }
}

async function copyItemPath(path: string) {
  try {
    await navigator.clipboard.writeText(path);
    pushToast("info", t("pathCopied"));
  } catch (e) {
    state.errorMsg = String(e);
  }
}
</script>

<template>
  <div class="space-y-5">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[18px] font-semibold tracking-tight text-[var(--text)]">{{ t("navMedia") }}</h1>
        <p class="text-[12px] text-[var(--text-muted)] mt-0.5">
          {{ t("mediaSub") }}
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

    <!-- Filter, Thumb Size, View Mode, Sort & Search -->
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

      <div class="flex flex-wrap items-center gap-2">
        <div
          v-if="viewMode === 'grid'"
          class="inline-flex rounded-lg border border-[var(--border)] bg-[var(--surface-elevated)] p-0.5 text-[11px]"
          :title="t('thumbSizeLabel')"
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

        <div class="inline-flex rounded-lg border border-[var(--border)] bg-[var(--surface-elevated)] p-0.5">
          <button
            type="button"
            @click="viewMode = 'grid'"
            class="p-1.5 rounded cursor-pointer"
            :class="viewMode === 'grid' ? 'bg-[var(--surface-active)] text-[var(--text)]' : 'text-[var(--text-muted)]'"
          >
            <LayoutGrid class="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            @click="viewMode = 'list'"
            class="p-1.5 rounded cursor-pointer"
            :class="viewMode === 'list' ? 'bg-[var(--surface-active)] text-[var(--text)]' : 'text-[var(--text-muted)]'"
          >
            <List class="w-3.5 h-3.5" />
          </button>
        </div>

        <div class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] text-[12px]">
          <ArrowUpDown class="w-3.5 h-3.5 text-[var(--text-muted)]" />
          <select
            v-model="sortBy"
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
      v-if="mediaItems.length === 0"
      class="py-10 text-center text-[var(--text-muted)] border-y border-[var(--border)]"
    >
      {{ t("noMediaMatch") }}
    </div>

    <div v-else-if="viewMode === 'grid'" class="space-y-3">
      <div class="grid gap-3" :class="gridColsClass">
        <MediaThumbCard
          v-for="item in visibleMediaItems"
          :key="item.id"
          :item="item"
          :thumb-height-class="thumbHeightClass"
          @preview="openPreview"
        />
      </div>
      <div v-if="hasMoreMedia" :ref="(el) => (mediaSentinel = el as HTMLElement | null)" class="py-2 text-center">
        <button
          type="button"
          @click="loadMoreMedia"
          class="text-[12px] text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer tabular-nums"
        >
          +{{ remainingMedia }} more
        </button>
      </div>
    </div>

    <div v-else class="border-y border-[var(--border)]">
      <ItemRow
        v-for="item in visibleMediaItems"
        :key="item.id"
        :item="item"
        :max-bytes="maxItemBytes"
      />
      <div v-if="hasMoreMedia" :ref="(el) => (mediaSentinel = el as HTMLElement | null)" class="py-3 text-center border-t border-[var(--border)]">
        <button
          type="button"
          @click="loadMoreMedia"
          class="text-[12px] text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer tabular-nums"
        >
          +{{ remainingMedia }} more
        </button>
      </div>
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
                {{ (lightbox.item.name.split('.').pop() || '').toUpperCase() }} ·
                {{ formatBytes(lightbox.item.size) }} · {{ formatDate(lightbox.item.modified, locale) }}
              </div>
            </div>
          </div>

          <div class="flex items-center gap-1.5 shrink-0">
            <template v-if="lightbox.src">
              <button
                type="button"
                @click="lightbox.zoom = Math.max(0.5, Number((lightbox.zoom - 0.25).toFixed(2)))"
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
                class="p-1.5 rounded-md border border-[var(--border)] hover:bg-[var(--surface-hover)] text-[var(--text)] cursor-pointer"
              >
                <ZoomIn class="w-3.5 h-3.5" />
              </button>
            </template>

            <button
              type="button"
              @click="lightbox = null"
              :aria-label="t('close')"
              class="p-1.5 rounded-md text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer"
            >
              <X class="w-4 h-4" />
            </button>
          </div>
        </div>

        <div class="flex-1 overflow-auto p-6 flex items-center justify-center bg-[var(--bg)] min-h-[280px]">
          <video
            v-if="lightbox.videoSrc"
            :src="lightbox.videoSrc"
            controls
            autoplay
            playsinline
            class="max-w-full max-h-[62vh] rounded-lg bg-black"
          />
          <img
            v-else-if="lightbox.src"
            :src="lightbox.src"
            :alt="lightbox.item.name"
            class="max-w-full max-h-[62vh] object-contain transition-transform duration-150"
            :style="{ transform: `scale(${lightbox.zoom})` }"
          />
          <div v-else class="text-center space-y-3 text-[var(--text-muted)]">
            <p class="text-[13px]">{{ t("previewUnavailable") }}</p>
            <p class="font-mono text-[11px] break-all">{{ lightbox.item.path }}</p>
          </div>
        </div>

        <div class="px-4 py-2.5 border-t border-[var(--border)] bg-[var(--surface-elevated)] flex flex-wrap items-center justify-between gap-3 shrink-0">
          <span class="font-mono text-[11px] text-[var(--text-muted)] truncate min-w-0 flex-1">
            {{ lightbox.item.path }}
          </span>
          <div class="flex items-center gap-2 shrink-0">
            <button
              type="button"
              @click="copyItemPath(lightbox.item.path)"
              class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-md border border-[var(--border-strong)] hover:bg-[var(--surface-hover)] text-[11px] font-medium text-[var(--text)] cursor-pointer"
            >
              <Copy class="w-3.5 h-3.5" />
              {{ t("copyPath") }}
            </button>
            <button
              type="button"
              @click="reveal(lightbox.item.path)"
              class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-md border border-[var(--border-strong)] hover:bg-[var(--surface-hover)] text-[11px] font-medium text-[var(--text)] cursor-pointer"
            >
              <FolderSearch class="w-3.5 h-3.5" />
              {{ t("openLocation") }}
            </button>
            <button
              type="button"
              @click="openExternal(lightbox.item.path)"
              class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-md bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white text-[11px] font-medium cursor-pointer"
            >
              <Play class="w-3.5 h-3.5" />
              {{ t("openDefaultApp") }}
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
