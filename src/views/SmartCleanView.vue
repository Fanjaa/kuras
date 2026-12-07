<script setup lang="ts">
import { computed, ref } from "vue";
import { AlertCircle, RefreshCw, Search } from "lucide-vue-next";
import CategoryList from "../components/CategoryList.vue";
import { formatBytes } from "../lib/format";
import { useKuras } from "../stores/kuras";
import { useI18n } from "../lib/i18n";

const { state, selectedStats, selectAllSafe, clearSelection, runScan } = useKuras();
const { t } = useI18n();

const safetyFilter = ref<"all" | "safe" | "review_required">("all");
const searchQuery = ref("");

const categories = computed(() => {
  if (!state.report) return [];
  return state.report.categories.filter(
    (c) => c.group === "system" && (!state.categoryFilter || c.id === state.categoryFilter)
  );
});

const safeTotal = computed(() => categories.value.reduce((s, c) => s + c.safe_bytes, 0));
</script>

<template>
  <div class="space-y-5">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[18px] font-semibold tracking-tight text-[var(--text)]">{{ t("navSmartClean") }}</h1>
        <p class="text-[12px] text-[var(--text-muted)] mt-0.5">
          {{ t("smartCleanSub") }}
        </p>
      </div>
      <div class="flex items-center gap-2">
        <button
          v-if="safeTotal > 0"
          type="button"
          @click="selectAllSafe()"
          class="px-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] text-[var(--text)] text-[12px] font-medium cursor-pointer tabular-nums transition-colors"
        >
          {{ t("checkAllSafe") }} ({{ formatBytes(safeTotal) }})
        </button>
        <button
          v-if="state.selectedIds.size > 0"
          type="button"
          @click="clearSelection"
          class="px-3 py-1.5 rounded-lg border border-[var(--border-strong)] hover:bg-[var(--surface-hover)] text-[12px] font-medium text-[var(--text)] cursor-pointer"
        >
          {{ t("uncheckAll") }} ({{ selectedStats.count }})
        </button>
        <button
          type="button"
          :disabled="state.scanning"
          @click="runScan('system')"
          class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] hover:bg-[var(--surface-active)] disabled:opacity-50 text-[12px] font-medium text-[var(--text)] cursor-pointer transition-colors"
        >
          <RefreshCw class="w-3.5 h-3.5" />
          {{ t("scanSection") }}
        </button>
      </div>
    </div>

    <!-- Filter & Search Bar -->
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <div class="inline-flex rounded-lg border border-[var(--border)] bg-[var(--surface-elevated)] p-0.5 text-[12px]">
          <button
            v-for="tab in ([['all', t('filterAll')], ['safe', t('badgeSafe')], ['review_required', t('badgeReview')]] as const)"
            :key="tab[0]"
            type="button"
            @click="safetyFilter = tab[0]"
            class="px-3 py-1 rounded-md font-medium transition-colors cursor-pointer"
            :class="
              safetyFilter === tab[0]
                ? 'bg-[var(--surface-active)] text-[var(--text)]'
                : 'text-[var(--text-muted)] hover:text-[var(--text)]'
            "
          >
            {{ tab[1] }}
          </button>
        </div>
        <span
          class="inline-flex items-center text-[var(--text-muted)] hover:text-[var(--text)]"
          :title="t('safeReviewHelp')"
        >
          <AlertCircle class="w-3.5 h-3.5" />
        </span>
      </div>

      <div class="flex items-center gap-3">
        <span v-if="selectedStats.count > 0" class="text-[12px] text-[var(--text-muted)] tabular-nums">
          {{ t("selected") }}: <strong class="text-[var(--text)]">{{ selectedStats.count }}</strong> ({{ formatBytes(selectedStats.bytes) }})
        </span>
        <div class="relative">
          <Search class="w-3.5 h-3.5 text-[var(--text-muted)] absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
          <input
            v-model="searchQuery"
            type="search"
            :placeholder="t('searchCachePlaceholder')"
            class="pl-8 pr-3 py-1.5 rounded-lg border border-[var(--border-strong)] bg-[var(--surface-elevated)] text-[12px] text-[var(--text)] w-52 focus:outline-none focus:border-[var(--accent)]"
          />
        </div>
      </div>
    </div>

    <CategoryList
      :categories="categories"
      :safety-filter="safetyFilter"
      :search-query="searchQuery"
    />
  </div>
</template>
