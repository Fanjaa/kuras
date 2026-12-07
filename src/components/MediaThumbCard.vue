<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { Film, FolderSearch, Image as ImageIcon, Maximize2 } from "lucide-vue-next";
import CheckBox from "./CheckBox.vue";
import { formatBytes, formatDate } from "../lib/format";
import { loadThumbCached } from "../lib/thumbCache";
import type { Item } from "../lib/types";
import { useI18n } from "../lib/i18n";
import { useKuras } from "../stores/kuras";

const props = defineProps<{
  item: Item;
  thumbHeightClass: string;
}>();

const emit = defineEmits<{
  preview: [item: Item, src: string | null];
}>();

const { state, toggleItem, reveal } = useKuras();
const { t, locale } = useI18n();
const thumbSrc = ref<string | null>(null);
const loading = ref(false);
const cardRef = ref<HTMLElement | null>(null);
let observer: IntersectionObserver | null = null;

const lowerName = props.item.name.toLowerCase();
const isPreviewableImage = /\.(png|jpe?g|webp|gif|bmp)$/.test(lowerName);
const isVideo = /\.(mp4|mov|mkv|avi|webm|m4v)$/.test(lowerName);

async function fetchThumb() {
  if (thumbSrc.value || loading.value) return;
  loading.value = true;
  try {
    thumbSrc.value = await loadThumbCached(props.item.path);
  } finally {
    loading.value = false;
  }
}

onMounted(() => {
  if (!isPreviewableImage || props.item.size > 15 * 1024 * 1024) return;
  if (typeof IntersectionObserver !== "undefined" && cardRef.value) {
    observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          observer?.disconnect();
          observer = null;
          fetchThumb();
        }
      },
      { rootMargin: "200px" }
    );
    observer.observe(cardRef.value);
  } else {
    fetchThumb();
  }
});

onUnmounted(() => {
  observer?.disconnect();
  observer = null;
});
</script>

<template>
  <div
    ref="cardRef"
    class="group rounded-xl border border-[var(--border)] bg-[var(--surface-elevated)] overflow-hidden flex flex-col transition-colors hover:border-[var(--border-strong)]"
  >
    <div
      class="relative w-full bg-[var(--bg)] flex items-center justify-center overflow-hidden cursor-pointer"
      :class="thumbHeightClass"
      @click="emit('preview', item, thumbSrc)"
    >
      <img
        v-if="thumbSrc"
        :src="thumbSrc"
        :alt="item.name"
        class="w-full h-full object-cover"
      />
      <div v-else class="flex flex-col items-center gap-1 text-[var(--text-muted)]">
        <Film v-if="isVideo" class="w-6 h-6 stroke-[1.5]" />
        <ImageIcon v-else class="w-6 h-6 stroke-[1.5]" />
        <span class="text-[10px] uppercase tracking-wider">
          {{ isVideo ? "Video" : loading ? "..." : item.name.split('.').pop() }}
        </span>
      </div>

      <div class="absolute top-2 left-2" @click.stop>
        <CheckBox :checked="state.selectedIds.has(item.id)" @toggle="toggleItem(item.id)" />
      </div>

      <button
        v-if="thumbSrc"
        type="button"
        @click.stop="emit('preview', item, thumbSrc)"
        :title="t('enlargePreview')"
        class="absolute top-2 right-2 p-1 rounded-md bg-black/55 text-white opacity-0 group-hover:opacity-100 transition-opacity cursor-pointer"
      >
        <Maximize2 class="w-3.5 h-3.5" />
      </button>
    </div>

    <div class="p-2.5 space-y-1 flex-1 flex flex-col justify-between">
      <div class="text-[12px] font-medium text-[var(--text)] truncate" :title="item.name">
        {{ item.name }}
      </div>
      <div class="flex items-center justify-between text-[11px] text-[var(--text-muted)] tabular-nums">
        <span>{{ formatBytes(item.size) }}</span>
        <div class="flex items-center gap-1.5">
          <span>{{ formatDate(item.modified, locale) }}</span>
          <button
            type="button"
            @click="reveal(item.path)"
            title="Reveal in Finder/Explorer"
            class="p-0.5 hover:text-[var(--text)] cursor-pointer"
          >
            <FolderSearch class="w-3 h-3" />
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
