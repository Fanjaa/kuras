<script setup lang="ts">
import { computed, ref } from "vue";
import { ArrowUpDown, Folder, Search } from "lucide-vue-next";
import ItemRow from "../components/ItemRow.vue";
import { formatBytes } from "../lib/format";
import type { CategoryId, Item } from "../lib/types";
import { useKuras } from "../stores/kuras";

const { state, reveal } = useKuras();

type FileTab = "all" | CategoryId;
type SortKey = "size" | "name" | "modified";

const activeTab = ref<FileTab>("all");
const sortBy = ref<SortKey>("size");
const searchQuery = ref("");

const tabs: { id: FileTab; label: string }[] = [
  { id: "all", label: "Semua" },
  { id: "old_installers", label: "Installer" },
  { id: "old_downloads", label: "Download Lama" },
  { id: "large_files", label: "File Besar (>100 MB)" },
  { id: "music_creation", label: "Music Creation" },
];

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
</script>

<template>
  <div class="space-y-5">
    <div>
      <h1 class="text-[18px] font-semibold tracking-tight text-[var(--text)]">Documents &amp; Files</h1>
      <p class="text-[12px] text-[var(--text-muted)] mt-0.5">
        Semua item berlabel Review — tidak pernah tercentang otomatis. Pilih sendiri file yang tidak diperlukan.
      </p>
    </div>

    <!-- Home folder breakdown -->
    <div
      v-if="state.report && state.report.home_breakdown.length > 0"
      class="space-y-2"
    >
      <div class="text-[12px] font-medium text-[var(--text-muted)]">
        Folder Utama di Home (klik untuk buka di Finder)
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

      <div class="flex items-center gap-2">
        <div class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] text-[12px]">
          <ArrowUpDown class="w-3.5 h-3.5 text-[var(--text-muted)]" />
          <select
            v-model="sortBy"
            aria-label="Urutkan file"
            class="bg-transparent text-[var(--text)] focus:outline-none cursor-pointer"
          >
            <option value="size">Terbesar</option>
            <option value="modified">Terbaru</option>
            <option value="name">Nama (A–Z)</option>
          </select>
        </div>

        <div class="relative">
          <Search class="w-3.5 h-3.5 text-[var(--text-muted)] absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
          <input
            v-model="searchQuery"
            type="search"
            placeholder="Cari file..."
            class="pl-8 pr-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] text-[12px] text-[var(--text)] w-48 focus:outline-none focus:border-[var(--accent)]"
          />
        </div>
      </div>
    </div>

    <!-- Finder-like Flat List -->
    <div
      v-if="fileItems.length === 0"
      class="rounded-xl border border-[var(--border)] bg-[var(--surface-elevated)] p-10 text-center text-[var(--text-muted)]"
    >
      Tidak ada file besar, installer, atau download lama yang cocok.
    </div>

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
  </div>
</template>
