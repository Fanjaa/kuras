<script setup lang="ts">
import {
  HardDrive,
  Sparkles,
  FolderOpen,
  Image as ImageIcon,
  Terminal,
  AppWindow,
  Sun,
  Moon,
  Monitor,
  Info,
} from "lucide-vue-next";
import { useKuras, type NavView } from "../stores/kuras";
import { useI18n } from "../lib/i18n";
import { formatBytes } from "../lib/format";
import { computed } from "vue";

const { state, setView, toggleTheme, cycleLocale } = useKuras();
const { t } = useI18n();

const navItems = computed<{ id: NavView; label: string; icon: any; shortcut: string }[]>(() => [
  { id: "overview", label: t("navOverview"), icon: HardDrive, shortcut: "1" },
  { id: "smart_clean", label: t("navSmartClean"), icon: Sparkles, shortcut: "2" },
  { id: "files", label: t("navFiles"), icon: FolderOpen, shortcut: "3" },
  { id: "media", label: t("navMedia"), icon: ImageIcon, shortcut: "4" },
  { id: "dev", label: t("navDev"), icon: Terminal, shortcut: "5" },
  { id: "apps", label: t("navApps"), icon: AppWindow, shortcut: "6" },
]);

function badgeBytes(id: NavView): number | null {
  if (!state.report) return null;
  if (id === "apps") {
    const sum = state.report.apps.reduce((s, a) => s + a.total_bytes, 0);
    return sum > 0 ? sum : null;
  }
  if (id === "media") {
    const sum = state.report.categories
      .filter((c) => c.id === "media_files")
      .reduce((s, c) => s + c.total_bytes, 0);
    return sum > 0 ? sum : null;
  }
  if (id === "files") {
    const sum = state.report.categories
      .filter((c) => c.group === "files" && c.id !== "media_files")
      .reduce((s, c) => s + c.total_bytes, 0);
    return sum > 0 ? sum : null;
  }
  const groupMap: Record<string, string> = {
    smart_clean: "system",
    files: "files",
    dev: "dev",
  };
  const g = groupMap[id];
  if (!g) return null;
  const sum = state.report.categories
    .filter((c) => c.group === g)
    .reduce((s, c) => s + c.total_bytes, 0);
  return sum > 0 ? sum : null;
}

const diskPct = computed(() => {
  const d = state.overview?.disk;
  if (!d || d.total_bytes === 0) return 0;
  return Math.min(100, Math.round((d.used_bytes / d.total_bytes) * 100));
});
</script>

<template>
  <aside
    class="w-[210px] shrink-0 border-r border-[var(--border)] bg-[var(--sidebar-bg)] flex flex-col justify-between select-none"
    aria-label="Navigasi utama"
  >
    <div>
      <!-- macOS traffic-light safe drag region -->
      <div data-tauri-drag-region class="h-10 flex items-center justify-end gap-1 px-3">
        <button
          type="button"
          @click="cycleLocale"
          :title="`Language: ${state.locale.toUpperCase()}`"
          class="px-1.5 py-0.5 rounded text-[10px] font-medium uppercase tracking-wider text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] cursor-pointer transition-colors"
        >
          {{ state.locale === "auto" ? "SYS" : state.locale }}
        </button>
        <button
          type="button"
          @click="toggleTheme"
          :title="`Theme: ${state.theme === 'auto' ? 'System' : state.theme}`"
          class="p-1 rounded-md text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] cursor-pointer transition-colors"
        >
          <Monitor v-if="state.theme === 'auto'" class="w-3.5 h-3.5" />
          <Moon v-else-if="state.theme === 'dark'" class="w-3.5 h-3.5" />
          <Sun v-else class="w-3.5 h-3.5" />
        </button>
      </div>

      <div class="px-2.5 pb-3">
        <div class="px-2 pb-3 flex items-center gap-2">
          <img src="/kuras-icon.png" alt="Kuras" class="w-5 h-5 rounded-[5px] shrink-0" />
          <span class="font-semibold tracking-tight text-[15px] text-[var(--text)]">Kuras</span>
        </div>

        <nav class="space-y-0.5">
          <button
            v-for="item in navItems"
            :key="item.id"
            type="button"
            @click="setView(item.id)"
            class="w-full flex items-center justify-between px-2 py-[7px] rounded-[7px] text-left transition-colors duration-150 cursor-pointer"
            :class="
              state.activeView === item.id
                ? 'bg-[var(--surface-active)] text-[var(--text)] font-medium'
                : 'text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--text)]'
            "
          >
            <span class="flex items-center gap-2 min-w-0">
              <component
                :is="item.icon"
                class="w-[15px] h-[15px] shrink-0 stroke-[1.7]"
                :class="state.activeView === item.id ? 'text-[var(--accent)]' : 'text-[var(--text-muted)]'"
              />
              <span class="truncate text-[13px]">{{ item.label }}</span>
            </span>
            <span
              v-if="badgeBytes(item.id) !== null"
              class="text-[11px] tabular-nums text-[var(--text-muted)] ml-1 shrink-0"
            >
              {{ formatBytes(badgeBytes(item.id)!) }}
            </span>
          </button>
        </nav>
      </div>
    </div>

    <div v-if="state.overview" class="p-3.5 border-t border-[var(--border)]">
      <div class="flex items-center justify-between text-[11px] mb-1.5">
        <span class="text-[var(--text-muted)]">{{ t("available") }}</span>
        <span class="font-medium tabular-nums text-[var(--text)]">
          {{ formatBytes(state.overview.disk.available_bytes) }}
        </span>
      </div>
      <div class="h-1.5 w-full rounded-full bg-[var(--surface-active)] overflow-hidden">
        <div
          class="h-full rounded-full bg-[var(--accent)] transition-all duration-300"
          :style="{ width: `${diskPct}%` }"
        />
      </div>
      <div class="flex items-center justify-between text-[11px] text-[var(--text-muted)] mt-1.5 tabular-nums">
        <span>{{ diskPct }}% {{ t("usedPct") }}</span>
        <span>{{ formatBytes(state.overview.disk.total_bytes) }}</span>
      </div>
      <button
        type="button"
        @click="state.aboutOpen = true"
        class="mt-3 pt-2.5 border-t border-[var(--border)] w-full flex items-center justify-between text-[11px] text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer transition-colors"
      >
        <span class="inline-flex items-center gap-1.5">
          <Info class="w-3 h-3" />
          {{ t("aboutKuras") }}
        </span>
        <span>v0.1.2</span>
      </button>
    </div>
  </aside>
</template>
