<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { AppWindow, ChevronDown, ChevronRight, Search } from "lucide-vue-next";
import CleanupToolbar from "../components/CleanupToolbar.vue";
import { formatBytes } from "../lib/format";
import { readAppIcon, runAppUninstaller } from "../lib/ipc";
import type { AppEntry } from "../lib/types";
import { useKuras } from "../stores/kuras";
import { useI18n } from "../lib/i18n";
import { useWindowedList } from "../lib/useWindowedList";
import ItemRow from "../components/ItemRow.vue";

const { state, toggleItem, pushToast } = useKuras();
const { t } = useI18n();
const query = ref("");
const appTab = ref<"all" | "installed" | "orphaned">("all");
const openApps = ref<Record<string, boolean>>({});
const iconMap = ref<Record<string, string>>({});

const iconCache = new Map<string, string>();
const MAX_ICON_CACHE = 150;

watch(
  () => state.report?.apps,
  async (apps) => {
    if (!apps) return;
    const queue = apps.filter((e) => e.app && !iconMap.value[e.id]);
    const CONCURRENCY = 4;
    let idx = 0;
    async function worker() {
      while (idx < queue.length) {
        const entry = queue[idx++];
        if (!entry?.app) continue;
        const cached = iconCache.get(entry.app.path);
        if (cached) {
          iconMap.value[entry.id] = cached;
          continue;
        }
        try {
          const dataUrl = await readAppIcon(entry.app.path);
          if (iconCache.size >= MAX_ICON_CACHE) {
            const oldest = iconCache.keys().next().value;
            if (oldest !== undefined) iconCache.delete(oldest);
          }
          iconCache.set(entry.app.path, dataUrl);
          iconMap.value[entry.id] = dataUrl;
        } catch {
          // fallback icon shown
        }
      }
    }
    await Promise.all(Array.from({ length: Math.min(CONCURRENCY, queue.length) }, () => worker()));
  },
  { immediate: true }
);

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

const {
  visibleItems: visibleApps,
  hasMore: hasMoreApps,
  remainingCount: remainingApps,
  loadMore: loadMoreApps,
  sentinelRef: appsSentinel,
} = useWindowedList(filteredApps, 80);

function toggleAppOpen(id: string) {
  openApps.value[id] = !openApps.value[id];
}

function selectLeftoversOnly(appId: string) {
  const app = state.report?.apps.find((a) => a.id === appId);
  if (!app) return;
  for (const l of app.leftovers) {
    if (!state.selectedIds.has(l.id)) toggleItem(l.id);
  }
}

function selectAppAndLeftovers(appId: string) {
  const app = state.report?.apps.find((a) => a.id === appId);
  if (!app) return;
  if (app.app && !state.selectedIds.has(app.app.id)) toggleItem(app.app.id);
  for (const l of app.leftovers) {
    if (!state.selectedIds.has(l.id)) toggleItem(l.id);
  }
}

function selectedInApp(entry: AppEntry): number {
  let count = 0;
  if (entry.app && state.selectedIds.has(entry.app.id)) count++;
  for (const l of entry.leftovers) {
    if (state.selectedIds.has(l.id)) count++;
  }
  return count;
}

async function launchUninstaller(appId: string) {
  try {
    await runAppUninstaller(appId);
    pushToast("info", t("uninstallerStarted"));
  } catch (e) {
    state.errorMsg = String(e);
  }
}
</script>

