<script setup lang="ts">
import { computed, ref } from "vue";
import { ChevronDown, ChevronRight, Search } from "lucide-vue-next";
import { formatBytes } from "../lib/format";
import { useKuras } from "../stores/kuras";
import ItemRow from "../components/ItemRow.vue";

const { state, toggleItem } = useKuras();
const query = ref("");
const appTab = ref<"all" | "installed" | "orphaned">("all");
const openApps = ref<Record<string, boolean>>({});

const filteredApps = computed(() => {
  let list = state.report?.apps ?? [];
  if (appTab.value === "installed") list = list.filter((a) => !a.orphaned);
  if (appTab.value === "orphaned") list = list.filter((a) => a.orphaned);
  const q = query.value.trim().toLowerCase();
  if (!q) return list;
  return list.filter(
    (a) =>
      a.name.toLowerCase().includes(q) ||
      (a.bundle_id?.toLowerCase().includes(q) ?? false)
  );
});

function toggleAppOpen(id: string) {
  openApps.value[id] = !openApps.value[id];
}

function selectLeftoversOnly(appId: string) {
  const app = state.report?.apps.find((a) => a.id === appId);
  if (!app) return;
  for (const l of app.leftovers) {
    if (!state.selectedIds.has(l.id)) toggleItem(l.id);
  }
  openApps.value[appId] = true;
}

function selectAppAndLeftovers(appId: string) {
  const app = state.report?.apps.find((a) => a.id === appId);
  if (!app) return;
  if (app.app && !state.selectedIds.has(app.app.id)) toggleItem(app.app.id);
  for (const l of app.leftovers) {
    if (!state.selectedIds.has(l.id)) toggleItem(l.id);
  }
  openApps.value[appId] = true;
}
</script>

<template>
  <div class="space-y-5">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[18px] font-semibold tracking-tight text-[var(--text)]">Apps</h1>
        <p class="text-[12px] text-[var(--text-muted)] mt-0.5">
          Pilih aplikasi beserta file pendukungnya, atau hanya sisa aplikasi yang sudah dihapus.
        </p>
      </div>
      <div class="relative">
        <Search class="w-3.5 h-3.5 text-[var(--text-muted)] absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
        <input
          v-model="query"
          type="search"
          placeholder="Cari aplikasi..."
          class="pl-8 pr-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] text-[12px] text-[var(--text)] w-56 focus:outline-none focus:border-[var(--accent)]"
        />
      </div>
    </div>

    <div class="inline-flex rounded-lg border border-[var(--border)] bg-[var(--surface-elevated)] p-0.5 text-[12px]">
      <button
        v-for="tab in ([['all', 'Semua'], ['installed', 'Terpasang'], ['orphaned', 'Sisa Yatim']] as const)"
        :key="tab[0]"
        type="button"
        @click="appTab = tab[0]"
        class="px-3 py-1 rounded-md font-medium transition-colors cursor-pointer"
        :class="
          appTab === tab[0]
            ? 'bg-[var(--surface-active)] text-[var(--text)]'
            : 'text-[var(--text-muted)] hover:text-[var(--text)]'
        "
      >
        {{ tab[1] }}
      </button>
    </div>

    <div
      v-if="filteredApps.length === 0"
      class="rounded-xl border border-[var(--border)] bg-[var(--surface-elevated)] p-10 text-center text-[var(--text-muted)]"
    >
      Tidak ada aplikasi atau sisa file yang cocok.
    </div>

    <div class="rounded-xl border border-[var(--border)] bg-[var(--surface)] divide-y divide-[var(--border)] overflow-hidden">
      <div v-for="entry in filteredApps" :key="entry.id">
        <div class="flex items-center justify-between gap-3 px-4 py-2.5 hover:bg-[var(--surface-hover)] transition-colors">
          <button
            type="button"
            @click="toggleAppOpen(entry.id)"
            class="flex items-center gap-2.5 min-w-0 flex-1 text-left cursor-pointer"
          >
            <component
              :is="openApps[entry.id] ? ChevronDown : ChevronRight"
              class="w-4 h-4 text-[var(--text-muted)] shrink-0"
            />
            <div class="min-w-0">
              <div class="flex items-center gap-2">
                <span class="font-medium text-[var(--text)] truncate">{{ entry.name }}</span>
                <span
                  v-if="entry.version"
                  class="text-[11px] text-[var(--text-muted)] tabular-nums"
                >
                  v{{ entry.version }}
                </span>
                <span
                  v-if="entry.orphaned"
                  class="px-2 py-0.5 rounded-full bg-[var(--review-soft)] text-[var(--review)] text-[10px] font-medium"
                >
                  Sisa Yatim
                </span>
              </div>
              <div class="text-[11px] text-[var(--text-muted)] truncate">
                {{ entry.bundle_id || "Folder pendukung tanpa aplikasi induk" }} ·
                {{ entry.leftovers.length }} file terkait
              </div>
            </div>
          </button>

          <div class="flex items-center gap-2 shrink-0">
            <button
              v-if="entry.app && entry.leftovers.length > 0"
              type="button"
              @click="selectLeftoversOnly(entry.id)"
              class="text-[11px] font-medium px-2 py-1 rounded-md border border-[var(--border)] hover:bg-[var(--surface-hover)] text-[var(--text-secondary)] cursor-pointer"
            >
              Sisa Saja
            </button>
            <button
              type="button"
              @click="selectAppAndLeftovers(entry.id)"
              class="text-[11px] font-medium px-2.5 py-1 rounded-md border border-[var(--border-strong)] hover:bg-[var(--surface-active)] text-[var(--text)] cursor-pointer"
            >
              {{ entry.app ? "App + Sisa" : "Pilih Sisa" }}
            </button>
            <span class="w-20 text-right font-semibold tabular-nums text-[var(--text)]">
              {{ formatBytes(entry.total_bytes) }}
            </span>
          </div>
        </div>

        <div v-if="openApps[entry.id]" class="bg-[var(--surface-elevated)] border-t border-[var(--border)]">
          <ItemRow
            v-if="entry.app"
            :item="entry.app"
            :max-bytes="entry.total_bytes"
          />
          <ItemRow
            v-for="leftover in entry.leftovers"
            :key="leftover.id"
            :item="leftover"
            :max-bytes="entry.total_bytes"
          />
        </div>
      </div>
    </div>
  </div>
</template>