<template>
  <div class="space-y-5">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[18px] font-semibold tracking-tight text-[var(--text)]">{{ t("navApps") }}</h1>
        <p class="text-[12px] text-[var(--text-muted)] mt-0.5">
          {{ t("appsSub") }}
        </p>
      </div>
      <div class="flex items-center gap-2">
        <div class="relative">
          <Search class="w-3.5 h-3.5 text-[var(--text-muted)] absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
          <input
            v-model="query"
            type="search"
            :placeholder="t('searchAppsPlaceholder')"
            class="pl-8 pr-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] text-[12px] text-[var(--text)] w-56 focus:outline-none focus:border-[var(--accent)]"
          />
        </div>
        <CleanupToolbar scope="apps" :show-select-safe="false" />
      </div>
    </div>

    <div class="inline-flex rounded-lg border border-[var(--border)] bg-[var(--surface-elevated)] p-0.5 text-[12px]">
      <button
        v-for="tab in ([['all', t('tabAll')], ['installed', t('tabInstalled')], ['orphaned', t('tabOrphaned')]] as const)"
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
      {{ t("noAppsMatch") }}
    </div>

    <div class="border-y border-[var(--border)] divide-y divide-[var(--border)]">
      <div v-for="entry in visibleApps" :key="entry.id">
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
            <img
              v-if="iconMap[entry.id]"
              :src="iconMap[entry.id]"
              :alt="entry.name"
              class="w-7 h-7 rounded-[6px] shrink-0 object-contain"
            />
            <div
              v-else
              class="w-7 h-7 rounded-[6px] bg-[var(--surface-active)] flex items-center justify-center shrink-0 text-[var(--text-muted)]"
            >
              <AppWindow class="w-4 h-4" />
            </div>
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
                  class="inline-flex items-center gap-1 text-[var(--review)] text-[10px] font-medium"
                >
                  <span class="w-1.5 h-1.5 rounded-full bg-[var(--review)]" />
                  {{ t("tabOrphaned") }}
                </span>
                <span
                  v-if="selectedInApp(entry) > 0"
                  class="text-[11px] font-medium px-1.5 py-0.5 rounded bg-[var(--accent-soft)] text-[var(--accent)] tabular-nums"
                >
                  {{ selectedInApp(entry) }} {{ t("selectedCountSuffix") }}
                </span>
              </div>
              <div class="text-[11px] text-[var(--text-muted)] truncate">
                {{ entry.bundle_id || t("orphanSub") }} ·
                {{ entry.leftovers.length }} {{ t("relatedFiles") }}
              </div>
            </div>
          </button>

          <div class="flex items-center gap-2 shrink-0">
            <button
              v-if="entry.leftovers.length > 0 && (entry.app || entry.has_uninstaller)"
              type="button"
              @click="selectLeftoversOnly(entry.id)"
              class="text-[11px] font-medium px-2 py-1 rounded-md border border-[var(--border)] hover:bg-[var(--surface-hover)] text-[var(--text-secondary)] cursor-pointer"
            >
              {{ t("checkLeftovers") }}
            </button>
            <button
              v-if="entry.app"
              type="button"
              @click="selectAppAndLeftovers(entry.id)"
              class="text-[11px] font-medium px-2.5 py-1 rounded-md border border-[var(--border-strong)] hover:bg-[var(--surface-active)] text-[var(--text)] cursor-pointer"
            >
              {{ entry.leftovers.length > 0 ? t("checkAppAndLeftovers") : t("checkAppOnly") }}
            </button>
            <button
              v-else-if="entry.has_uninstaller"
              type="button"
              @click="launchUninstaller(entry.id)"
              class="text-[11px] font-medium px-2.5 py-1 rounded-md border border-[var(--border-strong)] hover:bg-[var(--surface-active)] text-[var(--text)] cursor-pointer"
            >
              {{ t("runUninstaller") }}
            </button>
            <button
              v-else
              type="button"
              @click="selectLeftoversOnly(entry.id)"
              class="text-[11px] font-medium px-2.5 py-1 rounded-md border border-[var(--border-strong)] hover:bg-[var(--surface-active)] text-[var(--text)] cursor-pointer"
            >
              {{ t("checkLeftovers") }}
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
      <div v-if="hasMoreApps" :ref="(el) => (appsSentinel = el as HTMLElement | null)" class="py-3 text-center">
        <button
          type="button"
          @click="loadMoreApps"
          class="text-[12px] text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer tabular-nums"
        >
          +{{ remainingApps }} more
        </button>
      </div>
    </div>
  </div>
</template>
